//! Whisper modelleri: kurulu olanlar ve uygulama içinden indirme (yalnızca kullanıcı isterse).

use std::path::PathBuf;

use serde::Serialize;

use crate::download::{exclusive, fetch, Remote};
use crate::i18n::t;
use crate::paths::whisper_dir;
use crate::settings::Settings;

struct Known {
    name: &'static str,
    remote: Remote,
}

const fn known(name: &'static str, path: &'static str, bytes: u64, sha256: &'static str) -> Known {
    Known { name, remote: Remote { path, bytes, sha256 } }
}

/// Kaliteye göre en iyiden başlayarak.
const CATALOG: [Known; 5] = [
    known("Large v3 Turbo", "ggerganov/whisper.cpp/resolve/main/ggml-large-v3-turbo.bin", 1_624_555_275, "1fc70f774d38eb169993ac391eea357ef47c88757ef72ee5943879b7e8e2bc69"),
    known("Large v3 Turbo Q5", "ggerganov/whisper.cpp/resolve/main/ggml-large-v3-turbo-q5_0.bin", 574_041_195, "394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2"),
    known("Small", "ggerganov/whisper.cpp/resolve/main/ggml-small.bin", 487_601_967, "1be3a9b2063867b937e64e2ec7483364a79917e157fa98c5d94b5c1fffea987b"),
    known("Small Q5", "ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin", 190_085_487, "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb"),
    known("Base", "ggerganov/whisper.cpp/resolve/main/ggml-base.bin", 147_951_465, "60ed5bc3dd14eea856493d334349b405782ddcaf0028d4b5df4088345fba2efe"),
];

const RECOMMENDED: &str = "ggml-large-v3-turbo-q5_0.bin";

#[derive(Serialize)]
pub struct Entry {
    file: String,
    name: String,
    bytes: u64,
    installed: bool,
    recommended: bool,
}

pub fn installed() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(whisper_dir())
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.to_lowercase().ends_with(".bin"))
        .collect();
    v.sort_by_key(|n| CATALOG.iter().position(|k| k.remote.file() == n).unwrap_or(usize::MAX));
    v
}

pub fn list() -> Vec<Entry> {
    let have = installed();
    let known = CATALOG.iter().map(|k| Entry {
        file: k.remote.file().into(),
        name: k.name.into(),
        bytes: k.remote.bytes,
        installed: have.iter().any(|h| h == k.remote.file()),
        recommended: k.remote.file() == RECOMMENDED,
    });
    // Kullanıcının klasöre kendi koyduğu modeller
    let own = have.iter().filter(|h| CATALOG.iter().all(|k| k.remote.file() != h.as_str())).map(|h| Entry {
        file: h.clone(),
        name: h.trim_start_matches("ggml-").trim_end_matches(".bin").into(),
        bytes: std::fs::metadata(whisper_dir().join(h)).map_or(0, |m| m.len()),
        installed: true,
        recommended: false,
    });
    known.chain(own).collect()
}

/// Seçili model; seçim boşsa ya da silinmişse kurulu modellerin en iyisi.
pub fn selected(s: &Settings) -> Option<PathBuf> {
    let have = installed();
    let name = have.iter().find(|h| **h == s.dictation.model).or(have.first())?;
    Some(whisper_dir().join(name))
}

/// Modeli indirir, SHA-256 özetini doğrular ve ancak ondan sonra yerine koyar.
pub fn download(file: &str, progress: impl Fn(u64, u64)) -> Result<(), String> {
    let known = CATALOG.iter().find(|k| k.remote.file() == file).ok_or_else(|| t("e_download"))?;
    exclusive(|| fetch(&known.remote, &whisper_dir().join(file), &|done| progress(done, known.remote.bytes)))
}

pub fn delete(file: &str) -> Result<(), String> {
    // Yalnızca model klasöründeki dosya adı kabul edilir, yol değil.
    if !installed().iter().any(|h| h == file) {
        return Err(t("e_download"));
    }
    super::stop_engine();
    std::fs::remove_file(whisper_dir().join(file)).map_err(|e| e.to_string())
}
