use super::Catalogue;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    sync::OnceLock,
};

const BUILTINS: &[(&str, &str)] = &[
    ("en-us", "English"),
    ("zh-cn", "简体中文"),
    ("zh-tw", "繁體中文"),
    ("ja-jp", "日本語"),
    ("ko-kr", "한국어"),
    ("de-de", "Deutsch"),
    ("es-la", "Español"),
    ("fr-fr", "Français"),
    ("pt-br", "Português"),
    ("ru-ru", "Русский"),
    ("vi-vn", "Tiếng Việt"),
];

struct Registry {
    names: Vec<(String, String)>,
    catalogue: Catalogue,
}

fn search_directories() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(parent) = exe.parent()
    {
        dirs.push(parent.to_path_buf());
        #[cfg(target_os = "macos")]
        if let Some(contents) = parent.parent() {
            dirs.push(contents.join("Resources"));
        }
    }
    // Reverse resource_directories so user-specific directories override system/exe defaults.
    let mut resources = crate::platform::resource_directories();
    resources.reverse();
    for dir in resources {
        if !dirs.contains(&dir) {
            dirs.push(dir);
        }
    }
    dirs
}

fn valid_locale_key(stem: &str) -> Option<String> {
    let key = stem.to_ascii_lowercase().replace('_', "-");
    key.split('-')
        .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric()))
        .then_some(key)
}

fn load_external_locales(
    root: &Path,
    names: &mut Vec<(String, String)>,
    catalogue: &mut Catalogue,
) {
    let locales_dir = root.join("locales");
    if !locales_dir.is_dir() {
        return;
    }

    let catalogue_path = locales_dir.join("catalogue.json");
    if catalogue_path.is_file()
        && let Ok(text) = fs::read_to_string(&catalogue_path)
        && let Ok(external) = serde_json::from_str::<Catalogue>(text.trim_start_matches('\u{feff}'))
    {
        catalogue.keys.extend(external.keys);
        for (lang, entries) in external.locales {
            let target = catalogue.locales.entry(lang).or_default();
            for (k, v) in entries {
                if !v.trim().is_empty() {
                    target.insert(k, v);
                }
            }
        }
    }

    let Ok(files) = fs::read_dir(&locales_dir) else {
        return;
    };
    let mut json_files: Vec<PathBuf> = files
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file()
                && path
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
        })
        .collect();
    json_files.sort();

    for path in json_files {
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        if stem.eq_ignore_ascii_case("catalogue") || stem.eq_ignore_ascii_case("keys") {
            continue;
        }
        let Some(key) = valid_locale_key(stem) else {
            continue;
        };
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(mut entries) =
            serde_json::from_str::<BTreeMap<String, String>>(text.trim_start_matches('\u{feff}'))
        else {
            continue;
        };
        let label = entries
            .remove("_language_name")
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty());
        if let Some(label) = label {
            if let Some((_, existing)) = names.iter_mut().find(|(code, _)| code == &key) {
                *existing = label;
            } else {
                names.push((key.clone(), label));
            }
        }
        let target = catalogue.locales.entry(key).or_default();
        for (k, v) in entries {
            if !k.is_empty() && !v.trim().is_empty() {
                target.insert(k, v);
            }
        }
    }
}

fn registry() -> &'static Registry {
    static REGISTRY: OnceLock<Registry> = OnceLock::new();
    REGISTRY.get_or_init(|| {
        let mut catalogue: Catalogue =
            serde_json::from_str(include_str!("../../assets/locales/catalogue.json"))
                .expect("validated embedded editor translations");
        let mut names: Vec<_> = BUILTINS
            .iter()
            .map(|&(key, name)| (key.to_owned(), name.to_owned()))
            .collect();

        for root in search_directories() {
            load_external_locales(&root, &mut names, &mut catalogue);

            let Ok(files) = fs::read_dir(root.join("translations")) else {
                continue;
            };
            for file in files.flatten() {
                let path = file.path();
                if !path
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("txt"))
                    || !path.is_file()
                {
                    continue;
                }
                let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                    continue;
                };
                let Some(key) = valid_locale_key(stem) else {
                    continue;
                };
                let Ok(text) = fs::read_to_string(path) else {
                    continue;
                };
                let mut name = None;
                let mut values = BTreeMap::new();
                for line in text.trim_start_matches('\u{feff}').lines().map(str::trim) {
                    if let Some(label) = line.strip_prefix("language:") {
                        name = Some(label.trim().to_owned());
                    } else if let Some((source, target)) = pair(line)
                        && !source.is_empty()
                        && !target.trim().is_empty()
                    {
                        values.insert(source, target);
                    }
                }
                if let Some(label) = name.filter(|s| !s.is_empty())
                    && !values.is_empty()
                {
                    if !names.iter().any(|(code, _)| code == &key) {
                        names.push((key.clone(), label));
                    }
                    catalogue.locales.entry(key).or_default().extend(values);
                }
            }
        }
        Registry { names, catalogue }
    })
}

pub(super) fn catalogue() -> &'static Catalogue {
    &registry().catalogue
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Language(pub(super) usize);

impl Language {
    pub fn all() -> impl Iterator<Item = Self> {
        (0..registry().names.len()).map(Self)
    }

    pub fn key(self) -> &'static str {
        &registry().names[self.0].0
    }

    pub fn name(self) -> &'static str {
        &registry().names[self.0].1
    }
}

impl Serialize for Language {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.key())
    }
}

impl<'de> Deserialize<'de> for Language {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let key = String::deserialize(deserializer)?;
        Ok(Self::all()
            .find(|language| language.key() == key)
            .unwrap_or_default())
    }
}

pub(crate) fn pair(line: &str) -> Option<(String, String)> {
    let (key, rest) = quoted(line)?;
    let rest = rest.trim_start().strip_prefix('=')?.trim_start();
    let (value, rest) = quoted(rest)?;
    let rest = rest.trim_start();
    (rest.is_empty() || rest.starts_with("//")).then_some((key, value))
}

fn quoted(text: &str) -> Option<(String, &str)> {
    if !text.starts_with('"') {
        return None;
    }
    let mut escaped = false;
    for (i, byte) in text.bytes().enumerate().skip(1) {
        if escaped {
            escaped = false;
            continue;
        }
        match byte {
            b'\\' => escaped = true,
            b'"' => {
                return serde_json::from_str(&text[..=i])
                    .ok()
                    .map(|value| (value, &text[i + 1..]));
            }
            _ => {}
        }
    }
    None
}
