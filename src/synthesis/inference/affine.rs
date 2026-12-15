mod batch;

use std::sync::Arc;

use super::matrix::{DenseMatrix, MatrixError, check_length};

pub const AFFINE_TYPE_ID: [u8; 16] = [
    0xff, 0xe7, 0x93, 0xdc, 0x27, 0x62, 0x4c, 0x3d, 0x31, 0xda, 0xe4, 0x51, 0x2f, 0x20, 0xf1, 0xc1,
];

#[derive(Clone)]
pub struct Affine {
    matrix: DenseMatrix,
    bias: Option<Arc<[f32]>>,
}

impl Affine {
    pub fn new(matrix: DenseMatrix, bias: Option<Arc<[f32]>>) -> Result<Self, MatrixError> {
        if let Some(bias) = &bias {
            check_length("affine bias", matrix.rows(), bias.len())?;
        }
        Ok(Self { matrix, bias })
    }

    pub fn input_channels(&self) -> usize {
        self.matrix.columns()
    }

    pub fn output_channels(&self) -> usize {
        self.matrix.rows()
    }

    pub fn matrix(&self) -> &DenseMatrix {
        &self.matrix
    }

    pub fn bias(&self) -> Option<&[f32]> {
        self.bias.as_deref()
    }

    pub fn execute_accumulate(&self, input: &[f32], output: &mut [f32]) -> Result<(), MatrixError> {
        check_length("affine input", self.input_channels(), input.len())?;
        check_length("affine output", self.output_channels(), output.len())?;
        if self.matrix.integer_frame(input,output,true) {
            if let Some(bias)=&self.bias {for (value,bias) in output.iter_mut().zip(bias.iter()) {*value+=bias;}}
            return Ok(());
        }
        for (channel, target) in output.iter_mut().enumerate() {
            let mut value = baseline_dot_from(self.matrix.row(channel), input, *target);
            if let Some(bias) = &self.bias {
                value += bias[channel];
            }
            *target = value;
        }
        Ok(())
    }

    pub fn execute(&self, input: &[f32], output: &mut [f32]) -> Result<(), MatrixError> {
        self.execute_batch(input, output, 1)
    }

    pub fn execute_batch(
        &self,
        input: &[f32],
        output: &mut [f32],
        frames: usize,
    ) -> Result<(), MatrixError> {

        #[cfg(feature = "synth-profile")]
        let _profile = (frames > 1).then(|| crate::synthesis::profiling::span("op.affine.batch"));
        let inputs = frames
            .checked_mul(self.input_channels())
            .ok_or(MatrixError::InvalidShape)?;
        let outputs = frames
            .checked_mul(self.output_channels())
            .ok_or(MatrixError::InvalidShape)?;
        check_length("affine input", inputs, input.len())?;
        check_length("affine output", outputs, output.len())?;
        self.execute_frames(input, output, frames)
    }
}

fn baseline_dot(weights: &[f32], input: &[f32]) -> f32 {
    baseline_dot_from(weights, input, 0.0)
}

fn baseline_dot_from(weights: &[f32], input: &[f32], mut sum: f32) -> f32 {
    #[cfg(target_arch = "x86_64")]
    if std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma") {
        return unsafe { dot_avx2_fma(weights, input, sum) };
    }
    let mut chunks = weights
        .as_chunks::<4>()
        .0
        .iter()
        .zip(input.as_chunks::<4>().0.iter());
    for (weights, input) in &mut chunks {
        let p0 = weights[0] * input[0];
        let p1 = weights[1] * input[1];
        let p2 = weights[2] * input[2];
        let p3 = weights[3] * input[3];

        sum = p3 + ((p2 + p1) + (p0 + sum));
    }
    let tail = weights.len() / 4 * 4;
    for (&weight, &value) in weights[tail..].iter().zip(&input[tail..]) {
        sum += weight * value;
    }
    sum
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn dot_avx2_fma(weights: &[f32], input: &[f32], mut sum: f32) -> f32 {
    use std::arch::x86_64::*;
    let len = weights.len().min(input.len());
    let mut i = 0;
    let mut acc0 = _mm256_setzero_ps();
    let mut acc1 = _mm256_setzero_ps();
    while i + 16 <= len {
        unsafe {
            let w0 = _mm256_loadu_ps(weights.as_ptr().add(i));
            let x0 = _mm256_loadu_ps(input.as_ptr().add(i));
            acc0 = _mm256_fmadd_ps(w0, x0, acc0);
            let w1 = _mm256_loadu_ps(weights.as_ptr().add(i + 8));
            let x1 = _mm256_loadu_ps(input.as_ptr().add(i + 8));
            acc1 = _mm256_fmadd_ps(w1, x1, acc1);
        }
        i += 16;
    }
    acc0 = _mm256_add_ps(acc0, acc1);
    if i + 8 <= len {
        unsafe {
            let w = _mm256_loadu_ps(weights.as_ptr().add(i));
            let x = _mm256_loadu_ps(input.as_ptr().add(i));
            acc0 = _mm256_fmadd_ps(w, x, acc0);
        }
        i += 8;
    }
    let hi = _mm256_extractf128_ps(acc0, 1);
    let lo = _mm256_castps256_ps128(acc0);
    let sum128 = _mm_add_ps(lo, hi);
    let shuf = _mm_movehdup_ps(sum128);
    let sums = _mm_add_ps(sum128, shuf);
    let shuf2 = _mm_movehl_ps(sums, sums);
    let total = _mm_add_ss(sums, shuf2);
    sum += _mm_cvtss_f32(total);
    while i < len {
        sum += weights[i] * input[i];
        i += 1;
    }
    sum
}
