//! Günlük. Kural: kullanıcı metni ve API anahtarları asla yazılmaz; yalnızca uzunluk, süre, hata türü gibi bilgiler.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::sync::{Mutex, OnceLock};

use regex::Regex;

const MAX_BYTES: u64 = 512_000;
static FILE: OnceLock<Mutex<Option<File>>> = OnceLock::new();

/// Bir anahtar yanlışlıkla mesaja sızarsa maskeler.
pub fn redact(text: &str) -> String {
    static RULES: OnceLock<Vec<(Regex, &str)>> = OnceLock::new();
    let rules = RULES.get_or_init(|| {
        [
            (r"AIza[0-9A-Za-z_\-]{20,}", "AIza***"),
            (r"sk-[A-Za-z0-9_\-]{12,}", "sk-***"),
            (r"(?i)(bearer\s+)[A-Za-z0-9._\-]{8,}", "${1}***"),
            (r"(?i)([?&]key=)[^&\s]+", "${1}***"),
            (r#"(?i)((?:api[_-]?key|x-goog-api-key|password|token|secret)['"]?\s*[:=]\s*['"]?)[^\s'",}]+"#, "${1}***"),
        ]
        .into_iter()
        .map(|(p, r)| (Regex::new(p).expect("sabit desen"), r))
        .collect()
    });
    rules.iter().fold(text.to_string(), |t, (re, rep)| re.replace_all(&t, *rep).into_owned())
}

fn open() -> Option<File> {
    let path = crate::paths::log_path();
    if std::fs::metadata(&path).is_ok_and(|m| m.len() > MAX_BYTES) {
        let _ = std::fs::rename(&path, path.with_extension("log.1"));
    }
    OpenOptions::new().create(true).append(true).open(path).ok()
}

pub fn write(level: &str, module: &str, msg: &str) {
    let line = format!("{} {level} {module}: {}\n", chrono::Local::now().format("%Y-%m-%d %H:%M:%S%.3f"), redact(msg));
    if cfg!(debug_assertions) {
        eprint!("{line}");
    }
    if let Ok(mut f) = FILE.get_or_init(|| Mutex::new(open())).lock() {
        if let Some(f) = f.as_mut() {
            let _ = f.write_all(line.as_bytes());
        }
    }
}

#[macro_export]
macro_rules! info {
    ($($a:tt)*) => { $crate::log::write("INFO", module_path!(), &format!($($a)*)) };
}
#[macro_export]
macro_rules! warn {
    ($($a:tt)*) => { $crate::log::write("WARN", module_path!(), &format!($($a)*)) };
}

#[cfg(test)]
mod tests {
    use super::redact;

    #[test]
    fn masks_secrets() {
        assert!(!redact("key AIzaSyA1234567890abcdefghijklmn").contains("1234567890"));
        assert_eq!(redact("Authorization: Bearer abcdefghijkl"), "Authorization: Bearer ***");
        assert_eq!(redact("https://x/y?key=gizli&b=1"), "https://x/y?key=***&b=1");
        assert_eq!(redact("len=42 provider=gemini"), "len=42 provider=gemini");
    }
}
