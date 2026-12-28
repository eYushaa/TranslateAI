//! Dikte belgesi: söylenen cümleler, sesli düzenlemeler ve alana yazılanın defteri.
//!
//! `typed`, alana bizim yazdığımız metnin birebir kopyasıdır. Bir düzeltme gerektiğinde yalnızca ilk farklı harften
//! sonrası silinip yeniden yazılır; alandaki diğer metne dokunulmaz.

use unicode_normalization::UnicodeNormalization;

use super::commands::sentences;

/// Alana yazma işlemleri (testlerde sahte alan kullanılır).
pub trait Typist {
    /// `\n` içerebilir; göndermeyen satır sonu olarak yazılır.
    fn insert(&mut self, text: &str) -> Result<(), String>;
    /// İmleçten hemen önceki, bizim yazdığımız metni siler.
    fn erase(&mut self, text: &str) -> Result<(), String>;
    fn send(&mut self) -> Result<(), String>;
}

/// Parça, bir önceki parçanın yarım kalan cümlesini de içerir; önceki parçanın o kısmı artık yazılmaz.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cover {
    pub prev: u64,
    /// Önceki parçanın yalnızca son cümlesi devam ediyor; ondan öncekiler yerinde kalır.
    pub head: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Segment {
    pub id: u64,
    pub source: String,
    pub text: String,
    pub cover: Option<Cover>,
}

#[derive(Default)]
pub struct Editor {
    segments: Vec<Segment>,
    typed: String,
    undo: Vec<Vec<Segment>>,
    redo: Vec<Vec<Segment>>,
    /// Alanda bizden önce metin varsa ilk cümleden önce konacak ayırıcı.
    lead: &'static str,
    /// Hedef dil kelimeleri boşlukla ayırmıyor (Çince, Japonca).
    pub no_spaces: bool,
    /// "Gönder" beklerken yalnızca ilk n parça yazılır; sonrası gönderimden sonra gelir.
    barrier: Option<usize>,
}

fn is_break(text: &str) -> bool {
    text.starts_with('\n')
}

/// Son cümlesi çıkarılmış metin.
fn without_last(text: &str) -> String {
    let all = sentences(text);
    text[..text.len() - all.last().map_or(text.len(), |s| s.len())].trim_end().to_string()
}

/// Parçaların gerçekten yazılacak hâli: devamı gelen cümle yalnızca birleştirildiği parçada durur.
fn resolved(list: &[Segment]) -> Vec<Segment> {
    let covered = |i: usize| list.get(i + 1).and_then(|next| next.cover).filter(|c| c.prev == list[i].id);
    let mut out = Vec::new();
    for (i, s) in list.iter().enumerate() {
        match covered(i) {
            None => out.push(s.clone()),
            Some(c) => out.extend(Some(without_last(&s.text)).filter(|t| c.head && !t.is_empty()).map(|text| Segment { text, ..s.clone() })),
        }
    }
    out
}

impl Editor {
    pub fn segments(&self) -> &[Segment] {
        &self.segments
    }

    pub fn is_empty(&self) -> bool {
        self.segments.is_empty()
    }

    fn render(&self, segments: &[Segment]) -> String {
        let mut out = String::new();
        for s in resolved(segments).iter().filter(|s| !s.text.is_empty()) {
            if out.is_empty() {
                out.push_str(if is_break(&s.text) { "" } else { self.lead });
            } else if !self.no_spaces && !is_break(&s.text) && !out.ends_with('\n') {
                out.push(' ');
            }
            out.push_str(&s.text);
        }
        out.nfc().collect()
    }

    pub fn text(&self) -> String {
        self.render(&self.segments).trim_start().to_string()
    }

    /// Düzenlemeden önceki durumu "geri al" için saklar.
    pub fn checkpoint(&mut self) {
        self.undo.push(self.segments.clone());
        self.redo.clear();
        if self.undo.len() > 100 {
            self.undo.remove(0);
        }
    }

    /// Geri alma geçmişindeki kopyaları günceller: silinmiş bir cümle geri alınınca düzeltilmiş hâliyle gelir.
    pub fn set_history_only(&mut self, id: u64, text: &str, cover: Option<Cover>) {
        for list in self.undo.iter_mut().chain(&mut self.redo) {
            if let Some(s) = list.iter_mut().find(|s| s.id == id) {
                s.text = text.into();
                s.cover = cover;
            }
        }
    }

    /// Parçayı ekler ya da günceller.
    pub fn set(&mut self, id: u64, source: &str, text: &str, cover: Option<Cover>) {
        let clean = text.split_whitespace().collect::<Vec<_>>().join(" ");
        self.set_history_only(id, &clean, cover);
        if let Some(s) = self.segments.iter_mut().find(|s| s.id == id) {
            s.source = source.into();
            s.text = clean.clone();
            s.cover = cover;
        }
        if !self.segments.iter().any(|s| s.id == id) {
            // Parçalar söylenme sırasıyla durur; sonuçlar farklı sırada gelebilir.
            let at = self.segments.iter().rposition(|s| s.id < id).map_or(0, |i| i + 1);
            self.segments.insert(at, Segment { id, source: source.into(), text: clean, cover });
        }
    }

    /// Geri alma adımı oluşturmadan çıkarır (komut olduğu anlaşılan taslak).
    pub fn discard(&mut self, id: u64) {
        self.segments.retain(|s| s.id != id);
    }

    pub fn add_break(&mut self, id: u64, paragraph: bool) {
        self.checkpoint();
        self.segments.push(Segment { id, source: String::new(), text: if paragraph { "\n\n" } else { "\n" }.into(), cover: None });
    }

    /// Son cümleyi siler. Silinecek bir şey yoksa `false`.
    pub fn delete_sentence(&mut self) -> bool {
        self.edit_last(without_last)
    }

    pub fn delete_word(&mut self) -> bool {
        self.edit_last(|text| text.rsplit_once(' ').map_or(String::new(), |(head, _)| head.trim_end().to_string()))
    }

    fn edit_last(&mut self, cut: impl Fn(&str) -> String) -> bool {
        if self.segments.is_empty() {
            return false;
        }
        self.checkpoint();
        let last = self.segments.last_mut().expect("boş değil");
        let rest = if is_break(&last.text) { String::new() } else { cut(&last.text) };
        if !rest.is_empty() {
            last.text = rest;
            return true;
        }
        // Birleştirilmiş cümle silinince ilk yarısı da gider.
        let mut cover = self.segments.pop().and_then(|s| s.cover);
        while let (Some(c), Some(prev)) = (cover, self.segments.last_mut()) {
            if prev.id != c.prev {
                break;
            }
            let head = if c.head { without_last(&prev.text) } else { String::new() };
            if !head.is_empty() {
                prev.text = head;
                break;
            }
            cover = self.segments.pop().and_then(|s| s.cover);
        }
        true
    }

    pub fn delete_all(&mut self) -> bool {
        if self.segments.is_empty() {
            return false;
        }
        self.checkpoint();
        self.segments.clear();
        true
    }

    pub fn undo(&mut self) -> bool {
        let Some(prev) = self.undo.pop() else { return false };
        self.redo.push(std::mem::replace(&mut self.segments, prev));
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo.pop() else { return false };
        self.undo.push(std::mem::replace(&mut self.segments, next));
        true
    }

    /// Alanı belgeyle eşitler; yalnızca ilk farklı harften sonrası değişir.
    pub fn sync(&mut self, t: &mut dyn Typist) -> Result<(), String> {
        let visible = &self.segments[..self.barrier.unwrap_or(self.segments.len()).min(self.segments.len())];
        let want = self.render(visible);
        let same: usize = self.typed.chars().zip(want.chars()).take_while(|(a, b)| a == b).map(|(a, _)| a.len_utf8()).sum();
        if self.typed.len() > same {
            t.erase(&self.typed[same..])?;
            self.typed.truncate(same);
        }
        if want.len() > same {
            t.insert(&want[same..])?;
        }
        self.typed = want;
        Ok(())
    }

    /// Şu ana kadarki metin gönderilecek; bundan sonra söylenenler bekletilir.
    pub fn hold_for_send(&mut self) {
        self.barrier.get_or_insert(self.segments.len());
    }

    pub fn sending(&self) -> bool {
        self.barrier.is_some()
    }

    /// Gönderilecek kısımda bu kimliklerden biri var mı?
    pub fn send_waits_for(&self, pending: impl Fn(u64) -> bool) -> bool {
        self.barrier.is_some_and(|n| self.segments.iter().take(n).any(|s| pending(s.id)))
    }

    /// Metni eşitler, gönderir ve gönderilen parçaları döner.
    pub fn send(&mut self, t: &mut dyn Typist) -> Result<Vec<Segment>, String> {
        let result = self.sync(t).and_then(|_| t.send());
        let n = self.barrier.take().unwrap_or(self.segments.len()).min(self.segments.len());
        result?;
        self.reset_ledger("");
        Ok(resolved(&self.segments.drain(..n).collect::<Vec<_>>()))
    }

    /// Defteri sıfırlar: alandaki mevcut metin artık bizim değildir, bir daha değiştirilmez.
    fn reset_ledger(&mut self, lead: &'static str) {
        self.typed.clear();
        self.undo.clear();
        self.redo.clear();
        self.lead = lead;
    }

    /// Kullanıcı aynı alanda elle bir şey yaptı: yazılmış parçalar bırakılır ve döner.
    pub fn release_typed(&mut self) -> Vec<Segment> {
        let had_text = !self.typed.is_empty() && !self.typed.ends_with('\n');
        self.barrier = None;
        self.reset_ledger(if had_text && !self.no_spaces { " " } else { "" });
        resolved(&std::mem::take(&mut self.segments))
    }

    /// Kullanıcı başka bir alana geçti: tamamlanan parçalar eski alanda kalır, süren cümle yeni alana yazılır.
    pub fn move_to_new_field(&mut self, in_progress: impl Fn(u64) -> bool) -> Vec<Segment> {
        self.barrier = None;
        self.reset_ledger("");
        let done = resolved(&self.segments).into_iter().filter(|s| !in_progress(s.id)).collect();
        self.segments.retain(|s| in_progress(s.id));
        done
    }

    /// Hiç yazılmamış belge (panel modu) yeni bulunan alana baştan yazılır.
    pub fn has_typed(&self) -> bool {
        !self.typed.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct FakeField {
        text: String,
        sent: Vec<String>,
        erased: usize,
    }

    impl Typist for FakeField {
        fn insert(&mut self, text: &str) -> Result<(), String> {
            self.text.push_str(text);
            Ok(())
        }
        fn erase(&mut self, text: &str) -> Result<(), String> {
            self.erased += text.chars().count();
            self.text = self.text.strip_suffix(text).expect("bize ait olmayan metin silinemez").into();
            Ok(())
        }
        fn send(&mut self) -> Result<(), String> {
            self.sent.push(std::mem::take(&mut self.text));
            Ok(())
        }
    }

    fn say(e: &mut Editor, f: &mut FakeField, id: u64, text: &str) {
        e.checkpoint();
        e.set(id, "", text, None);
        e.sync(f).unwrap();
    }

    #[test]
    fn drafts_grow_and_only_wrong_tail_is_rewritten() {
        let (mut e, mut f) = (Editor::default(), FakeField { text: "önceki ".into(), ..Default::default() });
        e.set(1, "", "I am going", None);
        e.sync(&mut f).unwrap();
        e.set(1, "", "I am going to the school", None);
        e.sync(&mut f).unwrap();
        assert_eq!(f.erased, 0);
        e.set(1, "", "I am going to school tomorrow.", None);
        e.sync(&mut f).unwrap();
        assert_eq!(f.text, "önceki I am going to school tomorrow.");
        assert_eq!(f.erased, "the school".len());
    }

    #[test]
    fn delete_undo_redo() {
        let (mut e, mut f) = (Editor::default(), FakeField::default());
        say(&mut e, &mut f, 1, "Hello there.");
        say(&mut e, &mut f, 2, "How are you? I am fine.");
        assert!(e.delete_sentence());
        e.sync(&mut f).unwrap();
        assert_eq!(f.text, "Hello there. How are you?");
        assert!(e.delete_sentence());
        e.sync(&mut f).unwrap();
        assert_eq!(f.text, "Hello there.");
        assert!(e.undo() && e.undo());
        e.sync(&mut f).unwrap();
        assert_eq!(f.text, "Hello there. How are you? I am fine.");
        assert!(e.undo());
        e.sync(&mut f).unwrap();
        assert_eq!(f.text, "Hello there.");
        assert!(e.redo());
        assert!(e.delete_word());
        e.sync(&mut f).unwrap();
        assert_eq!(f.text, "Hello there. How are you? I am");
        assert!(e.delete_all());
        e.sync(&mut f).unwrap();
        assert_eq!(f.text, "");
        assert!(!e.delete_all() && !e.delete_sentence());
    }

    #[test]
    fn late_correction_reaches_undone_text() {
        let (mut e, mut f) = (Editor::default(), FakeField::default());
        say(&mut e, &mut f, 1, "Helo.");
        e.delete_sentence();
        e.set_history_only(1, "Hello.", None);
        e.sync(&mut f).unwrap();
        assert_eq!(f.text, "");
        e.undo();
        e.sync(&mut f).unwrap();
        assert_eq!(f.text, "Hello.");
    }

    #[test]
    fn send_waits_and_keeps_following_speech() {
        let (mut e, mut f) = (Editor::default(), FakeField::default());
        say(&mut e, &mut f, 1, "Draft");
        e.hold_for_send();
        say(&mut e, &mut f, 2, "Next");
        assert_eq!(f.text, "Draft");
        assert!(e.send_waits_for(|id| id == 1) && !e.send_waits_for(|id| id == 2));
        e.set(1, "", "Final.", None);
        assert_eq!(e.send(&mut f).unwrap().len(), 1);
        assert_eq!(f.sent, ["Final."]);
        e.sync(&mut f).unwrap();
        assert_eq!(f.text, "Next");
        assert!(!e.undo());
    }

    #[test]
    fn user_edits_are_never_touched() {
        let (mut e, mut f) = (Editor::default(), FakeField::default());
        say(&mut e, &mut f, 1, "One.");
        f.text.push_str(" elle yazıldı");
        assert_eq!(e.release_typed().len(), 1);
        say(&mut e, &mut f, 2, "Two.");
        assert!(e.delete_all());
        e.sync(&mut f).unwrap();
        assert_eq!(f.text, "One. elle yazıldı");
    }

    #[test]
    fn moving_to_another_field_carries_current_sentence() {
        let (mut e, mut old) = (Editor::default(), FakeField::default());
        say(&mut e, &mut old, 1, "Done.");
        say(&mut e, &mut old, 2, "In prog");
        assert_eq!(e.move_to_new_field(|id| id == 2).len(), 1);
        let mut new = FakeField::default();
        e.set(2, "", "In progress.", None);
        e.sync(&mut new).unwrap();
        assert_eq!(new.text, "In progress.");
    }

    #[test]
    fn breaks_and_scripts() {
        let (mut e, mut f) = (Editor::default(), FakeField::default());
        say(&mut e, &mut f, 1, "One.");
        e.add_break(2, false);
        say(&mut e, &mut f, 3, "Two.");
        assert_eq!(f.text, "One.\nTwo.");
        let mut e = Editor { no_spaces: true, ..Default::default() };
        let mut f = FakeField::default();
        say(&mut e, &mut f, 1, "你好。");
        say(&mut e, &mut f, 2, "再见。");
        assert_eq!(f.text, "你好。再见。");
        // Sağdan sola metin de mantıksal sırayla düzeltilir.
        let (mut e, mut f) = (Editor::default(), FakeField::default());
        say(&mut e, &mut f, 1, "مرحبا يا صديق");
        e.set(1, "", "مرحبا يا صديقي العزيز.", None);
        e.sync(&mut f).unwrap();
        assert_eq!(f.text, "مرحبا يا صديقي العزيز.");
        assert_eq!(f.erased, 0);
    }

    #[test]
    fn continued_sentence_replaces_its_first_half() {
        let (mut e, mut f) = (Editor::default(), FakeField::default());
        say(&mut e, &mut f, 1, "I am testing. I must say that in Turkey.");
        let cover = Some(Cover { prev: 1, head: true });
        e.checkpoint();
        e.set(2, "", "I must say that prices", cover);
        e.sync(&mut f).unwrap();
        assert_eq!(f.text, "I am testing. I must say that prices");
        e.set(2, "", "I must say that prices are rising in Turkey.", cover);
        e.sync(&mut f).unwrap();
        // Üçüncü parça da aynı cümleyi sürdürebilir.
        e.checkpoint();
        e.set(3, "", "I must say that prices are rising in Turkey every day.", Some(Cover { prev: 2, head: false }));
        e.sync(&mut f).unwrap();
        assert_eq!(f.text, "I am testing. I must say that prices are rising in Turkey every day.");
        assert!(e.undo());
        assert_eq!(e.text(), "I am testing. I must say that prices are rising in Turkey.");
        assert!(e.undo());
        assert_eq!(e.text(), "I am testing. I must say that in Turkey.");
        assert!(e.redo() && e.redo());
        assert!(e.delete_sentence());
        assert_eq!(e.text(), "I am testing.");
        assert!(e.undo());
        e.sync(&mut f).unwrap();
        let sent: Vec<String> = e.send(&mut f).unwrap().into_iter().map(|s| s.text).collect();
        assert_eq!(sent, ["I am testing.", "I must say that prices are rising in Turkey every day."]);
        assert_eq!(f.sent, ["I am testing. I must say that prices are rising in Turkey every day."]);
    }
}
