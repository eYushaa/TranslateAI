//! Duraklamada bölünen cümleyi tanıma. Whisper kısa parçanın sonuna da nokta koyduğu için parçaya tek başına bakmak
//! yetmez: yeni söz bir öncekiyle birlikte dinlenir, aralarında cümle sonu yoksa devamı sayılır.

use super::commands::{self, Part};
use super::session::{is_hallucination, Backend, Heard};
use super::vad::{RATE, SHORT};

/// Whisper'ın 30 saniyelik penceresi; uzun önceki sözün yalnızca sonu dinlenir.
const WINDOW: usize = RATE * 28;
const LONG_TAIL: usize = RATE * 8;
/// Önceki sözden sonraki sessizliğin bırakılan kısmı; uzun boşluk cümle sonu gibi duyulur.
const GAP: usize = RATE / 10;

pub struct Job {
    pub id: u64,
    pub audio: Vec<f32>,
    /// Sesin sonundaki sessizlik (örnek sayısı).
    pub silence: usize,
    pub last: bool,
    pub prompt: String,
    /// Bir önceki sözün devamı olabilir.
    pub join: bool,
    /// Komutların aranacağı dil: `None` → algılanan dil, boş → komutlar kapalı.
    pub commands: Option<String>,
}

pub struct Earlier {
    audio: Vec<f32>,
    text: String,
    prompt: String,
}

fn ends_sentence(c: char) -> bool {
    matches!(c, '.' | '!' | '?' | '…' | '。' | '！' | '？' | '؟' | '।' | '۔')
}

/// Kelimelerini boşlukla ayırmayan yazılar.
fn unspaced(c: char) -> bool {
    matches!(c, '\u{0E00}'..='\u{0EFF}' | '\u{1000}'..='\u{109F}' | '\u{1780}'..='\u{17FF}' | '\u{2E80}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}')
}

/// Harf ve rakamlar: (bayt konumu, karşılaştırma için sadeleştirilmiş hâli).
fn letters(s: &str) -> Vec<(usize, char)> {
    let plain = |c: char| if matches!(c, 'İ' | 'I' | 'ı') { 'i' } else { c.to_lowercase().next().unwrap_or(c) };
    s.char_indices().filter(|(_, c)| c.is_alphanumeric()).map(|(i, c)| (i, plain(c))).collect()
}

/// Birlikte duyulan metinde önceki sözün bittiği yeri bulur; (araya giren işaret ve boşluk, yeni söz) döner.
/// İşaret `None` ise önceki cümle orada bitmiştir. İki çözümleme birkaç harf farklı olabilir.
fn seam(before: &str, both: &str) -> Option<(Option<String>, String)> {
    let (a, b) = (letters(before), letters(both));
    // Hizalama puanı: eşleşen harf +1, fark -1. `before` metninin başı duyulmamış olabilir, atlamak bedavadır.
    let mut row: Vec<i32> = (0..=b.len() as i32).map(|j| -j).collect();
    for (_, x) in &a {
        let mut diagonal = std::mem::replace(&mut row[0], 0);
        for (j, (_, y)) in b.iter().enumerate() {
            let best = (diagonal + if x == y { 1 } else { -1 }).max(row[j] - 1).max(row[j + 1] - 1);
            diagonal = std::mem::replace(&mut row[j + 1], best);
        }
    }
    let end_of = |k: usize| b[k].0 + both[b[k].0..].chars().next().map_or(0, char::len_utf8);
    // Metnin sonu da bir adaydır: en iyisi oysa yeni söz duyulmamıştır.
    let starts_word = |k: &usize| *k == b.len() || both[end_of(k - 1)..b[*k].0].contains(char::is_whitespace) || both[b[*k].0..].starts_with(unspaced);
    // `rev`: eşit puanda en öndeki sınır seçilir.
    let k = (1..=b.len()).filter(starts_word).rev().max_by_key(|k| row[*k])?;
    if k == b.len() || row[k] * 3 < a.len().min(40) as i32 {
        return None;
    }
    let (glue, rest) = (&both[end_of(k - 1)..b[k].0], &both[b[k].0..]);
    let trailing_off = glue.contains("..") || glue.contains('…');
    let ended = glue.contains(ends_sentence) && !(trailing_off && rest.starts_with(char::is_lowercase));
    Some(((!ended).then(|| glue.replace(ends_sentence, "")), rest.into()))
}

/// Cümlenin devamı ekleneceği için sonundaki noktalama atılır.
pub fn open_end(sentence: &str) -> &str {
    sentence.trim_end_matches(|c: char| ends_sentence(c) || c.is_whitespace() || matches!(c, ',' | '،' | '、' | '，' | ';' | ':' | '-' | '–' | '—'))
}

/// Birleştirilmeyen devam parçası kendi başına bir cümle olur.
pub fn capitalize(text: &str, lang: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some('i') if matches!(lang.split('-').next(), Some("tr" | "az")) => format!("İ{}", chars.as_str()),
        Some(c) => c.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// Sözü çözer; önceki sözün devamıysa `joins` doludur.
pub fn hear(b: &dyn Backend, j: &Job, earlier: &mut Option<Earlier>) -> Result<Option<Heard>, String> {
    let result = listen(b, j, earlier.as_ref().filter(|_| j.join));
    if let (true, Ok(Some(h))) = (j.last, &result) {
        if !is_hallucination(h) {
            let ends_with_text = !has_command(h, j) || matches!(commands::split(h.text.trim(), lang_of(h, j)).last(), Some(Part::Text(_))) && h.hint.is_none();
            let audio = &j.audio[..j.audio.len() - j.silence.saturating_sub(GAP).min(j.audio.len())];
            *earlier = ends_with_text.then(|| Earlier { audio: audio.into(), text: h.text.clone(), prompt: j.prompt.clone() });
        }
    }
    result
}

fn lang_of<'a>(h: &'a Heard, j: &'a Job) -> &'a str {
    j.commands.as_deref().unwrap_or(&h.lang)
}

fn has_command(h: &Heard, j: &Job) -> bool {
    let (text, lang) = (h.text.trim(), lang_of(h, j));
    commands::split(text, lang).iter().any(|p| matches!(p, Part::Command(_)))
        || h.hint.as_ref().is_some_and(|hint| commands::recognize_short(text, hint, lang).is_some())
}

fn listen(b: &dyn Backend, j: &Job, earlier: Option<&Earlier>) -> Result<Option<Heard>, String> {
    let Some(e) = earlier else { return b.transcribe(&j.audio, j.last, &j.prompt) };
    let mut alone = None;
    if j.last && j.audio.len() < SHORT {
        // Kısa söz komut olabilir ("bunu si" gibi yarım duyulmuş da); o zaman önceki cümleyle karıştırılmaz.
        match b.transcribe(&j.audio, true, &j.prompt)? {
            Some(h) if !is_hallucination(&h) && !has_command(&h, j) && !commands::may_become_command(h.text.trim(), lang_of(&h, j)) => alone = Some(h),
            other => return Ok(other),
        }
    }
    let room = WINDOW.saturating_sub(j.audio.len());
    let from = if e.audio.len() > room { e.audio.len() - room.min(LONG_TAIL) } else { 0 };
    if e.audio.len() - from >= RATE / 2 {
        let both = [&e.audio[from..], &j.audio].concat();
        let Some(h) = b.transcribe(&both, j.last, &e.prompt)? else { return Ok(None) };
        match seam(&e.text, &h.text) {
            Some((Some(glue), text)) => return Ok(Some(Heard { text, joins: Some(glue), hint: None, ..h })),
            Some((None, text)) if alone.is_none() => return Ok(Some(Heard { text, hint: None, ..h })),
            _ => {}
        }
    }
    if alone.is_some() { Ok(alone) } else { b.transcribe(&j.audio, j.last, &j.prompt) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn joins(a: &str, both: &str) -> Option<(Option<String>, String)> {
        seam(a, both)
    }

    fn some(glue: Option<&str>, rest: &str) -> Option<(Option<String>, String)> {
        Some((glue.map(Into::into), rest.into()))
    }

    /// İlki dışındaki metinler gerçek Whisper çıktılarıdır.
    #[test]
    fn finds_where_the_sentence_continues() {
        assert_eq!(joins("Haber vereyim ki Ankara'da.", "Haber vereyim ki Ankara'da fırtınadan dolayı uçuşlar gecikiyor."), some(Some(" "), "fırtınadan dolayı uçuşlar gecikiyor."));
        assert_eq!(joins("Bu projeyi bitirmek için.", "Bu projeyi bitirmek için, en az iki haftaya daha ihtiyacımız var."), some(Some(", "), "en az iki haftaya daha ihtiyacımız var."));
        assert_eq!(joins("Bana gönderdiğin dosyayı", "bana gönderdiğin dosyayı henüz açamadım."), some(Some(" "), "henüz açamadım."));
        assert_eq!(joins("Ben de", "Ben de... seninle geliyorum."), some(Some(" "), "seninle geliyorum."));
        assert_eq!(joins("昨日友達と", "昨日友達と映画を見ました。"), some(Some(""), "映画を見ました。"));
    }

    #[test]
    fn finished_sentences_stay_apart() {
        assert_eq!(joins("Toplantı ertelendi.", "Toplantı ertelendi. Yeni tarihi daha sonra bildireceğim."), some(None, "Yeni tarihi daha sonra bildireceğim."));
        assert_eq!(joins("Yarın saat beşte geliyorum.", "Yarın saat 5'te geliyorum. Beni istasyonda bekler misin?"), some(None, "Beni istasyonda bekler misin?"));
        assert_eq!(joins("Bilmiyorum...", "Bilmiyorum... Belki yarın."), some(None, "Belki yarın."));
        assert_eq!(joins("昨日は寒かった。", "昨日は寒かった。今日は暖かい。"), some(None, "今日は暖かい。"));
    }

    #[test]
    fn unrelated_or_missing_text_is_not_joined() {
        assert_eq!(joins("Haber vereyim ki Ankara'da", "Altyazı kanalına abone olun"), None);
        assert_eq!(joins("Haber vereyim ki Ankara'da", "Haber vereyim ki Ankara'da"), None);
        assert_eq!(joins("", "Merhaba dünya"), None);
        // Uzun sözün yalnızca sonu dinlendiğinde baştaki kelimeler eksiktir.
        let long = "Dün sabah erkenden kalkıp uzun uzun yürüdüm ve sonra eve dönerken yolda karşılaştığım eski arkadaşım";
        assert_eq!(joins(long, "dönerken yolda karşılaştığım eski arkadaşım beni tanımadı."), some(Some(" "), "beni tanımadı."));
    }

    #[test]
    fn sentence_edges() {
        assert_eq!(open_end("Ankara'da. "), "Ankara'da");
        assert_eq!(open_end("için,"), "için");
        assert_eq!(capitalize("iyi günler", "tr"), "İyi günler");
        assert_eq!(capitalize("it works", "en"), "It works");
    }
}
