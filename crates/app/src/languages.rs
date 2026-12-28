//! Desteklenen çeviri dilleri, arama ve ad gösterimi.

use std::sync::OnceLock;

use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

use crate::i18n;

pub struct Language {
    pub code: String,
    pub turkish: String,
    pub native: String,
    pub english: String,
}

pub fn all() -> &'static [Language] {
    static L: OnceLock<Vec<Language>> = OnceLock::new();
    L.get_or_init(|| {
        serde_json::from_str::<Vec<[String; 4]>>(include_str!("languages.json"))
            .expect("geçerli dil listesi")
            .into_iter()
            .map(|[code, turkish, native, english]| Language { code, turkish, native, english })
            .collect()
    })
}

/// Bilinmeyen kod olduğu gibi, boş kod "auto" döner.
pub fn normalize(code: &str) -> String {
    let low = code.trim().replace('_', "-").to_lowercase();
    if low.is_empty() || low == "auto" {
        return "auto".into();
    }
    let alias = |c: &str| {
        Some(match c {
            "zh" => "zh-CN",
            "iw" => "he",
            "nb" | "nn" => "no",
            "fil" => "tl",
            _ => return None,
        })
    };
    let exact = |c: &str| all().iter().find(|l| l.code.to_lowercase() == c).map(|l| l.code.clone()).or_else(|| alias(c).map(Into::into));
    exact(&low).or_else(|| exact(low.split('-').next()?)).unwrap_or_else(|| code.trim().into())
}

fn find(code: &str) -> Option<&'static Language> {
    let code = normalize(code);
    all().iter().find(|l| l.code == code)
}

/// Kullanıcıya gösterilecek kısa ad: Türkçe arayüzde Türkçe, diğerlerinde dilin kendi adı.
pub fn display(code: &str) -> String {
    match find(code) {
        Some(l) if i18n::language() == "tr" => l.turkish.clone(),
        Some(l) => l.native.clone(),
        None if normalize(code) == "auto" => i18n::t("auto_detect"),
        None => code.into(),
    }
}

/// Model istemlerinde kullanılan İngilizce ad.
pub fn english(code: &str) -> String {
    find(code).map_or_else(|| code.into(), |l| l.english.clone())
}

/// Aynı dil mi? (zh-CN / zh gibi bölge farkları yok sayılır.)
pub fn same(a: &str, b: &str) -> bool {
    let base = |c: &str| normalize(c).split('-').next().unwrap_or("").to_string();
    base(a) == base(b)
}

/// Büyük/küçük harf ve aksan duyarsız karşılaştırma biçimi (İ/ı dahil).
pub fn fold(text: &str) -> String {
    text.replace(['İ', 'I', 'ı'], "i").to_lowercase().nfkd().filter(|c| !is_combining_mark(*c)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_and_compares() {
        assert_eq!(normalize("zh"), "zh-CN");
        assert_eq!(normalize("pt-BR"), "pt");
        assert_eq!(normalize(""), "auto");
        assert!(same("zh-TW", "zh"));
        assert!(!same("tr", "en"));
        assert_eq!(english("tr"), "Turkish");
    }

    #[test]
    fn folds_turkish_letters() {
        assert_eq!(fold("SİL"), fold("sil"));
        assert_eq!(fold("Gönder"), "gonder");
        assert_eq!(fold("ISPARTA ışık"), "isparta isik");
    }
}
