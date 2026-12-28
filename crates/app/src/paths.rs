//! Uygulama veri dizinleri. Python sürümüyle aynı konumlar kullanılır; ayarlar ve geçmiş olduğu gibi devam eder.

use std::path::PathBuf;

use crate::APP_NAME;

fn env_path(names: &[&str]) -> Option<PathBuf> {
    names.iter().find_map(|n| std::env::var_os(n)).filter(|v| !v.is_empty()).map(PathBuf::from)
}

/// Ayar, geçmiş ve günlük dizini (`%APPDATA%\TranslateAI`).
pub fn data_dir() -> PathBuf {
    let dir = env_path(&["TRANSLATEAI_HOME", "AITRANSLATOR_HOME"])
        .unwrap_or_else(|| env_path(&["APPDATA"]).unwrap_or_else(std::env::temp_dir).join(APP_NAME));
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn exe_dir() -> PathBuf {
    std::env::current_exe().ok().and_then(|p| p.parent().map(PathBuf::from)).unwrap_or_default()
}

/// Yerel `.gguf` modellerinin dizini (`<uygulama>\models`).
pub fn models_dir() -> PathBuf {
    let dir = env_path(&["TRANSLATEAI_MODELS_DIR", "AITRANSLATOR_MODELS_DIR"]).unwrap_or_else(|| exe_dir().join("models"));
    let _ = std::fs::create_dir_all(&dir);
    dir
}

/// Whisper (konuşma tanıma) modelleri çeviri modelleriyle karışmasın diye alt dizinde durur.
pub fn whisper_dir() -> PathBuf {
    let dir = models_dir().join("whisper");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn settings_path() -> PathBuf {
    data_dir().join("settings.json")
}
pub fn history_path() -> PathBuf {
    data_dir().join("history.jsonl")
}
pub fn log_path() -> PathBuf {
    data_dir().join("translateai.log")
}
