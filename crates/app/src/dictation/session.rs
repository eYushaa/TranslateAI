//! Dikte oturumu: ses → canlı taslak → tam cümle → karşılaştırıp düzeltme → alana yazma.
//!
//! Tüm durum tek iş parçacığındadır; konuşma tanıma ve çeviri kendi işçilerinde çalışıp olay gönderir.

use std::collections::HashMap;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde::Serialize;

use super::commands::{self, Command, Part};
use super::diff::{mark_changes, Piece};
use super::editor::{Cover, Editor, Segment, Typist};
use super::joint::{self, Job as AsrJob};
use super::queue::Queue;
use super::vad::{self, Vad, RATE};
use crate::i18n::t;

const PARTIAL_EVERY: Duration = Duration::from_millis(550);
/// Bu süreden uzun duraklamadan sonra söylenen, yeni bir cümle sayılır.
const JOIN_WITHIN: Duration = Duration::from_secs(20);
/// Hiç bitmeyen bir cümle her duraklamada baştan çevrilmesin.
const JOIN_MAX_WORDS: usize = 80;

pub struct Heard {
    pub text: String,
    pub lang: String,
    pub confidence: f32,
    /// Kısa sözlerde komut listesi hatırlatılarak yapılan ikinci çözümleme.
    pub hint: Option<String>,
    /// Önceki sözün devamıysa araya girecek boşluk ve virgül.
    pub joins: Option<String>,
}

/// Konuşma tanıma ve çeviri (testlerde sahtesi kullanılır).
pub trait Backend: Send + Sync {
    /// `None`: iş kesildi.
    fn transcribe(&self, audio: &[f32], last: bool, prompt: &str) -> Result<Option<Heard>, String>;
    fn abort_transcribe(&self) {}
    /// `Ok(None)`: iş kesildi.
    fn translate(&self, text: &str, lang: &str) -> Result<Option<String>, String>;
    fn abort_translate(&self) {}
    /// Çeviriyi kaynak cümleyle karşılaştırıp düzeltilmiş hâlini döner; yapılamıyorsa `None`.
    fn verify(&self, source: &str, draft: &str, lang: &str) -> Option<String>;
    /// Ardışık canlı çeviriler arasında en az bu kadar beklenir (bulut servislerini yormamak için).
    fn live_gap(&self) -> Duration;
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FieldState {
    /// Bağlı alan aynen duruyor.
    Same,
    /// Kullanıcı aynı alanda elle bir şey yaptı.
    Touched,
    /// Yazılabilir başka bir alana geçildi.
    Moved,
    /// Yazılabilir alan yok.
    Detached,
    /// Değiştirici tuş basılı ya da pencere geçişi sürüyor; birazdan yeniden denenir.
    Busy,
}

pub trait Field: Typist {
    fn poll(&mut self) -> FieldState;
    fn attached(&self) -> bool;
    fn app(&self) -> String;
}

#[derive(Clone)]
pub struct Config {
    pub translate: bool,
    /// `None` → otomatik algıla.
    pub source: Option<String>,
    pub target: String,
    pub type_live: bool,
    pub verify: bool,
    pub voice_commands: bool,
    pub pause_ms: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Loading,
    Listening,
    Hearing,
    Translating,
    Checking,
    Finishing,
}

/// Dikte panelinin gösterdiği her şey.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct View {
    pub phase: Phase,
    pub attached: bool,
    pub app: String,
    pub heard: String,
    pub pieces: Vec<Piece>,
    pub corrected: bool,
    /// Son uygulanan sesli komut.
    pub command: Option<&'static str>,
    pub message: Option<String>,
    pub has_text: bool,
}

pub trait Output: Send {
    fn view(&self, view: &View);
    fn level(&self, level: f32);
    fn sentence(&self, source: &str, text: &str, target: &str);
    fn copy(&self, text: &str);
}

pub enum Event {
    Audio(Vec<f32>),
    MicLost,
    Heard { id: u64, last: bool, result: Result<Option<Heard>, String> },
    Draft { id: u64, draft: Draft, result: Result<Option<String>, String> },
    Checking { id: u64, text: String },
    Final { id: u64, source: String, result: Result<String, String> },
    /// İlk istek düzgünce bitirir, ikincisi hemen kapatır.
    Stop,
    Command(Command),
}

/// Canlı çeviri: hangi kaynağın çevirisi olduğu ve önceki parçanın cümlesini içerip içermediği.
#[derive(Clone)]
pub struct Draft {
    source: String,
    text: String,
    cover: Option<Cover>,
}

enum TrJob {
    Draft { id: u64, draft: Draft, lang: String },
    Final { id: u64, text: String, lang: String, draft: Option<Draft> },
}

struct Workers {
    asr: Arc<Queue<AsrJob>>,
    tr: Arc<Queue<TrJob>>,
    backend: Arc<dyn Backend>,
}

impl Drop for Workers {
    fn drop(&mut self) {
        self.asr.close();
        self.tr.close();
        self.backend.abort_transcribe();
        self.backend.abort_translate();
    }
}

fn words(s: &str) -> usize {
    s.split_whitespace().count().max(s.chars().filter(|c| !c.is_ascii()).count() / 6)
}

impl Workers {
    fn start(backend: Arc<dyn Backend>, tx: &Sender<Event>, verify: bool) -> Self {
        let (asr, tr) = (Arc::new(Queue::<AsrJob>::new()), Arc::new(Queue::<TrJob>::new()));
        let (q, b, out) = (asr.clone(), backend.clone(), tx.clone());
        std::thread::spawn(move || {
            let mut earlier = None;
            while let Some(j) = q.next() {
                let result = joint::hear(&*b, &j, &mut earlier);
                if out.send(Event::Heard { id: j.id, last: j.last, result }).is_err() {
                    break;
                }
            }
        });
        let (q, b, out) = (tr.clone(), backend.clone(), tx.clone());
        std::thread::spawn(move || {
            let mut last_live = Instant::now() - Duration::from_secs(60);
            while let Some(j) = q.next() {
                match j {
                    TrJob::Draft { id, draft, lang } => {
                        std::thread::sleep(b.live_gap().saturating_sub(last_live.elapsed()));
                        last_live = Instant::now();
                        let result = b.translate(&draft.source, &lang);
                        let _ = out.send(Event::Draft { id, draft, result });
                    }
                    TrJob::Final { id, text, lang, draft } => {
                        let result = finalize(&*b, &text, &lang, draft, verify, |t| {
                            let _ = out.send(Event::Checking { id, text: t.into() });
                        });
                        let _ = out.send(Event::Final { id, source: text, result });
                    }
                }
            }
        });
        Workers { asr, tr, backend }
    }
}

/// Yarım taslaktan gelen çeviride cümle sonu işareti eksik kalabilir; kaynaktakiyle tamamlanır.
fn match_ending(source: &str, text: String, target: &str) -> String {
    let mark = match source.trim_end().chars().last() {
        Some('.' | '。') => ['.', '。', '.'],
        Some('?' | '？' | '؟') => ['?', '？', '؟'],
        Some('!' | '！') => ['!', '！', '!'],
        _ => return text,
    };
    if !text.trim_end().chars().last().is_some_and(char::is_alphanumeric) {
        return text;
    }
    let style = match target.split('-').next() {
        Some("zh" | "ja") => 1,
        Some("ar" | "fa" | "ur") => 2,
        _ => 0,
    };
    format!("{}{}", text.trim_end(), mark[style])
}

/// Tam cümle geldiğinde: taslak eksikse önce baştan çevrilir, sonra çeviri kaynak cümleyle karşılaştırılıp düzeltilir.
fn finalize(b: &dyn Backend, text: &str, lang: &str, draft: Option<Draft>, verify: bool, checking: impl Fn(&str)) -> Result<String, String> {
    let translate = || match b.translate(text, lang) {
        Ok(Some(t)) => Ok(t),
        Ok(None) => b.translate(text, lang).map(Option::unwrap_or_default), // eski taslakla birlikte kesilmiş
        Err(e) => Err(e),
    };
    // Cümlenin en az %80'ini gören taslak, karşılaştırmaya temel olabilir.
    let usable = draft.filter(|d| !d.text.is_empty() && words(&d.source) * 5 >= words(text) * 4);
    if !verify {
        return match usable {
            Some(d) if d.source == text => Ok(d.text),
            _ => translate(),
        };
    }
    let (base, fresh) = match usable {
        Some(d) => (d.text, false),
        None => (translate()?, true),
    };
    checking(&base);
    match b.verify(text, &base, lang) {
        Some(fixed) => Ok(fixed),
        None if fresh => Ok(base),
        None => translate(),
    }
}

struct Utterance {
    id: u64,
    last_partial: Instant,
    /// Önceki çözümleme; iki çözümlemenin ortak başı kararlı sayılır.
    previous: String,
    requested: String,
    /// Önceki sözün hemen ardından başladı; onun devamı olabilir.
    join: bool,
}

struct Pending {
    draft: Option<Draft>,
    cover: Option<Cover>,
}

pub struct Session<F: Field, O: Output> {
    cfg: Config,
    field: F,
    out: O,
    workers: Workers,
    editor: Editor,
    vad: Vad,
    next_id: u64,
    utterance: Option<Utterance>,
    /// Son çözümlemesi beklenen cümleler.
    awaiting_text: usize,
    /// Son çevirisi beklenen cümleler.
    pending: HashMap<u64, Pending>,
    /// Kullanıcı araya girdiği için alana yazılmayacak cümleler.
    panel_only: Vec<u64>,
    drafts: HashMap<u64, Draft>,
    /// Devamı gelebilecek son parça. Araya komut ya da elle düzenleme girince boşalır.
    tail: Option<u64>,
    /// Son sözün bittiği an.
    spoke_at: Option<Instant>,
    /// Devamı gelmezse geçmişe yazılacak son cümle.
    unlogged: Option<Segment>,
    lang: String,
    prompt: String,
    dirty: bool,
    send_deadline: Option<Instant>,
    closing: Option<Instant>,
    finished: Vec<Segment>,
    view: View,
    shown: Option<View>,
    flash_until: Instant,
    /// Ses göstergesi saniyede en çok 20 kez güncellenir.
    level_at: Instant,
    peak: f32,
}

/// Aynı anda gösterilen taslağın kararlı kısmı: art arda iki çözümlemenin ortak kelimeleri.
fn stable_prefix(previous: &str, current: &str) -> String {
    let same = previous.split_whitespace().zip(current.split_whitespace()).take_while(|(a, b)| a == b).count();
    current.split_whitespace().take(same).collect::<Vec<_>>().join(" ")
}

/// Whisper'ın sessizlikte uydurduğu bilinen kalıplar.
pub fn is_hallucination(h: &Heard) -> bool {
    let low = crate::languages::fold(h.text.trim());
    let known = ["altyazi m.k", "altyazi:", "abone olmayi unutmayin", "subtitles by", "thanks for watching", "izlediginiz icin tesekkur", "amara.org"];
    low.chars().all(|c| !c.is_alphanumeric())
        || h.confidence < 0.3
        || known.iter().any(|k| low.contains(k)) && low.chars().count() < 60
        || low.starts_with('[') && low.ends_with(']')
        || low.starts_with('(') && low.ends_with(')')
}

impl<F: Field, O: Output> Session<F, O> {
    pub fn new(cfg: Config, field: F, out: O, backend: Arc<dyn Backend>, tx: &Sender<Event>) -> Self {
        let workers = Workers::start(backend, tx, cfg.verify);
        let written = if cfg.translate { cfg.target.as_str() } else { cfg.source.as_deref().unwrap_or("") };
        let mut editor = Editor::default();
        editor.no_spaces = written.starts_with("zh") || written.starts_with("ja");
        let view = View {
            phase: Phase::Listening,
            attached: field.attached(),
            app: field.app(),
            heard: String::new(),
            pieces: Vec::new(),
            corrected: false,
            command: None,
            message: None,
            has_text: false,
        };
        Session {
            lang: cfg.source.clone().unwrap_or_default(),
            vad: Vad::new(cfg.pause_ms),
            cfg,
            field,
            out,
            workers,
            editor,
            next_id: 1,
            utterance: None,
            awaiting_text: 0,
            pending: HashMap::new(),
            panel_only: Vec::new(),
            drafts: HashMap::new(),
            tail: None,
            spoke_at: None,
            unlogged: None,
            prompt: String::new(),
            dirty: false,
            send_deadline: None,
            closing: None,
            finished: Vec::new(),
            view,
            shown: None,
            flash_until: Instant::now(),
            level_at: Instant::now(),
            peak: 0.0,
        }
    }

    pub fn run(mut self, rx: &Receiver<Event>) {
        self.refresh();
        loop {
            match rx.recv_timeout(Duration::from_millis(100)) {
                Ok(Event::Stop) if self.closing.is_some() => break,
                Ok(e) => self.handle(e),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
            self.tick();
            if self.closing.is_some_and(|since| self.idle() || since.elapsed() > Duration::from_secs(20)) {
                break;
            }
        }
        self.log_last();
    }

    /// Bekleyen son cümleyi geçmişe yazar.
    fn log_last(&mut self) {
        if let Some(s) = self.unlogged.take() {
            self.log(&s.source, &s.text);
        }
    }

    fn log(&self, source: &str, text: &str) {
        let target = if self.cfg.translate { &self.cfg.target } else { &self.lang };
        self.out.sentence(source, text, target);
    }

    /// Yeni söz önceki parçanın devamıysa: kapsadığı parça ve cümlenin zaten söylenmiş başı.
    fn continues(&self, id: u64, glue: Option<&str>) -> Option<(Cover, String)> {
        let glue = glue?;
        let prev = self.editor.segments().iter().rfind(|s| s.id < id)?;
        if self.tail != Some(prev.id) || self.editor.sending() || self.panel_only.contains(&prev.id) {
            return None;
        }
        // Çevirisi kesinleşmiş parçanın önceki cümlelerine dokunulmaz.
        let said = commands::sentences(&prev.source);
        let head = said.len() > 1 && !self.pending.contains_key(&prev.id) && commands::sentences(&prev.text).len() == said.len();
        let start = if head { said[said.len() - 1] } else { prev.source.trim() };
        (words(start) <= JOIN_MAX_WORDS).then(|| (Cover { prev: prev.id, head }, format!("{}{glue}", joint::open_end(start))))
    }

    fn idle(&self) -> bool {
        self.awaiting_text == 0 && self.pending.is_empty() && !self.editor.sending() && !self.dirty
    }

    fn alloc(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id - 1
    }

    pub fn handle(&mut self, event: Event) {
        match event {
            Event::Audio(samples) => self.on_audio(&samples),
            Event::MicLost => {
                self.view.message = Some(t("e_mic_lost"));
                self.stop();
            }
            Event::Heard { id, last: false, result } => {
                if let Ok(Some(h)) = result {
                    self.on_partial(id, h);
                }
            }
            Event::Heard { id, last: true, result } => {
                self.awaiting_text = self.awaiting_text.saturating_sub(1);
                match result {
                    Ok(Some(h)) if !is_hallucination(&h) => self.on_sentence(id, h),
                    Ok(_) => self.drop_draft(id),
                    Err(e) => {
                        self.drop_draft(id);
                        self.view.message = Some(e);
                    }
                }
            }
            Event::Draft { id, draft, result } => self.on_draft(id, draft, result),
            Event::Checking { id, text } => {
                if let Some(cover) = self.pending.get(&id).map(|p| p.cover) {
                    self.view.phase = Phase::Checking;
                    let source = self.source_of(id);
                    self.show(id, &source, &text, cover, false);
                }
            }
            Event::Final { id, source, result } => self.on_final(id, &source, result),
            Event::Stop => self.stop(),
            Event::Command(c) => self.execute(c),
        }
        self.refresh();
    }

    fn stop(&mut self) {
        if self.closing.is_none() {
            self.closing = Some(Instant::now());
            if let Some(e) = self.vad.finish() {
                self.on_vad(e);
            }
        }
    }

    // ---- ses ----------------------------------------------------------------------

    fn on_audio(&mut self, samples: &[f32]) {
        if self.closing.is_some() {
            return;
        }
        let rms = (samples.iter().map(|s| s * s).sum::<f32>() / samples.len().max(1) as f32).sqrt();
        self.peak = self.peak.max(rms);
        if self.level_at.elapsed() >= Duration::from_millis(50) {
            self.level_at = Instant::now();
            let loudest = std::mem::take(&mut self.peak);
            self.out.level(((20.0 * (loudest + 1e-6).log10() + 55.0) / 45.0).clamp(0.0, 1.0));
        }
        for e in self.vad.push(samples) {
            self.on_vad(e);
        }
        if let (Some(u), Some(audio)) = (self.utterance.as_mut(), self.vad.current()) {
            if u.last_partial.elapsed() >= PARTIAL_EVERY && audio.len() > RATE / 2 {
                u.last_partial = Instant::now();
                let (id, join, audio) = (u.id, u.join, audio.to_vec());
                let job = self.asr_job(id, audio, 0, false, join);
                self.workers.asr.push_live(job);
            }
        }
    }

    fn asr_job(&self, id: u64, audio: Vec<f32>, silence: usize, last: bool, join: bool) -> AsrJob {
        let commands = if self.cfg.voice_commands { self.cfg.source.clone() } else { Some(String::new()) };
        AsrJob { id, audio, silence, last, prompt: self.prompt.clone(), join, commands }
    }

    fn on_vad(&mut self, e: vad::Event) {
        match e {
            vad::Event::Start => {
                let id = self.alloc();
                // Komutla bölünen cümlelere yer kalsın: kimlikler söylenme sırasını belirler.
                self.next_id += 15;
                let last_partial = Instant::now() - PARTIAL_EVERY / 2;
                let join = self.spoke_at.is_some_and(|at| at.elapsed() < JOIN_WITHIN);
                self.utterance = Some(Utterance { id, last_partial, previous: String::new(), requested: String::new(), join });
                self.view.phase = Phase::Hearing;
                self.view.message = None;
            }
            vad::Event::End(audio, silence) => {
                let Some(u) = self.utterance.take() else { return };
                if audio.is_empty() {
                    self.drop_draft(u.id);
                    return;
                }
                self.spoke_at = Some(Instant::now());
                self.awaiting_text += 1;
                self.view.phase = Phase::Translating;
                let job = self.asr_job(u.id, audio, silence, true, u.join);
                if self.workers.asr.push_ordered(job) {
                    self.workers.backend.abort_transcribe();
                }
            }
        }
    }

    // ---- konuşma metni ---------------------------------------------------------------

    fn command_lang(&self) -> &str {
        if self.cfg.voice_commands { &self.lang } else { "" }
    }

    fn on_partial(&mut self, id: u64, h: Heard) {
        if is_hallucination(&h) {
            return;
        }
        if self.cfg.source.is_none() {
            self.lang = h.lang;
        }
        let text = h.text.split_whitespace().collect::<Vec<_>>().join(" ");
        let joined = self.continues(id, h.joins.as_deref());
        let (cover, start) = joined.map_or((None, String::new()), |(c, s)| (Some(c), s));
        let text = if h.joins.is_some() && cover.is_none() { joint::capitalize(&text, &self.lang) } else { text };
        self.view.heard = format!("{start}{text}");
        let pausing = self.vad.pausing();
        let live = commands::live_text(&text, self.command_lang());
        let Some(u) = self.utterance.as_mut().filter(|u| u.id == id) else { return };
        if u.requested.is_empty() {
            // Panelde yeni sözün altında önceki cümlenin çevirisi durmasın.
            self.view.pieces.clear();
            self.view.corrected = false;
        }
        // Duraklamada tamamı, konuşma sürerken yalnızca kararlı kısım çevrilir; yazı sürekli değişip durmaz.
        let ready = if pausing { live.clone() } else { stable_prefix(&u.previous, &live) };
        u.previous = live;
        if ready.is_empty() || words(&ready) < 2 && !pausing {
            return;
        }
        let ready = start + &ready;
        if ready == u.requested {
            return;
        }
        u.requested = ready.clone();
        if self.cfg.translate {
            self.workers.tr.push_live(TrJob::Draft { id, draft: Draft { source: ready, text: String::new(), cover }, lang: self.lang.clone() });
        } else {
            self.show(id, &ready, &ready, cover, false);
        }
    }

    fn on_draft(&mut self, id: u64, draft: Draft, result: Result<Option<String>, String>) {
        if draft.cover.is_some_and(|c| self.tail != Some(c.prev)) {
            return; // birleştirildiği cümle bu arada silindi ya da gönderildi
        }
        let current = self.utterance.as_ref().is_some_and(|u| u.id == id);
        match result {
            Ok(Some(text)) if current || self.awaiting_text > 0 => {
                if current {
                    self.show(id, &draft.source, &text, draft.cover, false);
                }
                self.drafts.insert(id, Draft { text, ..draft });
            }
            Err(e) if !e.is_empty() => self.view.message = Some(e),
            _ => {}
        }
    }

    fn drop_draft(&mut self, id: u64) {
        self.drafts.remove(&id);
        self.editor.discard(id);
        self.dirty = true;
        self.view.heard.clear();
        self.settle_phase();
    }

    /// Tamamlanan söz: metin kısmı çevrilip düzeltilir, komut kısmı sırası gelince uygulanır.
    fn on_sentence(&mut self, id: u64, h: Heard) {
        if self.cfg.source.is_none() {
            self.lang = h.lang.clone();
        }
        self.view.heard = h.text.trim().into();
        let lang = self.command_lang();
        let mut parts = commands::split(h.text.trim(), lang);
        if let (Some(hint), [Part::Text(text)]) = (&h.hint, parts.as_slice()) {
            if let Some(c) = commands::recognize_short(text, hint, lang) {
                parts = vec![Part::Command(c)];
            }
        }
        let mut draft = self.drafts.remove(&id);
        if !matches!(parts.first(), Some(Part::Text(_))) {
            self.editor.discard(id);
            self.dirty = true;
            draft = None;
        }
        // Söz komutla başlıyorsa önceki cümlenin devamı değildir.
        let mut joins = h.joins.filter(|_| matches!(parts.first(), Some(Part::Text(_))));
        for (n, part) in parts.into_iter().take(15).enumerate() {
            let id = id + n as u64;
            match part {
                Part::Command(Command::Send | Command::DeleteAll) if h.confidence < 0.45 => self.view.message = Some(t("dict_unclear")),
                Part::Command(c) => self.execute_at(c, id),
                Part::Text(text) => {
                    let joined = self.continues(id, joins.as_deref());
                    let refused = joins.take().is_some() && joined.is_none();
                    let (cover, text) = match joined {
                        Some((cover, start)) => (Some(cover), start + &text),
                        None if refused => (None, joint::capitalize(&text, &self.lang)),
                        None => (None, text),
                    };
                    self.begin_after(cover);
                    self.view.heard = text.clone();
                    self.prompt = text.chars().rev().take(200).collect::<Vec<_>>().into_iter().rev().collect();
                    if self.cfg.translate {
                        // Çeviri gelene kadar da belgede yeri olsun; "geri al" ve "gönder" doğru sırayla çalışır.
                        draft = draft.filter(|d| d.cover == cover);
                        let shown = draft.as_ref().map_or(String::new(), |d| d.text.clone());
                        self.commit(id, &text, &shown, cover);
                        self.pending.insert(id, Pending { draft: draft.clone(), cover });
                        let job = TrJob::Final { id, text, lang: self.lang.clone(), draft: draft.take() };
                        if self.workers.tr.push_ordered(job) {
                            self.workers.backend.abort_translate();
                        }
                    } else {
                        let old = self.text_of(id);
                        self.commit(id, &text, &text, cover);
                        self.present(&old, &text);
                        self.unlogged = Some(Segment { id, source: text.clone(), text, cover: None });
                    }
                    self.tail = Some(id);
                }
            }
        }
        self.settle_phase();
    }

    /// Yeni cümleden önce sıradakini geçmişe yazar; yeni söz onun devamıysa yarım hâli yazılmaz.
    fn begin_after(&mut self, cover: Option<Cover>) {
        let Some(c) = cover.filter(|c| self.unlogged.as_ref().is_some_and(|s| s.id == c.prev)) else { return self.log_last() };
        let Some(s) = self.unlogged.take().filter(|_| c.head) else { return };
        let (said, written) = (commands::sentences(&s.source), commands::sentences(&s.text));
        self.log(&said[..said.len().saturating_sub(1)].join(" "), &written[..written.len().saturating_sub(1)].join(" "));
    }

    /// Cümleyi geri alınabilir bir adım olarak belgeye işler.
    fn commit(&mut self, id: u64, source: &str, text: &str, cover: Option<Cover>) {
        let draft = self.editor.segments().iter().find(|s| s.id == id).cloned();
        self.editor.discard(id); // geri alınca taslak değil, cümlenin hiç olmadığı durum gelmeli
        self.editor.checkpoint();
        // Yeni çeviri gelene kadar canlı taslak görünür kalır.
        let (text, cover) = match &draft {
            Some(d) if text.is_empty() => (d.text.as_str(), d.cover),
            _ => (text, cover.filter(|_| !text.is_empty())),
        };
        self.editor.set(id, source, text, cover);
        self.dirty = true;
    }

    fn source_of(&self, id: u64) -> String {
        self.editor.segments().iter().find(|s| s.id == id).map_or(String::new(), |s| s.source.clone())
    }

    fn text_of(&self, id: u64) -> String {
        self.editor.segments().iter().find(|s| s.id == id).map_or(String::new(), |s| s.text.clone())
    }

    fn show(&mut self, id: u64, source: &str, text: &str, cover: Option<Cover>, last: bool) {
        let newest = self.editor.segments().iter().all(|s| s.id <= id);
        let known = self.editor.segments().iter().any(|s| s.id == id);
        // Silinmiş bir cümlenin geç gelen çevirisi onu geri getirmez.
        if known || !last && !self.pending.contains_key(&id) {
            self.editor.set(id, source, text, cover);
            self.dirty = true;
        } else {
            self.editor.set_history_only(id, text, cover);
        }
        if newest {
            self.view.pieces = vec![Piece { text: text.into(), changed: false }];
            self.view.corrected = false;
        }
    }

    fn present(&mut self, old: &str, new: &str) {
        self.view.pieces = if old.is_empty() { vec![Piece { text: new.into(), changed: false }] } else { mark_changes(old, new) };
        self.view.corrected = self.view.pieces.iter().any(|p| p.changed);
    }

    fn on_final(&mut self, id: u64, source: &str, result: Result<String, String>) {
        let Some(pending) = self.pending.remove(&id) else { return };
        match result {
            Ok(text) => {
                let newest = self.editor.segments().iter().all(|s| s.id <= id) && self.utterance.is_none();
                let old = Some(self.text_of(id)).filter(|t| !t.is_empty()).or(pending.draft.map(|d| d.text)).unwrap_or_default();
                let text = match_ending(source, text, &self.cfg.target);
                self.show(id, source, &text, pending.cover, true);
                if newest {
                    self.present(&old, &text);
                }
                // Devamı söylendiyse yarım hâli yazılmaz.
                let mut covers = self.editor.segments().iter().map(|s| s.cover).chain(self.pending.values().map(|p| p.cover));
                let continued = covers.any(|c| c.is_some_and(|c| c.prev == id));
                if self.tail == Some(id) {
                    self.log_last();
                    self.unlogged = Some(Segment { id, source: source.into(), text, cover: None });
                } else if !continued {
                    self.log(source, &text);
                }
            }
            Err(e) => {
                // Çevrilemeyen söz kaybolmaz: panelde kaynak metin kalır, alandaki taslak bozulmaz.
                self.view.heard = source.into();
                self.view.message = Some(e);
                if self.text_of(id).is_empty() {
                    self.editor.discard(id);
                }
            }
        }
        self.settle_phase();
    }

    fn settle_phase(&mut self) {
        self.view.phase = if self.utterance.is_some() {
            Phase::Hearing
        } else if self.awaiting_text > 0 || !self.pending.is_empty() {
            Phase::Translating
        } else {
            Phase::Listening
        };
    }

    // ---- komutlar -------------------------------------------------------------------

    fn execute(&mut self, c: Command) {
        let id = self.alloc();
        self.execute_at(c, id);
    }

    fn execute_at(&mut self, c: Command, id: u64) {
        self.tail = None;
        self.log_last();
        let (name, ok) = match c {
            Command::DeleteSentence => ("delete", self.editor.delete_sentence()),
            Command::DeleteWord => ("delete", self.editor.delete_word()),
            Command::DeleteAll => ("delete", self.editor.delete_all()),
            Command::Undo => ("undo", self.editor.undo()),
            Command::Redo => ("redo", self.editor.redo()),
            Command::NewLine | Command::NewParagraph => {
                self.editor.add_break(id, c == Command::NewParagraph);
                ("new_line", true)
            }
            Command::Copy => {
                let text = self.all_text();
                if !text.is_empty() {
                    self.out.copy(&text);
                }
                ("copy", !text.is_empty())
            }
            Command::Send => {
                let ok = self.field.attached();
                if ok {
                    self.editor.hold_for_send();
                    self.send_deadline = Some(Instant::now() + Duration::from_secs(15));
                }
                ("send", ok)
            }
            Command::Stop => {
                self.stop();
                ("stop", true)
            }
        };
        // Silinen cümlenin bekleyen çevirisi alana geri dönmesin.
        let alive: Vec<u64> = self.editor.segments().iter().map(|s| s.id).collect();
        self.pending.retain(|id, _| alive.contains(id) || self.panel_only.contains(id));
        self.view.command = Some(name);
        self.view.message = (!ok).then(|| t(if c == Command::Send { "dict_no_field" } else { "dict_nothing" }));
        self.flash_until = Instant::now() + Duration::from_millis(1600);
        if matches!(name, "delete" | "undo" | "redo") {
            let last = self.editor.segments().last().map_or(String::new(), |s| s.text.trim().to_string());
            self.view.pieces = if last.is_empty() { Vec::new() } else { vec![Piece { text: last, changed: false }] };
            self.view.corrected = false;
        }
        self.dirty = true;
        self.settle_phase();
    }

    fn all_text(&self) -> String {
        let done = self.finished.iter().map(|s| s.text.trim());
        done.chain([self.editor.text().trim()]).filter(|t| !t.is_empty()).collect::<Vec<_>>().join("\n")
    }

    // ---- alan -------------------------------------------------------------------------

    fn is_live(&self, id: u64) -> bool {
        self.utterance.as_ref().is_some_and(|u| u.id == id) || self.pending.contains_key(&id)
    }

    pub fn tick(&mut self) {
        let state = self.field.poll();
        let live: Vec<u64> = self.editor.segments().iter().map(|s| s.id).filter(|id| self.is_live(*id)).collect();
        match state {
            FieldState::Same | FieldState::Busy => {}
            FieldState::Touched => {
                // Yarım cümlenin yazılmış kısmı artık kullanıcınındır; devamı yalnızca panelde gösterilir.
                if self.editor.has_typed() {
                    self.panel_only.extend(live);
                    self.finished.extend(self.editor.release_typed());
                }
            }
            FieldState::Moved => {
                let moved = self.editor.move_to_new_field(|id| live.contains(&id));
                self.finished.extend(moved);
                self.dirty = true;
            }
            FieldState::Detached => {
                if self.editor.has_typed() {
                    let done = self.editor.move_to_new_field(|id| live.contains(&id));
                    self.finished.extend(done);
                }
            }
        }
        if state == FieldState::Detached && self.editor.sending() {
            self.view.message = Some(t("dict_no_field"));
            self.finished.extend(self.editor.release_typed());
        }
        if state != FieldState::Busy && self.dirty {
            self.sync();
        }
        if self.editor.sending() && state != FieldState::Busy {
            let late = self.send_deadline.is_some_and(|d| Instant::now() > d);
            let waiting = self.editor.send_waits_for(|id| self.pending.contains_key(&id));
            if late || !waiting {
                match self.editor.send(&mut self.field) {
                    Ok(sent) => self.finished.extend(sent),
                    Err(e) => self.view.message = Some(e),
                }
                self.dirty = true;
            }
        }
        let waiting_for_more = self.closing.is_none() && self.spoke_at.is_some_and(|at| at.elapsed() < JOIN_WITHIN);
        if self.utterance.is_none() && self.awaiting_text == 0 && !waiting_for_more {
            self.log_last();
        }
        if self.view.command.is_some() && Instant::now() > self.flash_until {
            self.view.command = None;
        }
        self.refresh();
    }

    fn sync(&mut self) {
        for id in &self.panel_only {
            if let Some(s) = self.editor.segments().iter().find(|s| s.id == *id).cloned() {
                self.editor.discard(*id);
                if let Some(old) = self.finished.iter_mut().find(|f| f.id == *id) {
                    old.text = s.text;
                }
            }
        }
        // Canlı yazma kapalıysa yalnızca tamamlanmış cümleler alana yazılır.
        let hold_live = !self.cfg.type_live && self.editor.segments().last().is_some_and(|s| self.is_live(s.id));
        if hold_live {
            return;
        }
        if self.field.attached() {
            if let Err(e) = self.editor.sync(&mut self.field) {
                self.view.message = Some(e);
                self.finished.extend(self.editor.release_typed());
            }
        }
        self.dirty = false;
    }

    fn refresh(&mut self) {
        if self.closing.is_some() {
            self.view.phase = Phase::Finishing;
        }
        self.view.attached = self.field.attached();
        self.view.app = self.field.app();
        self.view.has_text = !self.finished.is_empty() || !self.editor.is_empty();
        if self.shown.as_ref() != Some(&self.view) {
            self.out.view(&self.view);
            self.shown = Some(self.view.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{mpsc, Mutex};

    #[derive(Default)]
    struct Shared {
        text: String,
        sent: Vec<String>,
        states: Vec<FieldState>,
        sentences: Vec<(String, String)>,
        views: Vec<View>,
        copied: String,
    }

    #[derive(Clone)]
    struct Fake(Arc<Mutex<Shared>>, bool);

    impl Typist for Fake {
        fn insert(&mut self, text: &str) -> Result<(), String> {
            self.0.lock().unwrap().text.push_str(text);
            Ok(())
        }
        fn erase(&mut self, text: &str) -> Result<(), String> {
            let mut s = self.0.lock().unwrap();
            s.text = s.text.strip_suffix(text).expect("alanda olmayan metin silinemez").into();
            Ok(())
        }
        fn send(&mut self) -> Result<(), String> {
            let mut s = self.0.lock().unwrap();
            let text = std::mem::take(&mut s.text);
            s.sent.push(text);
            Ok(())
        }
    }

    impl Field for Fake {
        fn poll(&mut self) -> FieldState {
            self.0.lock().unwrap().states.pop().unwrap_or(FieldState::Same)
        }
        fn attached(&self) -> bool {
            self.1
        }
        fn app(&self) -> String {
            "test".into()
        }
    }

    impl Output for Fake {
        fn view(&self, view: &View) {
            self.0.lock().unwrap().views.push(view.clone());
        }
        fn level(&self, _: f32) {}
        fn sentence(&self, source: &str, text: &str, _: &str) {
            self.0.lock().unwrap().sentences.push((source.into(), text.into()));
        }
        fn copy(&self, text: &str) {
            self.0.lock().unwrap().copied = text.into();
        }
    }

    /// Ses örneklerinin genliği hangi cümlenin söylendiğini belirtir; taslak ilk yarıyı duyar. Whisper gibi, tek başına
    /// duyduğu yarım sözün sonuna da nokta koyar; devamıyla birlikte duyunca koymaz.
    struct Script(Vec<&'static str>);

    fn amplitude(line: usize) -> f32 {
        0.2 + line as f32 * 0.02
    }

    impl Backend for Script {
        fn transcribe(&self, audio: &[f32], last: bool, _: &str) -> Result<Option<Heard>, String> {
            let mut said: Vec<usize> = audio.iter().filter(|s| s.abs() > 0.1).map(|s| ((s.abs() - 0.2) / 0.02).round() as usize).collect();
            said.dedup();
            let mut text = String::new();
            for (n, line) in said.iter().map(|i| self.0[*i]).enumerate() {
                if n > 0 {
                    let continued = line.starts_with(char::is_lowercase);
                    text = if continued { joint::open_end(&text).into() } else { text } + " ";
                }
                let w: Vec<_> = line.split(' ').collect();
                text += &if last || n + 1 < said.len() { line.to_string() } else { w[..w.len().div_ceil(2)].join(" ") };
            }
            if said.len() == 1 {
                text = joint::capitalize(&text, "tr");
            }
            Ok(Some(Heard { text, lang: "tr".into(), confidence: 0.9, hint: None, joins: None }))
        }
        fn translate(&self, text: &str, _: &str) -> Result<Option<String>, String> {
            Ok(Some(format!("<{text}>")))
        }
        fn verify(&self, source: &str, draft: &str, _: &str) -> Option<String> {
            assert_eq!(draft, format!("<{source}>"), "eksik taslak denetime gitmeden yenilenmeli");
            Some(format!("{source}!"))
        }
        fn live_gap(&self) -> Duration {
            Duration::ZERO
        }
    }

    fn cfg() -> Config {
        Config { translate: true, source: Some("tr".into()), target: "en".into(), type_live: true, verify: true, voice_commands: true, pause_ms: 300 }
    }

    /// Her cümleyi "söyler" (ses + sessizlik) ve oturumu sonuna kadar çalıştırır.
    fn speak(cfg: Config, attached: bool, states: &[(usize, FieldState)], lines: &[&'static str]) -> Shared {
        let shared = Arc::new(Mutex::new(Shared::default()));
        let fake = Fake(shared.clone(), attached);
        let (tx, rx) = mpsc::channel();
        let backend = Arc::new(Script(lines.to_vec()));
        let mut s = Session::new(cfg, fake.clone(), fake, backend, &tx);
        let quiet = |n: usize| (0..n).map(|i| if i % 2 == 0 { 0.0005 } else { -0.0005 }).collect::<Vec<f32>>();
        let loud = |line: usize, n: usize| (0..n).map(move |i| if i % 8 < 4 { amplitude(line) } else { -amplitude(line) }).collect::<Vec<f32>>();
        let settle = |s: &mut Session<Fake, Fake>| {
            for _ in 0..400 {
                while let Ok(e) = rx.recv_timeout(Duration::from_millis(3)) {
                    s.handle(e);
                }
                s.tick();
                if s.idle() {
                    break;
                }
            }
        };
        s.handle(Event::Audio(quiet(RATE)));
        for i in 0..lines.len() {
            if let Some((_, st)) = states.iter().find(|(n, _)| *n == i) {
                shared.lock().unwrap().states.push(*st);
                s.tick();
            }
            for _ in 0..3 {
                s.handle(Event::Audio(loud(i, RATE / 2)));
                std::thread::sleep(Duration::from_millis(5));
                if let Some(u) = s.utterance.as_mut() {
                    u.last_partial -= PARTIAL_EVERY;
                }
                while let Ok(e) = rx.recv_timeout(Duration::from_millis(5)) {
                    s.handle(e);
                }
                s.tick();
            }
            s.handle(Event::Audio(quiet(RATE)));
            settle(&mut s);
        }
        s.handle(Event::Stop);
        settle(&mut s);
        drop(s);
        Arc::try_unwrap(shared).ok().map(|m| m.into_inner().unwrap()).unwrap_or_default()
    }

    #[test]
    fn dictates_verifies_and_sends() {
        let r = speak(cfg(), true, &[], &["Yarın saat beşte geliyorum.", "Seni orada bekliyor olacağım.", "Gönder."]);
        assert_eq!(r.sent, ["Yarın saat beşte geliyorum.! Seni orada bekliyor olacağım.!"]);
        assert_eq!(r.text, "");
        assert_eq!(r.sentences.len(), 2);
        assert!(r.views.iter().any(|v| v.phase == Phase::Checking));
        assert!(r.views.iter().any(|v| v.command == Some("send")));
    }

    #[test]
    fn live_draft_appears_before_sentence_ends() {
        let r = speak(cfg(), true, &[], &["Yarın saat beşte geliyorum dostum."]);
        assert!(r.views.iter().any(|v| v.phase == Phase::Hearing && !v.pieces.is_empty()));
        assert_eq!(r.text, "Yarın saat beşte geliyorum dostum.!");
    }

    #[test]
    fn delete_and_undo_by_voice() {
        assert_eq!(speak(cfg(), true, &[], &["Birinci cümle budur.", "İkinci cümle budur.", "Sil."]).text, "Birinci cümle budur.!");
        let r = speak(cfg(), true, &[], &["Birinci cümle budur.", "İkinci cümle budur.", "Sil.", "Geri al."]);
        assert_eq!(r.text, "Birinci cümle budur.! İkinci cümle budur.!");
        assert_eq!(speak(cfg(), true, &[], &["Birinci cümle budur.", "Geri al."]).text, "");
        assert_eq!(speak(cfg(), true, &[], &["Birinci cümle budur.", "Hepsini sil.", "Yenisi bu olsun."]).text, "Yenisi bu olsun.!");
    }

    #[test]
    fn plain_dictation_skips_translation() {
        let r = speak(Config { translate: false, ..cfg() }, true, &[], &["Merhaba dünya nasılsın.", "Yeni satır.", "İyi günler dilerim."]);
        assert_eq!(r.text, "Merhaba dünya nasılsın.\nİyi günler dilerim.");
    }

    #[test]
    fn commands_can_be_disabled() {
        let r = speak(Config { voice_commands: false, translate: false, ..cfg() }, true, &[], &["Gönder."]);
        assert_eq!((r.text.as_str(), r.sent.len()), ("Gönder.", 0));
    }

    #[test]
    fn without_a_field_nothing_is_typed_or_sent() {
        let r = speak(cfg(), false, &[], &["Birinci cümle budur.", "Kopyala.", "Gönder."]);
        assert_eq!((r.text.as_str(), r.sent.len()), ("", 0));
        assert_eq!(r.copied, "Birinci cümle budur.!");
    }

    #[test]
    fn manual_edit_protects_existing_text() {
        let r = speak(cfg(), true, &[(1, FieldState::Touched)], &["Birinci cümle budur.", "Sil.", "İkinci cümle budur."]);
        assert_eq!(r.text, "Birinci cümle budur.! İkinci cümle budur.!");
    }

    #[test]
    fn sentence_split_by_a_pause_is_translated_as_one() {
        let lines = ["Evet bir test yapıyorum.", "Haber vereyim ki Ankara'da.", "fırtınadan dolayı uçuşların saati değişiyor.", "Umarım düzgün çalışır."];
        let r = speak(cfg(), true, &[], &lines);
        let whole = "Haber vereyim ki Ankara'da fırtınadan dolayı uçuşların saati değişiyor.";
        assert_eq!(r.text, format!("Evet bir test yapıyorum.! {whole}! Umarım düzgün çalışır.!"));
        // Geçmişe ve sonraki çevirilerin bağlamına yarım cümle girmez.
        let logged: Vec<&str> = r.sentences.iter().map(|s| s.0.as_str()).collect();
        assert_eq!(logged, ["Evet bir test yapıyorum.", whole, "Umarım düzgün çalışır."]);
        // Canlı taslak da bütün cümleye göre çevrilir.
        assert!(r.views.iter().any(|v| v.phase == Phase::Hearing && v.pieces.iter().any(|p| p.text == "<Haber vereyim ki Ankara'da fırtınadan dolayı uçuşların>")));
        assert_eq!(speak(Config { translate: false, ..cfg() }, true, &[], &lines[1..3]).text, whole);
    }

    #[test]
    fn joined_sentence_obeys_commands() {
        let half = ["Bu projeyi bitirmek için.", "iki haftaya daha ihtiyacımız var."];
        let whole = "Bu projeyi bitirmek için iki haftaya daha ihtiyacımız var.!";
        let say = |rest: &[&'static str]| speak(cfg(), true, &[], &[&half[..], rest].concat());
        assert_eq!(say(&["Gönder."]).sent, [whole]);
        assert_eq!(say(&["Sil."]).text, "");
        assert_eq!(say(&["Geri al."]).text, "Bu projeyi bitirmek için.!");
        assert_eq!(say(&["Sil.", "Geri al."]).text, whole);
        // Araya komut girince sonraki söz birleştirilmez, silinen kelimeler geri gelmez.
        assert_eq!(speak(cfg(), true, &[], &[half[0], "Kelimeyi sil.", half[1]]).text, "Bu projeyi bitirmek İki haftaya daha ihtiyacımız var.!");
    }

    /// Devamı, ilk yarının çevirisi daha bitmeden söylenebilir.
    #[test]
    fn continuation_may_overtake_the_first_half() {
        let shared = Arc::new(Mutex::new(Shared::default()));
        let fake = Fake(shared.clone(), true);
        let (tx, rx) = mpsc::channel();
        let mut s = Session::new(cfg(), fake.clone(), fake, Arc::new(Script(Vec::new())), &tx);
        let heard = |text: &str, joins: Option<&str>| Heard { text: text.into(), lang: "tr".into(), confidence: 0.9, hint: None, joins: joins.map(Into::into) };
        s.on_sentence(1, heard("Bu bir test. Bu projeyi bitirmek için.", None));
        s.on_sentence(17, heard("iki hafta gerekiyor.", Some(", ")));
        while !s.idle() {
            s.handle(rx.recv_timeout(Duration::from_secs(5)).unwrap());
            s.tick();
        }
        s.log_last();
        let whole = "Bu bir test. Bu projeyi bitirmek için, iki hafta gerekiyor.";
        let r = shared.lock().unwrap();
        assert_eq!(r.text, format!("{whole}!"));
        assert_eq!(r.sentences, [(whole.to_string(), format!("{whole}!"))]);
    }

    #[test]
    fn half_heard_command_is_not_joined() {
        assert_eq!(speak(cfg(), true, &[], &["Birden telefonum kapandı.", "bunu si"]).text, "Birden telefonum kapandı.! Bunu si!");
    }

    #[test]
    fn text_edited_by_hand_is_not_joined() {
        let r = speak(cfg(), true, &[(1, FieldState::Touched)], &["Bu projeyi bitirmek için.", "iki haftaya daha ihtiyacımız var."]);
        assert_eq!(r.text, "Bu projeyi bitirmek için.! İki haftaya daha ihtiyacımız var.!");
    }

    #[test]
    fn typing_only_final_sentences() {
        let r = speak(Config { type_live: false, ..cfg() }, true, &[], &["Birinci cümle budur."]);
        assert_eq!(r.text, "Birinci cümle budur.!");
    }

    #[test]
    fn completes_missing_punctuation() {
        let f = |s: &str, t: &str, l| match_ending(s, t.into(), l);
        assert_eq!(f("Geliyorum.", "I am coming", "en"), "I am coming.");
        assert_eq!(f("Geliyor musun?", "هل ستأتي", "ar"), "هل ستأتي؟");
        assert_eq!(f("Geliyorum.", "来ます", "ja"), "来ます。");
        assert_eq!(f("Geliyorum.", "Coming!", "en"), "Coming!");
        assert_eq!(f("Geliyorum", "I am coming", "en"), "I am coming");
    }

    #[test]
    fn filters_hallucinations() {
        let h = |t: &str, c| Heard { text: t.into(), lang: "tr".into(), confidence: c, hint: None, joins: None };
        assert!(is_hallucination(&h("Altyazı M.K.", 0.9)));
        assert!(is_hallucination(&h(" [Müzik] ", 0.9)));
        assert!(is_hallucination(&h("...", 0.9)));
        assert!(is_hallucination(&h("Merhaba", 0.1)));
        assert!(!is_hallucination(&h("Sil.", 0.6)));
    }
}
