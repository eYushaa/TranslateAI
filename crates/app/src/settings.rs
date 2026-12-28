//! Kullanıcı ayarları (JSON). API anahtarları burada TUTULMAZ (bkz. `secrets`).
//! Biçim Python sürümüyle uyumludur; bilinmeyen anahtarlar ve yanlış tipler yok sayılır.

use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const PROVIDER_IDS: [&str; 5] = ["translateai", "google", "local_llm", "lmstudio", "gemini"];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct General {
    pub ui_language: String,
    /// "system" | "light" | "dark"
    pub theme: String,
    pub start_with_windows: bool,
    pub minimize_to_tray: bool,
    pub notify_on_done: bool,
    pub auto_detect_source: bool,
    pub keep_original_on_failure: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Languages {
    /// Kullanıcının ana dili: gelen metinler buna çevrilir.
    pub preferred_target: String,
    /// Boş = ana dil.
    pub alt_b_target: String,
    pub alt_n_target: String,
    pub source: String,
    /// Boş = varsayılan istem.
    pub prompt: String,
    pub recent_targets: Vec<String>,
    pub context_enabled: bool,
    pub context_max_messages: usize,
    pub context_ttl_minutes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Endpoint {
    pub base_url: String,
    pub model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Google {
    /// true: resmî Cloud Translation API (anahtar gerekir).
    pub use_cloud_api: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Engine {
    pub model: String,
    pub n_ctx: u32,
    pub max_n_ctx: u32,
    pub auto_expand_ctx: bool,
    pub dynamic_context_trim: bool,
    pub n_gpu_layers: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Providers {
    pub active: String,
    pub auto_fallback: bool,
    pub fallback_order: Vec<String>,
    pub timeout_seconds: u64,
    pub translateai: Engine,
    pub local_llm: Endpoint,
    pub lmstudio: Endpoint,
    pub gemini: Endpoint,
    pub google: Google,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hotkeys {
    pub enabled: bool,
    pub alt_b: String,
    pub alt_n: String,
    pub alt_m: String,
    pub alt_v: String,
    pub alt_c: String,
    pub alt_o: String,
    pub alt_d: String,
}

impl Hotkeys {
    pub fn bindings(&self) -> [(&'static str, &str); 7] {
        [
            ("alt_b", &self.alt_b),
            ("alt_n", &self.alt_n),
            ("alt_d", &self.alt_d),
            ("alt_o", &self.alt_o),
            ("alt_m", &self.alt_m),
            ("alt_v", &self.alt_v),
            ("alt_c", &self.alt_c),
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ocr {
    /// "auto" (Windows → yerel model → Gemini) | "windows" | "local" | "gemini"
    pub engine: String,
    pub fallback_to_ai: bool,
    pub copy_to_clipboard: bool,
    pub show_notification: bool,
    pub target_language: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dictation {
    /// true: konuşulanı çevirerek yaz; false: konuşulan dilde yaz.
    pub translate: bool,
    /// Konuşulan dil. Boş = arayüz dili, "auto" = otomatik algıla.
    pub source: String,
    /// Boş = Alt+B hedef dili.
    pub target: String,
    /// `models/whisper` altındaki dosya adı. Boş = kurulu modellerin en iyisi.
    pub model: String,
    /// Boş = sistemin varsayılan mikrofonu.
    pub microphone: String,
    pub use_gpu: bool,
    /// Cümle bitmeden canlı taslağı metin alanına yaz.
    pub type_live: bool,
    /// Cümle bitince çeviriyi ana dildeki cümleyle karşılaştırıp düzelt.
    pub verify: bool,
    pub voice_commands: bool,
    /// "enter" | "ctrl_enter"
    pub send_key: String,
    /// Cümlenin bittiğine karar vermek için beklenen sessizlik.
    pub pause_ms: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Privacy {
    pub history_enabled: bool,
    pub cache_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub version: u32,
    pub general: General,
    pub languages: Languages,
    pub ocr: Ocr,
    pub dictation: Dictation,
    pub providers: Providers,
    pub hotkeys: Hotkeys,
    pub privacy: Privacy,
}

fn endpoint(url: &str, model: &str) -> Endpoint {
    Endpoint { base_url: url.into(), model: model.into() }
}

impl Default for Settings {
    fn default() -> Self {
        let list = |items: &[&str]| items.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        Settings {
            version: 2,
            general: General {
                ui_language: "tr".into(),
                theme: "system".into(),
                start_with_windows: false,
                minimize_to_tray: true,
                notify_on_done: true,
                auto_detect_source: true,
                keep_original_on_failure: true,
            },
            languages: Languages {
                preferred_target: "en".into(),
                alt_b_target: String::new(),
                alt_n_target: String::new(),
                source: "auto".into(),
                prompt: String::new(),
                recent_targets: list(&["en", "tr", "de", "es", "fr", "ru"]),
                context_enabled: true,
                context_max_messages: 5,
                context_ttl_minutes: 30,
            },
            ocr: Ocr {
                engine: "auto".into(),
                fallback_to_ai: true,
                copy_to_clipboard: false,
                show_notification: true,
                target_language: String::new(),
            },
            dictation: Dictation {
                translate: true,
                source: String::new(),
                target: String::new(),
                model: String::new(),
                microphone: String::new(),
                use_gpu: true,
                type_live: true,
                verify: true,
                voice_commands: true,
                send_key: "enter".into(),
                pause_ms: 700,
            },
            providers: Providers {
                active: "translateai".into(),
                auto_fallback: false,
                fallback_order: list(&["translateai", "lmstudio", "local_llm", "gemini", "google"]),
                timeout_seconds: 30,
                translateai: Engine {
                    model: String::new(),
                    n_ctx: 4096,
                    max_n_ctx: 10_000,
                    auto_expand_ctx: true,
                    dynamic_context_trim: true,
                    n_gpu_layers: -1,
                },
                local_llm: endpoint("http://localhost:11434/v1", ""),
                lmstudio: endpoint("http://localhost:1234/v1", ""),
                gemini: endpoint("https://generativelanguage.googleapis.com/v1beta", "gemini-3.8-flash"),
                google: Google { use_cloud_api: false },
            },
            hotkeys: Hotkeys {
                enabled: true,
                alt_b: "Alt+B".into(),
                alt_n: "Alt+N".into(),
                alt_m: "Alt+M".into(),
                alt_v: "Alt+V".into(),
                alt_c: "Alt+C".into(),
                alt_o: "Alt+O".into(),
                alt_d: "Alt+D".into(),
            },
            privacy: Privacy { history_enabled: false, cache_enabled: true },
        }
    }
}

impl Settings {
    pub fn target_for(&self, action: &str) -> String {
        let l = &self.languages;
        let specific = match action {
            "alt_b" => &l.alt_b_target,
            "alt_n" => &l.alt_n_target,
            "alt_o" => &self.ocr.target_language,
            "alt_d" if self.dictation.target.is_empty() => &l.alt_b_target,
            "alt_d" => &self.dictation.target,
            _ => &l.preferred_target,
        };
        if specific.is_empty() { l.preferred_target.clone() } else { specific.clone() }
    }

    /// Dikte dili; `None` → Whisper kendisi algılar.
    pub fn dictation_source(&self) -> Option<String> {
        match self.dictation.source.as_str() {
            "auto" => None,
            "" => Some(self.general.ui_language.clone()),
            s => Some(s.to_string()),
        }
    }

    fn sanitize(mut self) -> Self {
        let e = &mut self.providers.translateai;
        e.n_ctx = e.n_ctx.max(512);
        e.max_n_ctx = e.max_n_ctx.clamp(e.n_ctx, 200_000);
        if !PROVIDER_IDS.contains(&self.providers.active.as_str()) {
            self.providers.active = "google".into();
        }
        self.providers.timeout_seconds = self.providers.timeout_seconds.clamp(3, 600);
        self.languages.context_max_messages = self.languages.context_max_messages.clamp(1, 20);
        self.languages.context_ttl_minutes = self.languages.context_ttl_minutes.max(1);
        self.dictation.pause_ms = self.dictation.pause_ms.clamp(300, 3000);
        self.general.ui_language = crate::i18n::normalize(&self.general.ui_language).to_string();
        if self.languages.prompt.trim() == crate::prompts::OLD_DEFAULT {
            self.languages.prompt.clear();
        }
        self.general.keep_original_on_failure = true;
        self.version = 2;
        self
    }

    /// Kısmi/eski/bozuk alanlı JSON'u varsayılanların üzerine işler.
    pub fn from_value(data: &Value) -> Self {
        let mut base = serde_json::to_value(Settings::default()).expect("varsayılan ayarlar");
        merge(&mut base, data);
        serde_json::from_value::<Settings>(base).unwrap_or_default().sanitize()
    }
}

/// Yalnızca tanımlı alanları ve doğru tipleri alır.
fn merge(base: &mut Value, data: &Value) {
    match (base, data) {
        (Value::Object(b), Value::Object(d)) => {
            for (k, v) in b.iter_mut() {
                if let Some(new) = d.get(k) {
                    merge(v, new);
                }
            }
        }
        (Value::Array(b), Value::Array(d)) => *b = d.iter().filter(|v| v.is_string()).cloned().collect(),
        (b @ Value::Bool(_), d @ Value::Bool(_)) | (b @ Value::String(_), d @ Value::String(_)) => *b = d.clone(),
        (Value::Number(b), Value::Number(d)) if d.is_i64() && (b.as_i64().unwrap_or(0) < 0 || d.is_u64()) => *b = d.clone(),
        _ => {}
    }
}

/// Anlık görüntüler kilitsiz paylaşılır; yazma tek noktadan geçer.
pub struct Store {
    path: PathBuf,
    current: RwLock<Arc<Settings>>,
    pub first_run: bool,
}

impl Store {
    pub fn open(path: &Path) -> Self {
        let raw = std::fs::read_to_string(path);
        let first_run = matches!(&raw, Err(e) if e.kind() == std::io::ErrorKind::NotFound);
        let settings = match raw.ok().map(|t| serde_json::from_str::<Value>(t.trim_start_matches('\u{feff}'))) {
            Some(Ok(v)) if v.is_object() => Settings::from_value(&v),
            Some(_) => {
                let _ = std::fs::rename(path, path.with_extension("corrupt.json"));
                Settings::default().sanitize()
            }
            None => Settings::default().sanitize(),
        };
        crate::i18n::set_language(&settings.general.ui_language);
        Store { path: path.into(), current: RwLock::new(Arc::new(settings)), first_run }
    }

    pub fn get(&self) -> Arc<Settings> {
        self.current.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn update(&self, change: impl FnOnce(&mut Settings)) -> std::io::Result<Arc<Settings>> {
        let mut guard = self.current.write().unwrap_or_else(|e| e.into_inner());
        let mut next = (**guard).clone();
        change(&mut next);
        let next = Arc::new(next.sanitize());
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        // Atomik değiştirme: yarım yazılmış ayar dosyası oluşmaz.
        let tmp = self.path.with_extension("tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(&*next)?)?;
        std::fs::rename(&tmp, &self.path)?;
        crate::i18n::set_language(&next.general.ui_language);
        *guard = next.clone();
        Ok(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn python_settings_are_kept() {
        let s = Settings::from_value(&json!({
            "version": 1,
            "languages": {"preferred_target": "tr", "alt_b_target": "ar", "context_max_messages": 10},
            "providers": {"translateai": {"model": "a.gguf", "n_gpu_layers": -1}, "gemini": {"model": "gemini-2.5-flash"}},
            "unknown": 5
        }));
        assert_eq!(s.target_for("alt_b"), "ar");
        assert_eq!(s.target_for("alt_n"), "tr");
        assert_eq!(s.target_for("alt_d"), "ar");
        assert_eq!(s.languages.context_max_messages, 10);
        assert_eq!(s.providers.translateai.model, "a.gguf");
        assert_eq!(s.providers.gemini.model, "gemini-2.5-flash");
        assert_eq!(s.hotkeys.alt_d, "Alt+D");
    }

    #[test]
    fn saved_old_default_prompt_moves_to_the_new_one() {
        let prompt = |p: &str| Settings::from_value(&json!({"languages": {"prompt": p}})).languages.prompt;
        assert_eq!(prompt(crate::prompts::OLD_DEFAULT), "");
        let own = format!("{}\n- Kendi kuralım", crate::prompts::OLD_DEFAULT);
        assert_eq!(prompt(&own), own);
    }

    #[test]
    fn wrong_types_fall_back_to_defaults() {
        let s = Settings::from_value(&json!({
            "general": {"notify_on_done": "evet", "ui_language": 3},
            "providers": {"active": "yok", "timeout_seconds": -4, "translateai": {"n_gpu_layers": 20}},
            "dictation": {"pause_ms": 1}
        }));
        assert!(s.general.notify_on_done);
        assert_eq!(s.general.ui_language, "tr");
        assert_eq!(s.providers.active, "google");
        assert_eq!(s.providers.timeout_seconds, 30);
        assert_eq!(s.providers.translateai.n_gpu_layers, 20);
        assert_eq!(s.dictation.pause_ms, 300);
    }

    #[test]
    fn corrupt_file_is_backed_up() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, "{bozuk").unwrap();
        let store = Store::open(&path);
        assert!(!store.first_run);
        assert!(dir.path().join("settings.corrupt.json").exists());
        store.update(|s| s.languages.alt_b_target = "de".into()).unwrap();
        assert_eq!(Store::open(&path).get().languages.alt_b_target, "de");
    }
}
