use super::{Affine, MatrixError, baseline_dot};
use crate::synthesis::{
    execution::{self, Cancellation},
    inference::parallel,
};
use rayon::prelude::*;

const MIN_PARALLEL_MACS: usize = 2 * 1024 * 1024;
const MIN_TASK_MACS: usize = 256 * 1024;

impl Affine {
    pub(super) fn execute_frames(
        &self,
        input: &[f32],
        output: &mut [f32],
        frames: usize,
    ) -> Result<(), MatrixError> {

        if frames < 8 {
            return self.execute_block(input, output, None);
        }
        let cancellation = execution::current();
        let macs = self.input_channels().saturating_mul(self.output_channels());
        if frames.saturating_mul(macs) < MIN_PARALLEL_MACS {
            return self.execute_block(input, output, cancellation.as_ref());
        }
        let pool = parallel::pool().map_err(MatrixError::Parallel)?;
        let grain = frames
            .div_ceil(pool.current_num_threads() * 2)
            .max(MIN_TASK_MACS.div_ceil(macs))
            .min(frames);
        if pool.current_num_threads() == 1 || grain == frames {
            return self.execute_block(input, output, cancellation.as_ref());
        }
        #[cfg(feature = "synth-profile")]
        let work = crate::synthesis::profiling::parallel_work("kernel.affine.blocks");
        pool.install(|| {
            output
                .par_chunks_mut(grain * self.output_channels())
                .enumerate()
                .try_for_each(|(index, target)| {
                    let first = index * grain * self.input_channels();
                    let count = target.len() / self.output_channels() * self.input_channels();
                    #[cfg(feature = "synth-profile")]
                    return work.measure(|| {
                        self.execute_block(
                            &input[first..first + count],
                            target,
                            cancellation.as_ref(),
                        )
                    });
                    #[cfg(not(feature = "synth-profile"))]
                    self.execute_block(&input[first..first + count], target, cancellation.as_ref())
                })
        })
    }

    fn execute_block(
        &self,
        input: &[f32],
        output: &mut [f32],
        cancellation: Option<&Cancellation>,
    ) -> Result<(), MatrixError> {
        let in_ch = self.input_channels();
        let out_ch = self.output_channels();
        let frames = output.len() / out_ch;
        if !self.matrix.has_integer_execution() && frames >= 4 && in_ch > 0 && out_ch > 0 {
            let weights = self.matrix.values();
            const CHUNK_FRAMES: usize = 64;
            for (in_chunk, out_chunk) in input
                .chunks(CHUNK_FRAMES * in_ch)
                .zip(output.chunks_mut(CHUNK_FRAMES * out_ch))
            {
                if cancellation.is_some_and(Cancellation::is_cancelled) {
                    return Err(MatrixError::Cancelled);
                }
                let m = out_chunk.len() / out_ch;
                unsafe {
                    matrixmultiply::sgemm(
                        m,
                        in_ch,
                        out_ch,
                        1.0,
                        in_chunk.as_ptr(),
                        in_ch as isize,
                        1,
                        weights.as_ptr(),
                        1,
                        in_ch as isize,
                        0.0,
                        out_chunk.as_mut_ptr(),
                        out_ch as isize,
                        1,
                    );
                }
                if let Some(bias) = &self.bias {
                    for frame_out in out_chunk.chunks_exact_mut(out_ch) {
                        for (value, &b) in frame_out.iter_mut().zip(bias.iter()) {
                            *value += b;
                        }
                    }
                }
            }
            return Ok(());
        }
        for (input, output) in input
            .chunks_exact(self.input_channels())
            .zip(output.chunks_exact_mut(self.output_channels()))
        {
            if cancellation.is_some_and(Cancellation::is_cancelled) {
                return Err(MatrixError::Cancelled);
            }
            if self.matrix.integer_frame(input,output,false) {
                if let Some(bias)=&self.bias {for (value,bias) in output.iter_mut().zip(bias.iter()) {*value+=bias;}}
                continue;
            }
            for (channel, target) in output.iter_mut().enumerate() {
                let mut value = baseline_dot(self.matrix.row(channel), input);

                if let Some(bias) = &self.bias {
                    value += bias[channel];
                }
                *target = value;
            }
        }
        Ok(())
    }
}
