//! Sesli komutlar: "sil", "gönder", "geri al" …
//!
//! Komut yalnızca cümlenin TAMAMI komut ifadesiyse tanınır; "bana mesaj gönder dedi" gibi bir cümle komut değildir.

use crate::languages::fold;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Command {
    DeleteSentence,
    DeleteWord,
    DeleteAll,
    Send,
    Undo,
    Redo,
    NewLine,
    NewParagraph,
    Copy,
    Stop,
}

use Command::*;

type Row = (Command, &'static [&'static str]);

/// Her satırdaki ilk ifade arayüzde örnek olarak gösterilir.
const TABLES: &[(&str, &[Row])] = &[
    ("tr", &[
        (DeleteSentence, &["sil", "son cümleyi sil", "cümleyi sil", "bunu sil", "onu sil", "siliver"]),
        (DeleteWord, &["kelimeyi sil", "son kelimeyi sil"]),
        (DeleteAll, &["hepsini sil", "tümünü sil", "her şeyi sil", "hepsini temizle", "temizle"]),
        (Send, &["gönder", "mesajı gönder", "yolla", "mesajı yolla"]),
        (Undo, &["geri al", "son işlemi geri al"]),
        (Redo, &["yinele", "ileri al"]),
        (NewLine, &["yeni satır", "alt satır", "alt satıra geç", "satır başı"]),
        (NewParagraph, &["yeni paragraf", "paragraf başı"]),
        (Copy, &["kopyala", "tümünü kopyala", "hepsini kopyala", "metni kopyala"]),
        (Stop, &["dikteyi bitir", "dikteyi durdur", "dikteyi kapat", "dinlemeyi durdur", "dinlemeyi bitir"]),
    ]),
    ("en", &[
        (DeleteSentence, &["delete that", "delete", "scratch that", "delete last sentence", "delete the last sentence"]),
        (DeleteWord, &["delete word", "delete last word", "delete the last word"]),
        (DeleteAll, &["delete all", "delete everything", "clear all"]),
        (Send, &["send", "send it", "send message", "send the message"]),
        (Undo, &["undo", "undo that"]),
        (Redo, &["redo", "redo that"]),
        (NewLine, &["new line", "newline", "next line"]),
        (NewParagraph, &["new paragraph"]),
        (Copy, &["copy", "copy all", "copy text"]),
        (Stop, &["stop dictation", "stop listening", "end dictation"]),
    ]),
    ("de", &[
        (DeleteSentence, &["löschen", "lösch das", "das löschen", "letzten satz löschen"]),
        (DeleteWord, &["wort löschen", "letztes wort löschen"]),
        (DeleteAll, &["alles löschen"]),
        (Send, &["senden", "abschicken", "nachricht senden", "absenden"]),
        (Undo, &["rückgängig", "rückgängig machen"]),
        (Redo, &["wiederholen", "wiederherstellen"]),
        (NewLine, &["neue zeile", "nächste zeile"]),
        (NewParagraph, &["neuer absatz"]),
        (Copy, &["kopieren", "alles kopieren"]),
        (Stop, &["diktat beenden", "diktat stoppen"]),
    ]),
    ("fr", &[
        (DeleteSentence, &["efface", "effacer", "supprime", "supprimer", "efface ça", "supprime la dernière phrase"]),
        (DeleteWord, &["efface le mot", "supprime le mot", "supprime le dernier mot"]),
        (DeleteAll, &["efface tout", "tout effacer", "supprime tout"]),
        (Send, &["envoyer", "envoie", "envoyez", "envoie le message"]),
        (Undo, &["annuler", "annule"]),
        (Redo, &["rétablir", "refaire"]),
        (NewLine, &["nouvelle ligne", "à la ligne"]),
        (NewParagraph, &["nouveau paragraphe"]),
        (Copy, &["copier", "tout copier", "copie"]),
        (Stop, &["arrêter la dictée", "arrête la dictée", "fin de la dictée"]),
    ]),
    ("es", &[
        (DeleteSentence, &["borrar", "borra", "borra eso", "elimina eso", "borra la última frase"]),
        (DeleteWord, &["borra la palabra", "borrar palabra", "borra la última palabra"]),
        (DeleteAll, &["borrar todo", "borra todo", "elimina todo"]),
        (Send, &["enviar", "envía", "envíalo", "enviar mensaje"]),
        (Undo, &["deshacer", "deshaz"]),
        (Redo, &["rehacer", "rehaz"]),
        (NewLine, &["nueva línea", "siguiente línea"]),
        (NewParagraph, &["nuevo párrafo"]),
        (Copy, &["copiar", "copiar todo", "copia todo"]),
        (Stop, &["detener dictado", "terminar dictado", "parar dictado"]),
    ]),
    ("ru", &[
        (DeleteSentence, &["удалить", "удали", "удали это", "удалить предложение", "удали последнее предложение"]),
        (DeleteWord, &["удалить слово", "удали слово", "удали последнее слово"]),
        (DeleteAll, &["удалить всё", "удали всё", "стереть всё"]),
        (Send, &["отправить", "отправь", "отправить сообщение"]),
        (Undo, &["отменить", "отмена", "отмени"]),
        (Redo, &["повторить", "вернуть"]),
        (NewLine, &["новая строка", "с новой строки"]),
        (NewParagraph, &["новый абзац"]),
        (Copy, &["копировать", "скопировать всё", "скопируй"]),
        (Stop, &["остановить диктовку", "закончить диктовку", "стоп диктовка"]),
    ]),
    ("ar", &[
        (DeleteSentence, &["احذف", "امسح", "احذف الجملة", "احذف هذا", "احذف الجملة الأخيرة"]),
        (DeleteWord, &["احذف الكلمة", "احذف الكلمة الأخيرة"]),
        (DeleteAll, &["احذف الكل", "امسح الكل", "احذف كل شيء"]),
        (Send, &["أرسل", "إرسال", "أرسل الرسالة"]),
        (Undo, &["تراجع", "تراجع عن ذلك"]),
        (Redo, &["إعادة", "أعد"]),
        (NewLine, &["سطر جديد"]),
        (NewParagraph, &["فقرة جديدة"]),
        (Copy, &["انسخ", "نسخ الكل", "انسخ الكل"]),
        (Stop, &["أوقف الإملاء", "إيقاف الإملاء", "إنهاء الإملاء"]),
    ]),
    ("zh", &[
        (DeleteSentence, &["删除", "删掉", "删除上一句", "刪除"]),
        (DeleteWord, &["删除上一个词", "删除一个词"]),
        (DeleteAll, &["全部删除", "删除全部", "清空"]),
        (Send, &["发送", "发出去", "发送消息", "發送"]),
        (Undo, &["撤销", "撤回", "撤銷"]),
        (Redo, &["重做", "恢复"]),
        (NewLine, &["换行", "新的一行", "換行"]),
        (NewParagraph, &["新段落", "另起一段"]),
        (Copy, &["复制", "全部复制", "複製"]),
        (Stop, &["停止听写", "结束听写"]),
    ]),
    ("ja", &[
        (DeleteSentence, &["削除", "消して", "それを消して", "最後の文を削除"]),
        (DeleteWord, &["単語を削除", "最後の単語を削除"]),
        (DeleteAll, &["全部削除", "全部消して", "すべて削除"]),
        (Send, &["送信", "送って", "メッセージを送信"]),
        (Undo, &["元に戻す", "元に戻して", "取り消し"]),
        (Redo, &["やり直し", "やり直す"]),
        (NewLine, &["改行", "新しい行"]),
        (NewParagraph, &["新しい段落"]),
        (Copy, &["コピー", "全部コピー", "コピーして"]),
        (Stop, &["音声入力を停止", "音声入力を終了"]),
    ]),
    ("ko", &[
        (DeleteSentence, &["삭제", "지워", "지워줘", "마지막 문장 삭제"]),
        (DeleteWord, &["단어 삭제", "마지막 단어 삭제"]),
        (DeleteAll, &["모두 삭제", "전부 삭제", "다 지워"]),
        (Send, &["전송", "보내기", "보내", "메시지 보내기"]),
        (Undo, &["실행 취소", "되돌리기", "되돌려"]),
        (Redo, &["다시 실행"]),
        (NewLine, &["줄 바꿈", "새 줄", "다음 줄"]),
        (NewParagraph, &["새 문단", "새 단락"]),
        (Copy, &["복사", "모두 복사", "전체 복사"]),
        (Stop, &["받아쓰기 중지", "받아쓰기 종료"]),
    ]),
    ("he", &[
        (DeleteSentence, &["מחק", "תמחק", "מחק את זה", "מחק משפט", "מחק את המשפט האחרון"]),
        (DeleteWord, &["מחק מילה", "מחק את המילה האחרונה"]),
        (DeleteAll, &["מחק הכל", "תמחק הכל"]),
        (Send, &["שלח", "תשלח", "שלח הודעה"]),
        (Undo, &["בטל", "בטל פעולה"]),
        (Redo, &["בצע שוב", "החזר"]),
        (NewLine, &["שורה חדשה"]),
        (NewParagraph, &["פסקה חדשה"]),
        (Copy, &["העתק", "העתק הכל"]),
        (Stop, &["עצור הכתבה", "סיים הכתבה"]),
    ]),
];

fn table(lang: &str) -> Option<&'static [Row]> {
    let base = lang.split('-').next().unwrap_or(lang);
    TABLES.iter().find(|(l, _)| *l == base).map(|(_, rows)| *rows)
}

fn canonical(text: &str) -> String {
    let clean: String = fold(text).chars().map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect();
    clean.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn phrases(lang: &str) -> impl Iterator<Item = (Command, String)> {
    table(lang).into_iter().flatten().flat_map(|(c, list)| list.iter().map(|p| (*c, canonical(p))))
}

pub fn recognize(text: &str, lang: &str) -> Option<Command> {
    let said = canonical(text);
    phrases(lang).find(|(_, p)| *p == said).map(|(c, _)| c)
}

/// Kısa sözde ikinci bir kanıtla tanıma. Whisper tek kelimelik komutlarda son harfi yutabilir ya da sesi benzer bir
/// söze çevirebilir. `hint`: aynı sesin komut listesi hatırlatılarak yapılan ikinci çözümlemesi.
pub fn recognize_short(text: &str, hint: &str, lang: &str) -> Option<Command> {
    let solid = |s: &str| s.replace(' ', "");
    let said = canonical(text);
    let hinted = canonical(hint);
    if said.is_empty() {
        return None;
    }
    if let Some(c) = recognize(hint, lang) {
        // Gönderme geri alınamaz: ilk çözümleme de aynı sözü andırmalı.
        let (a, b) = (solid(&said), solid(&hinted));
        if c != Send || distance(&a, &b) * 5 <= a.chars().count().max(b.chars().count()) * 2 {
            return Some(c);
        }
    }
    // Sözcük sonundaki zayıf harf duyulmamış olabilir: "si." → "sil", "bunusi" → "bunu sil".
    let clipped = |heard: &str, p: &str| {
        let (heard, p) = (solid(heard), solid(p));
        heard.chars().count() >= 2 && p.strip_prefix(&heard).is_some_and(|rest| rest.chars().count() == 1)
    };
    phrases(lang).find(|(c, p)| *c != Send && (clipped(&said, p) || clipped(&hinted, p))).map(|(c, _)| c)
}

fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut diagonal = std::mem::replace(&mut row[0], i + 1);
        for (j, y) in b.iter().enumerate() {
            let next = (row[j] + 1).min(row[j + 1] + 1).min(diagonal + (x != *y) as usize);
            diagonal = std::mem::replace(&mut row[j + 1], next);
        }
    }
    row[b.len()]
}

/// Kısa sözlerin ikinci çözümlemesinde kullanılacak hatırlatma.
pub fn hint_prompt(lang: &str) -> String {
    let first = table(lang).into_iter().flatten().filter_map(|(_, p)| p.first());
    first.map(|p| format!("{p}. ")).collect::<String>().trim().to_string()
}

/// Henüz bitmemiş söz bir komutun başlangıcı olabilir mi? Olabiliyorsa taslak alana yazılmaz.
pub fn may_become_command(text: &str, lang: &str) -> bool {
    let said = canonical(text);
    !said.is_empty() && phrases(lang).any(|(_, p)| p.starts_with(&said))
}

/// Arayüzdeki komut listesi: (komut anahtarı, örnek ifadeler).
pub fn examples(lang: &str) -> Vec<(&'static str, Vec<&'static str>)> {
    let key = |c| match c {
        DeleteSentence => "delete_sentence",
        DeleteWord => "delete_word",
        DeleteAll => "delete_all",
        Send => "send",
        Undo => "undo",
        Redo => "redo",
        NewLine => "new_line",
        NewParagraph => "new_paragraph",
        Copy => "copy",
        Stop => "stop",
    };
    table(lang).or_else(|| table("en")).into_iter().flatten().map(|(c, p)| (key(*c), p.iter().take(3).copied().collect())).collect()
}

#[derive(Debug, PartialEq)]
pub enum Part {
    Text(String),
    Command(Command),
}

/// Metni cümlelere böler (noktalama cümlede kalır).
pub fn sentences(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        let wide = matches!(c, '。' | '！' | '？');
        if wide || matches!(c, '.' | '!' | '?' | '…' | '؟') {
            // "3.5" ve "vb.de" bölünmez: ardından boşluk ya da metin sonu gelmeli.
            let next = chars.peek().map(|(_, n)| *n);
            if wide && !next.is_some_and(|n| matches!(n, '。' | '！' | '？' | '」')) || next.is_none_or(char::is_whitespace) {
                let end = i + c.len_utf8();
                out.push(text[start..end].trim());
                start = end;
            }
        }
    }
    out.push(text[start..].trim());
    out.retain(|s| !s.is_empty());
    out
}

/// Tamamlanan sözü metin ve komut parçalarına ayırır: "Yarın görüşürüz. Gönder." → [metin, Gönder]
pub fn split(text: &str, lang: &str) -> Vec<Part> {
    if let Some(c) = recognize(text, lang) {
        return vec![Part::Command(c)];
    }
    let mut out: Vec<Part> = Vec::new();
    for s in sentences(text) {
        match (recognize(s, lang), out.last_mut()) {
            (Some(c), _) => out.push(Part::Command(c)),
            (None, Some(Part::Text(t))) => {
                t.push(' ');
                t.push_str(s);
            }
            (None, _) => out.push(Part::Text(s.into())),
        }
    }
    out
}

/// Canlı taslakta gösterilecek kısım: sondaki (olası) komut cümlesi çıkarılır.
pub fn live_text(text: &str, lang: &str) -> String {
    let mut parts = sentences(text);
    while parts.last().is_some_and(|s| may_become_command(s, lang)) {
        parts.pop();
    }
    parts.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_requested_turkish_commands() {
        for (said, cmd) in [
            ("Sil.", DeleteSentence), ("SİL", DeleteSentence), ("Gönder!", Send), ("gönder", Send), ("Geri al.", Undo),
            ("Son cümleyi sil.", DeleteSentence), ("Hepsini sil", DeleteAll), ("Her şeyi sil.", DeleteAll), ("Yeni satır.", NewLine),
            ("Dikteyi bitir.", Stop), ("Kelimeyi sil", DeleteWord),
        ] {
            assert_eq!(recognize(said, "tr"), Some(cmd), "{said}");
        }
    }

    #[test]
    fn ordinary_sentences_are_not_commands() {
        for s in ["Bana dosyayı gönder dedi.", "Sil baştan başladık.", "Geri aldım.", "Yeni satır eklemen lazım.", ""] {
            assert_eq!(recognize(s, "tr"), None, "{s}");
        }
        assert_eq!(recognize("Gönder", "en"), None);
    }

    #[test]
    fn short_misheard_commands() {
        assert_eq!(recognize_short("Si.", "Si.", "tr"), Some(DeleteSentence));
        assert_eq!(recognize_short("Geri ağı.", "Geri al.", "tr"), Some(Undo));
        assert_eq!(recognize_short("Gir al.", "Geri al.", "tr"), Some(Undo));
        assert_eq!(recognize_short("Son cümleyisi", "son cümleyisi", "tr"), Some(DeleteSentence));
        assert_eq!(recognize_short("Gönde.", "Gönde.", "tr"), None);
        assert_eq!(recognize_short("Gönder.", "Gönder.", "tr"), Some(Send));
        assert_eq!(recognize_short("Bunusi.", "bunu si.", "tr"), Some(DeleteSentence));
        assert_eq!(recognize_short("Hepsi neyse.", "hepsini sil.", "tr"), Some(DeleteAll));
        assert_eq!(recognize_short("Evet.", "si.", "tr"), Some(DeleteSentence));
        assert_eq!(recognize_short("Sildim.", "sildim.", "tr"), None);
        // Hatırlatma tek başına gönderme komutu üretemez.
        assert_eq!(recognize_short("Tamam.", "Gönder.", "tr"), None);
        assert_eq!(recognize_short("Evet.", "Evet.", "tr"), None);
        assert!(hint_prompt("tr").starts_with("sil. kelimeyi sil."));
    }

    #[test]
    fn splits_trailing_commands() {
        assert_eq!(
            split("Yarın görüşürüz. İyi akşamlar! Gönder.", "tr"),
            [Part::Text("Yarın görüşürüz. İyi akşamlar!".into()), Part::Command(Send)]
        );
        assert_eq!(split("Sil. Merhaba.", "tr"), [Part::Command(DeleteSentence), Part::Text("Merhaba.".into())]);
        assert_eq!(split("Fiyatı 3.5 lira.", "tr"), [Part::Text("Fiyatı 3.5 lira.".into())]);
        assert_eq!(split("你好。发送。", "zh"), [Part::Text("你好。".into()), Part::Command(Send)]);
    }

    #[test]
    fn live_text_holds_back_possible_commands() {
        assert_eq!(live_text("Gön", "tr"), "");
        assert_eq!(live_text("Yarın görüşürüz. Gönd", "tr"), "Yarın görüşürüz.");
        assert_eq!(live_text("Gönderdiğin dosyayı aldım", "tr"), "Gönderdiğin dosyayı aldım");
    }

    #[test]
    fn every_language_has_every_command_and_no_clash() {
        for (lang, rows) in TABLES {
            assert_eq!(rows.len(), 10, "{lang}");
            let mut seen = std::collections::HashMap::new();
            for (c, p) in phrases(lang) {
                assert!(!p.is_empty());
                if let Some(old) = seen.insert(p.clone(), c) {
                    assert_eq!(old, c, "{lang}: '{p}' iki komutta");
                }
            }
        }
    }
}
