//! Arayüz çevirileri. Metinler `ui/i18n/<dil>.json` dosyalarındadır; arayüz ve arka uç aynı kaynağı kullanır.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;

type Table = HashMap<String, String>;

macro_rules! tables {
    ($($code:literal => $native:literal),* $(,)?) => {
        /// (kod, yerel ad)
        pub const UI_LANGUAGES: &[(&str, &str)] = &[$(($code, $native)),*];
        const SOURCES: &[&str] = &[$(include_str!(concat!("../../../ui/i18n/", $code, ".json"))),*];
    };
}

tables! {
    "tr" => "Türkçe", "en" => "English", "fr" => "Français", "de" => "Deutsch", "ru" => "Русский", "ar" => "العربية",
    "zh-CN" => "简体中文", "ja" => "日本語", "ko" => "한국어", "es" => "Español", "he" => "עברית",
}

static CURRENT: AtomicUsize = AtomicUsize::new(0);

fn parsed() -> &'static [Table] {
    static T: OnceLock<Vec<Table>> = OnceLock::new();
    T.get_or_init(|| SOURCES.iter().map(|s| serde_json::from_str(s).expect("geçerli çeviri dosyası")).collect())
}

fn index(code: &str) -> usize {
    let low = code.trim().replace('_', "-").to_lowercase();
    let base = match low.split('-').next().unwrap_or("") {
        "iw" => "he",
        b => b,
    };
    UI_LANGUAGES
        .iter()
        .position(|(c, _)| c.to_lowercase() == low)
        .or_else(|| UI_LANGUAGES.iter().position(|(c, _)| c.split('-').next() == Some(base)))
        .unwrap_or(0)
}

pub fn normalize(code: &str) -> &'static str {
    UI_LANGUAGES[index(code)].0
}

pub fn set_language(code: &str) {
    CURRENT.store(index(code), Ordering::Relaxed);
}

pub fn language() -> &'static str {
    UI_LANGUAGES[CURRENT.load(Ordering::Relaxed)].0
}

/// Etkin dilin tüm metinleri; eksikler İngilizceden tamamlanır.
pub fn bundle() -> Table {
    let mut out = parsed()[1].clone();
    out.extend(parsed()[CURRENT.load(Ordering::Relaxed)].clone());
    out
}

pub fn t(key: &str) -> String {
    let tables = parsed();
    tables[CURRENT.load(Ordering::Relaxed)].get(key).or_else(|| tables[1].get(key)).cloned().unwrap_or_else(|| key.into())
}

pub fn tf(key: &str, args: &[(&str, &str)]) -> String {
    args.iter().fold(t(key), |s, (k, v)| s.replace(&format!("{{{k}}}"), v))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_codes() {
        assert_eq!(normalize("zh_TW"), "zh-CN");
        assert_eq!(normalize("iw"), "he");
        assert_eq!(normalize("EN-us"), "en");
        assert_eq!(normalize("xx"), "tr");
    }

    /// Her dilde aynı anahtarlar ve aynı yer tutucular bulunmalı.
    #[test]
    fn all_languages_are_complete() {
        let re = regex::Regex::new(r"\{[a-z_]+\}").unwrap();
        let slots = |s: &str| {
            let mut v: Vec<_> = re.find_iter(s).map(|m| m.as_str().to_string()).collect();
            v.sort();
            v
        };
        let tr = &parsed()[0];
        for ((code, _), table) in UI_LANGUAGES.iter().zip(parsed()) {
            for (k, v) in tr {
                let other = table.get(k).unwrap_or_else(|| panic!("{code}: '{k}' eksik"));
                assert_eq!(slots(v), slots(other), "{code}: '{k}' yer tutucuları farklı");
            }
            assert_eq!(table.len(), tr.len(), "{code}: fazladan anahtar var");
        }
    }
}
