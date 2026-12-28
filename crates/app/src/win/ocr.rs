//! Windows'un yerleşik OCR motoru (çevrimdışı).

use windows::core::Interface;
use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::{OcrEngine, OcrLine};
use windows::Storage::Streams::DataWriter;

use super::screen::Image;

pub fn installed_languages() -> Vec<String> {
    let list = || -> windows::core::Result<Vec<String>> {
        OcrEngine::AvailableRecognizerLanguages()?.into_iter().map(|l| Ok(l.LanguageTag()?.to_string())).collect()
    };
    list().unwrap_or_default()
}

pub struct Reading {
    pub text: String,
    /// 0–1: metnin ne kadarı gerçek sözcüğe benziyor. Bilmediği bir yazıyı okumaya çalışan motor
    /// (ör. Kiril harflerine bakan Türkçe motor) anlamsız harf dizileri üretir.
    pub quality: f32,
    /// Görüntüdeki yazının çoğu okunmuş görünüyor.
    pub complete: bool,
}

impl Reading {
    pub fn is_sure(&self) -> bool {
        self.quality >= 0.75 && self.complete
    }
}

/// Kurulu bütün dillerle okur ve en anlamlı sonucu seçer.
pub fn recognize(image: &Image) -> windows::core::Result<Reading> {
    // Küçük yazılar büyütülünce belirgin biçimde daha iyi okunur.
    let max = OcrEngine::MaxImageDimension()?;
    let scale = if image.height < 60 || image.width.max(image.height) < 400 { 2 } else { 1 };
    let img = if image.width.max(image.height) * scale <= max { upscale(image, scale) } else { image.clone() };

    let writer = DataWriter::new()?;
    writer.WriteBytes(&img.bgra)?;
    let bitmap =
        SoftwareBitmap::CreateCopyFromBuffer(&writer.DetachBuffer()?, BitmapPixelFormat::Bgra8, img.width as i32, img.height as i32)?;

    let mut engines: Vec<OcrEngine> = OcrEngine::TryCreateFromUserProfileLanguages().into_iter().filter(|e| !e.as_raw().is_null()).collect();
    for lang in OcrEngine::AvailableRecognizerLanguages()? {
        engines.extend(OcrEngine::TryCreateFromLanguage(&lang));
    }
    let mut best = Reading { text: String::new(), quality: 0.0, complete: false };
    let mut best_score = 0;
    for engine in engines {
        let result = engine.RecognizeAsync(&bitmap)?.join()?;
        let (mut lines, mut boxes) = (Vec::new(), Vec::new());
        for line in result.Lines()? {
            let words = words(&line)?;
            boxes.extend(words.iter().map(|(_, b)| *b));
            lines.push(join_words(&words));
        }
        let text = lines.join("\n").trim().to_string();
        let (good, bad) = plausible(&text);
        let score = good as i64 - bad as i64;
        if !text.is_empty() && (best.text.is_empty() || score > best_score) {
            best_score = score;
            best = Reading { text, quality: good as f32 / (good + bad).max(1) as f32, complete: covers_ink(&img, &boxes) };
        }
    }
    Ok(best)
}

/// Sol, üst, sağ, alt.
type Rect = [f32; 4];

fn words(line: &OcrLine) -> windows::core::Result<Vec<(String, Rect)>> {
    line.Words()?
        .into_iter()
        .map(|w| {
            let r = w.BoundingRect()?;
            Ok((w.Text()?.to_string(), [r.X, r.Y, r.X + r.Width, r.Y + r.Height]))
        })
        .collect()
}

fn is_rtl(c: char) -> bool {
    matches!(c, '\u{0590}'..='\u{08FF}' | '\u{FB1D}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFF}')
}

/// Sözcükler arasında boşluk bırakmayan yazılar (Çince, Japonca).
fn is_cjk(c: char) -> bool {
    matches!(c, '\u{3000}'..='\u{30FF}' | '\u{3400}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}' | '\u{FF00}'..='\u{FFEF}')
}

/// Windows sözcükleri soldan sağa verir: sağdan sola yazılan satırlar ters çevrilir, içlerindeki Latin parçalar çevrilmez.
fn join_words(words: &[(String, Rect)]) -> String {
    let rtl = |w: &str| w.chars().any(is_rtl);
    let mut order: Vec<&(String, Rect)> = words.iter().collect();
    let letters = |f: fn(char) -> bool| words.iter().flat_map(|(w, _)| w.chars()).filter(|c| c.is_alphabetic() && f(*c)).count();
    if letters(is_rtl) > letters(|c| !is_rtl(c)) {
        order.sort_by(|a, b| b.1[0].total_cmp(&a.1[0]));
        for run in order.chunk_by_mut(|a, b| rtl(&a.0) == rtl(&b.0)) {
            if !rtl(&run[0].0) {
                run.reverse();
            }
        }
    }
    let mut out = String::new();
    for (word, _) in order {
        let glued = out.chars().last().is_some_and(is_cjk) && word.chars().next().is_some_and(is_cjk);
        if !out.is_empty() && !glued {
            out.push(' ');
        }
        out.push_str(word);
    }
    out
}

/// (anlamlı, anlamsız) karakter sayısı.
fn plausible(text: &str) -> (usize, usize) {
    let mark = |c: char| matches!(c, '\u{0300}'..='\u{036F}');
    // Sözcüğün ORTASINDA bulunabilen işaretler; "apxe[o" ya da "DNI¯I" gibi diziler sözcük değildir.
    let joins = |c: char| c.is_alphanumeric() || is_cjk(c) || is_rtl(c) || mark(c) || ".,:;!?'’‘-–—…%/&+@#_·•=\\".contains(c);
    let (mut good, mut bad) = (0, 0);
    for chunk in text.split_whitespace() {
        let core = chunk.trim_matches(|c: char| !c.is_alphanumeric());
        // İşlev çağrısı: ad(değer)
        let broken = core.chars().any(|c| !joins(c) && !(c == '(' && chunk.ends_with(')')));
        for token in core.split(|c: char| !c.is_alphanumeric() && !mark(c)) {
            if token.chars().any(|c| !c.is_numeric()) {
                *(if !broken && word_like(token) { &mut good } else { &mut bad }) += token.chars().count();
            }
        }
    }
    let known = |c: char| joins(c) || c.is_whitespace() || "\"“”„()[]{}<>|*«»¿¡€$£₺©®™°~→✓".contains(c);
    bad += text.chars().filter(|c| !known(*c)).count();
    (good, bad)
}

fn word_like(w: &str) -> bool {
    let c: Vec<char> = w.chars().collect();
    // Aynı sözcükte iki yazı birden olmaz.
    if c.iter().any(|x| is_rtl(*x)) {
        return c.iter().all(|x| is_rtl(*x));
    }
    let has_case = |x: &char| x.is_lowercase() || x.is_uppercase();
    if !c.iter().any(has_case) {
        return true;
    }
    if c.iter().any(|x| x.is_numeric()) {
        return c.len() <= 5 && !c.iter().any(|x| x.is_lowercase()) || c.iter().skip_while(|x| x.is_numeric()).all(|x| x.is_lowercase());
    }
    if c.iter().all(|x| !x.is_lowercase()) || c[1..].iter().all(|x| !x.is_uppercase()) {
        return true; // TÜMÜ, küçük, Baş
    }
    // getUserName, NullPointerException: her büyük harfi en az iki küçük harf izler.
    c.iter().enumerate().all(|(i, x)| !x.is_uppercase() || c[i + 1..].iter().take_while(|y| y.is_lowercase()).count() >= 2)
}

/// Düz zeminde yazının çoğu sözcük kutularının içinde mi? Zemin düz değilse bilinemez, `true` döner.
fn covers_ink(img: &Image, boxes: &[Rect]) -> bool {
    let shade = |p: &[u8]| (p[0] >> 4, p[1] >> 4, p[2] >> 4);
    let mut seen = std::collections::HashMap::new();
    for p in img.bgra.chunks_exact(4) {
        *seen.entry(shade(p)).or_insert(0usize) += 1;
    }
    let Some((back, n)) = seen.into_iter().max_by_key(|(_, n)| *n) else { return true };
    if n * 10 < img.bgra.len() / 4 * 6 {
        return true;
    }
    let far = |a: u8, b: u8| a.abs_diff(b) >= 5;
    let (mut ink, mut inside) = (0usize, 0usize);
    for (i, p) in img.bgra.chunks_exact(4).enumerate() {
        let s = shade(p);
        if far(s.0, back.0) || far(s.1, back.1) || far(s.2, back.2) {
            let (x, y) = ((i % img.width as usize) as f32, (i / img.width as usize) as f32);
            ink += 1;
            inside += boxes.iter().any(|b| x >= b[0] - 3.0 && x <= b[2] + 3.0 && y >= b[1] - 4.0 && y <= b[3] + 4.0) as usize;
        }
    }
    inside * 10 >= ink * 7
}

fn upscale(img: &Image, k: u32) -> Image {
    if k == 1 {
        return img.clone();
    }
    let mut bgra = Vec::with_capacity(img.bgra.len() * (k * k) as usize);
    for row in img.bgra.chunks_exact(img.width as usize * 4) {
        let wide: Vec<u8> = row.chunks_exact(4).flat_map(|p| p.repeat(k as usize)).collect();
        (0..k).for_each(|_| bgra.extend_from_slice(&wide));
    }
    Image { width: img.width * k, height: img.height * k, bgra }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quality(text: &str) -> f32 {
        let (good, bad) = plausible(text);
        good as f32 / (good + bad).max(1) as f32
    }

    #[test]
    fn garbage_from_unknown_scripts_is_noticed() {
        // Türkçe ve Arapça motorların Kiril, Yunan, İbrani, Kore, Çin ve Japon yazılarına verdiği gerçek çıktılar.
        for bad in [
            "CoxpaHVITb V13Meı---ıeHVIR nepeA BblXOAOM?\nBapeqa 3aBTpa B Tpvı gaca.",
            "@ĞAETE va an09nKEÜOETE TO apxe[o;\nH ouvdvxnon E[vaı aÛpıo cmç TPEtç.",
            "nN nınuh DNı-l\nU15U ı-IXJUD nuJlA91-l",
            "x-12öFA17Alâl_177F?",
            "åÄE,äH-YBß-X-F5å",
            "un\"د\"\"n FIN OIDUJLJ DNI¯I\nحدا l¯lVU.n nnD I¯IUIÄE(I¯I",
            "@ĞRETE va C(TT09nKEÛOETE TO apxe[o;\nH ouvdvxnon E[vca cajpıo omç TPEIÇ.",
            "Eäf*F-b*Th\\?&\n9BDA*)iEd#h\\bCT0,a",
        ] {
            assert!(quality(bad) < 0.75, "{} {bad}", quality(bad));
        }
        for good in [
            "Değişiklikleri kaydetmek istiyor musunuz?\nToplantı yarın saat üçte başlıyor.",
            "NullPointerException: getUserName() returned null (line 42)",
            "Dosya > Kaydet (Ctrl+S), \"yeni\" klasör: C:\\Users\\ayse print(name)",
            "WINDOWS 11 Pro 26H2, MP3 ve 3D desteği • 50€",
            "مرحبا بكم في المتجر",
            "明日の会議は三時からです。",
            "Встреча завтра в три часа.",
        ] {
            assert!(quality(good) >= 0.75, "{} {good}", quality(good));
        }
    }

    #[test]
    fn words_are_joined_in_reading_order() {
        let line = |w: &[&str]| w.iter().enumerate().map(|(i, w)| (w.to_string(), [i as f32 * 10.0, 0.0, i as f32 * 10.0 + 8.0, 5.0])).collect::<Vec<_>>();
        assert_eq!(join_words(&line(&["المتجر", "في", "بكم", "مرحبا"])), "مرحبا بكم في المتجر");
        assert_eq!(join_words(&line(&["الآن", "Windows", "11", "افتح"])), "افتح Windows 11 الآن");
        assert_eq!(join_words(&line(&["Save", "it"])), "Save it");
        assert_eq!(join_words(&line(&["設", "定", "を", "Steam", "で"])), "設定を Steam で");
    }

    #[test]
    fn unread_ink_is_noticed() {
        let mut img = Image { width: 100, height: 20, bgra: vec![255; 100 * 20 * 4] };
        for y in 5..15 {
            for x in (10..40).chain(60..90) {
                img.bgra[(y * 100 + x) * 4..][..3].fill(0);
            }
        }
        assert!(covers_ink(&img, &[[10.0, 5.0, 40.0, 15.0], [60.0, 5.0, 90.0, 15.0]]));
        assert!(!covers_ink(&img, &[[10.0, 5.0, 40.0, 15.0]]));
    }
}
