//! Dikte: yerel Whisper ile konuşmayı yazıya döker, konuşurken çevirir, cümle bitince düzeltir.

mod audio;
pub mod commands;
mod diff;
mod editor;
mod joint;
pub mod models;
mod queue;
mod session;
mod vad;

use std::path::PathBuf;
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use translateai_proto::{samples_to_bytes, AsrRequest, Reply};

pub use audio::microphones;
pub use commands::Command;
pub use session::{Output, View};
use session::{Backend, Config, Event, Field, FieldState, Heard, Session};

use crate::i18n::{t, tf};
use crate::providers::{abort_engine, warm_engine, Kind, Provider};
use crate::service::Service;
use crate::settings::{Settings, Store};
use crate::sidecar::{Failure, Sidecar};
use crate::win::{field, hook, input};
use crate::{info, languages};

/// Bu Vulkan uzantısının programları ilk kullanımda 5–20 sn derlenip canlı yazıyı donduruyor; Whisper'a kazancı yok.
static ASR: Sidecar = Sidecar::new("translateai-asr.exe", &["GGML_VK_DISABLE_COOPMAT2"]);
static LOADED: Mutex<Option<(PathBuf, bool)>> = Mutex::new(None);
/// Motorun gerçekten ekran kartında mı çalıştığı.
static ON_GPU: Mutex<bool> = Mutex::new(false);

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn stop_engine() {
    *lock(&LOADED) = None;
    ASR.stop();
}

fn asr_error(f: Failure) -> String {
    let name = ("name", "Whisper");
    match f {
        Failure::Missing => t("e_engine_missing"),
        Failure::Timeout => tf("e_timeout", &[name]),
        Failure::Crashed => tf("e_engine_crash", &[name]),
        Failure::Aborted => String::new(),
        Failure::Overflow => tf("e_bad", &[name]),
        Failure::Engine(detail) => tf("e_engine", &[name, ("detail", &detail)]),
    }
}

fn load(path: &PathBuf, gpu: bool) -> Result<(), Failure> {
    let mut loaded = lock(&LOADED);
    if !ASR.ensure()? && loaded.as_ref().is_some_and(|(p, g)| p == path && *g == gpu) {
        return Ok(());
    }
    *loaded = None;
    let id = ASR.next_id();
    let started = std::time::Instant::now();
    let req = AsrRequest::Load { id, path: path.to_string_lossy().into_owned(), gpu };
    if let Reply::Loaded { device, .. } = ASR.request(id, &req, &[], Duration::from_secs(180))? {
        info!("whisper yüklendi device={device} ms={}", started.elapsed().as_millis());
        *lock(&ON_GPU) = device == "gpu";
    }
    *loaded = Some((path.clone(), gpu));
    Ok(())
}

// ---- gerçek tanıma ve çeviri --------------------------------------------------------

struct Real {
    service: Arc<Service>,
    model: PathBuf,
    gpu: bool,
    source: Option<String>,
    target: String,
    voice_commands: bool,
}

/// Whisper'ın dil kodları bölge taşımaz.
fn whisper_code(code: &str) -> String {
    let c = languages::normalize(code);
    c.split('-').next().unwrap_or("en").to_string()
}

impl Real {
    fn listen(&self, audio: &[f32], last: bool, wide: bool, prompt: &str) -> Result<Option<Heard>, String> {
        load(&self.model, self.gpu).map_err(asr_error)?;
        // Kodlayıcı saniyede 50 konum üretir; kısa sesle tam 30 saniyelik pencere hesaplamak boşa zamandır.
        let needed = (audio.len() / 320 + 128).max(768) as i32;
        let full_window = needed >= 1500 || wide && *lock(&ON_GPU);
        let id = ASR.next_id();
        let req = AsrRequest::Transcribe {
            id,
            lang: self.source.as_deref().map(whisper_code),
            beam: if last { 5 } else { 1 },
            audio_ctx: if full_window { 0 } else { needed },
            prompt: prompt.into(),
        };
        match ASR.request(id, &req, &samples_to_bytes(audio), Duration::from_secs(60)) {
            Ok(Reply::Transcript { lang, segments, ms, .. }) => {
                let scores: Vec<String> = segments.iter().map(|s| format!("{:.2}/{:.2}", s.confidence, s.no_speech)).collect();
                info!("tanıma last={last} audio_ms={} ms={ms} güven/sessizlik={}", audio.len() / 16, scores.join(" "));
                let kept: Vec<_> = segments.iter().filter(|s| !(s.no_speech > 0.6 && s.confidence < 0.5)).collect();
                let confidence = kept.iter().map(|s| s.confidence).sum::<f32>() / kept.len().max(1) as f32;
                Ok(Some(Heard { text: kept.iter().map(|s| s.text.as_str()).collect::<String>().trim().into(), lang, confidence, hint: None, joins: None }))
            }
            Ok(_) | Err(Failure::Aborted) => Ok(None),
            Err(f) => Err(asr_error(f)),
        }
    }
}

impl Backend for Real {
    fn transcribe(&self, audio: &[f32], last: bool, prompt: &str) -> Result<Option<Heard>, String> {
        // Kısa sözde önceki cümle Whisper'ı yanıltır ("sil" yerine kalıp cümle uydurur); yalnızca uzun sözde verilir.
        let short = last && audio.len() < vad::SHORT;
        let quiet = [0.0; vad::RATE / 2];
        let padded;
        let audio = if short {
            // Whisper, çevresinde sessizlik olan tek heceyi belirgin biçimde daha iyi tanır.
            padded = [&quiet[..], audio, &quiet[..]].concat();
            &padded
        } else {
            audio
        };
        let mut heard = self.listen(audio, last, last && !short, if short { "" } else { prompt })?;
        if let Some(h) = heard.as_mut().filter(|h| self.voice_commands && short && h.text.split(' ').count() <= 4) {
            let lang = self.source.clone().unwrap_or_else(|| h.lang.clone());
            if !h.text.is_empty() && commands::recognize(&h.text, &lang).is_none() {
                h.hint = self.listen(audio, true, true, &commands::hint_prompt(&lang))?.map(|x| x.text);
            }
        }
        Ok(heard)
    }

    fn abort_transcribe(&self) {
        ASR.abort(|upto| AsrRequest::Abort { upto });
    }

    fn translate(&self, text: &str, lang: &str) -> Result<Option<String>, String> {
        match self.service.translate_draft(text, &self.target, Some(lang).filter(|l| !l.is_empty())) {
            Ok(o) => Ok(Some(o.text)),
            Err(e) if e.kind == Kind::Aborted => Ok(None),
            Err(e) => Err(e.message),
        }
    }

    fn abort_translate(&self) {
        abort_engine();
    }

    fn verify(&self, source: &str, draft: &str, lang: &str) -> Option<String> {
        let provider = self.service.verifier()?;
        let started = std::time::Instant::now();
        let out = self.service.verify(provider, source, draft, Some(lang).filter(|l| !l.is_empty()), &self.target);
        info!("denetim provider={} ok={} changed={} ms={}", provider.id(), out.is_ok(), out.as_ref().is_ok_and(|o| o != draft), started.elapsed().as_millis());
        out.ok()
    }

    fn live_gap(&self) -> Duration {
        Duration::from_millis(if self.service.active() == Provider::Engine { 250 } else { 900 })
    }
}

// ---- odaktaki metin alanı -------------------------------------------------------------

struct ScreenField {
    inspector: field::Inspector,
    target: Option<input::Target>,
    activity: u64,
    /// Yazılamayan alan her seferinde yeniden sorgulanmasın.
    rejected: Option<(isize, isize, u64)>,
    ctrl_enter: bool,
    app: String,
    _guard: hook::Guard,
}

impl ScreenField {
    fn new(ctrl_enter: bool) -> Self {
        let guard = hook::Guard::install();
        let mut f = ScreenField {
            inspector: field::Inspector::new(),
            target: None,
            activity: hook::activity(),
            rejected: None,
            ctrl_enter,
            app: String::new(),
            _guard: guard,
        };
        if let Some(now) = input::foreground() {
            f.try_attach(now);
        }
        f
    }

    fn try_attach(&mut self, now: input::Target) -> bool {
        self.activity = hook::activity();
        let key = (now.hwnd, now.focus, self.activity);
        if self.rejected == Some(key) {
            return false;
        }
        let ok = !now.is_ours() && now.unsupported().is_none() && self.inspector.focused(now.caret.is_some()) == field::Field::Editable;
        if ok {
            self.inspector.remember_focus();
            self.app = now.process.trim_end_matches(".exe").to_string();
            self.target = Some(now);
        } else {
            self.rejected = Some(key);
            self.target = None;
            self.app.clear();
        }
        ok
    }
}

impl ScreenField {
    /// Tuşlar yalnızca bağlı alana gider; pencere bu arada değiştiyse hiçbir şey yazılmaz.
    fn ensure_focus(&self) -> Result<(), String> {
        if self.target.as_ref().is_some_and(|t| t.still_focused()) { Ok(()) } else { Err(t("e_focus_changed")) }
    }
}

impl editor::Typist for ScreenField {
    fn insert(&mut self, text: &str) -> Result<(), String> {
        self.ensure_focus()?;
        let Some(target) = &self.target else { return Ok(()) };
        if target.rich_edit().is_some_and(|r| r.insert(text)) {
            return Ok(());
        }
        let pace = target.pace();
        for (i, line) in text.split('\n').enumerate() {
            if i > 0 {
                input::shift_enter()?;
            }
            input::type_text(line, pace)?;
        }
        Ok(())
    }

    fn erase(&mut self, text: &str) -> Result<(), String> {
        self.ensure_focus()?;
        let Some(target) = &self.target else { return Ok(()) };
        if target.rich_edit().is_some_and(|r| r.erase(text)) {
            return Ok(());
        }
        input::backspace(text.chars().count(), target.pace())
    }

    fn send(&mut self) -> Result<(), String> {
        // Uygulama yazılan son harfleri işlesin; yoksa Enter öne geçebilir.
        std::thread::sleep(Duration::from_millis(120));
        self.ensure_focus()?;
        if self.ctrl_enter { input::ctrl_enter() } else { input::enter() }
    }
}

impl Field for ScreenField {
    fn poll(&mut self) -> FieldState {
        // Kısayolun Alt tuşu hâlâ basılıysa yazılan harfler menü komutuna dönüşür.
        if !input::wait_modifiers_released(Duration::from_millis(1)) {
            return FieldState::Busy;
        }
        let Some(now) = input::foreground() else { return FieldState::Busy };
        let same_window = self.target.as_ref().is_some_and(|t| t.hwnd == now.hwnd && t.focus == now.focus);
        if same_window {
            let seen = hook::activity();
            if seen == self.activity {
                return FieldState::Same;
            }
            // Tarayıcıda farklı alanlar aynı pencereyi paylaşır; öğenin kendisi karşılaştırılır.
            if self.inspector.focus_unchanged() {
                self.activity = seen;
                return FieldState::Touched;
            }
        }
        let had = self.target.is_some();
        if self.try_attach(now) {
            FieldState::Moved
        } else if had {
            FieldState::Detached
        } else {
            FieldState::Same
        }
    }

    fn attached(&self) -> bool {
        self.target.is_some()
    }

    fn app(&self) -> String {
        self.app.clone()
    }
}

// ---- yönetim ------------------------------------------------------------------------------

/// Bir oturumun başında gösterilecek bilgiler.
#[derive(serde::Serialize, Clone)]
pub struct Intro {
    pub translate: bool,
    pub source: String,
    pub target: String,
    pub rtl: bool,
}

pub trait Host: Send + Sync + 'static {
    fn opened(&self, intro: Intro);
    fn closed(&self);
    fn failed(&self, message: String, needs_model: bool);
    fn output(&self) -> Box<dyn Output>;
}

impl Output for Box<dyn Output> {
    fn view(&self, view: &View) {
        (**self).view(view)
    }
    fn level(&self, level: f32) {
        (**self).level(level)
    }
    fn sentence(&self, source: &str, text: &str, target: &str) {
        (**self).sentence(source, text, target)
    }
    fn copy(&self, text: &str) {
        (**self).copy(text)
    }
}

pub struct Dictation {
    store: Arc<Store>,
    service: Arc<Service>,
    host: Arc<dyn Host>,
    running: Arc<Mutex<Option<Sender<Event>>>>,
    /// Boşta kalan motoru kapatma sayacı.
    sessions: Arc<std::sync::atomic::AtomicU64>,
}

const IDLE_UNLOAD: Duration = Duration::from_secs(180);

impl Dictation {
    pub fn new(store: Arc<Store>, service: Arc<Service>, host: Arc<dyn Host>) -> Self {
        Dictation { store, service, host, running: Default::default(), sessions: Default::default() }
    }

    pub fn toggle(&self) {
        let running = lock(&self.running).clone();
        match running {
            Some(tx) if tx.send(Event::Stop).is_ok() => {}
            _ => self.start(),
        }
    }

    pub fn command(&self, c: Command) {
        if let Some(tx) = lock(&self.running).as_ref() {
            let _ = tx.send(Event::Command(c));
        }
    }

    fn start(&self) {
        let s = self.store.get();
        if !ASR.available() {
            return self.host.failed(t("e_engine_missing"), false);
        }
        let Some(model) = models::selected(&s) else { return self.host.failed(t("e_no_whisper"), true) };
        let (tx, rx) = mpsc::channel();
        *lock(&self.running) = Some(tx.clone());
        let session = self.sessions.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        let (service, host, running, sessions) = (self.service.clone(), self.host.clone(), self.running.clone(), self.sessions.clone());
        std::thread::spawn(move || {
            let result = run(&s, model, service, &*host, &tx, &rx);
            *lock(&running) = None;
            host.closed();
            if let Err(message) = result {
                host.failed(message, false);
            }
            std::thread::sleep(IDLE_UNLOAD);
            if lock(&running).is_none() && sessions.load(std::sync::atomic::Ordering::Relaxed) == session {
                stop_engine();
                info!("whisper boşta kaldığı için kapatıldı");
            }
        });
    }
}

fn run(s: &Settings, model: PathBuf, service: Arc<Service>, host: &dyn Host, tx: &Sender<Event>, rx: &mpsc::Receiver<Event>) -> Result<(), String> {
    let source = s.dictation_source();
    let target = s.target_for("alt_d");
    // Konuşulan dil hedef dille aynıysa çevrilecek bir şey yoktur.
    let translate = s.dictation.translate && !source.as_deref().is_some_and(|l| languages::same(l, &target));
    let written = if translate { target.clone() } else { source.clone().unwrap_or_default() };
    input::suppress_menu(); // Alt bırakılınca odak metin alanından menüye kaymasın
    let field = ScreenField::new(s.dictation.send_key == "ctrl_enter");
    host.opened(Intro {
        translate,
        source: source.as_deref().map_or_else(|| t("auto_detect"), languages::display),
        target: languages::display(&target),
        rtl: ["ar", "he", "fa", "ur", "ps", "yi", "ku"].contains(&written.split('-').next().unwrap_or("")),
    });

    // Ses, model yüklenirken de toplanır; ilk sözcükler kaybolmaz.
    let audio_tx = tx.clone();
    let _mic = audio::start(&s.dictation.microphone, move |a| {
        let _ = audio_tx.send(a.map_or(Event::MicLost, Event::Audio));
    })?;
    let gpu = s.dictation.use_gpu;
    let settings = s.clone();
    let warm_llm = translate && (service.active() == Provider::Engine || s.dictation.verify && service.verifier() == Some(Provider::Engine));
    if warm_llm {
        std::thread::spawn(move || warm_engine(&settings));
    }
    load(&model, gpu).map_err(asr_error)?;

    let cfg = Config {
        translate,
        source: source.clone(),
        target: target.clone(),
        type_live: s.dictation.type_live,
        verify: s.dictation.verify,
        voice_commands: s.dictation.voice_commands,
        pause_ms: s.dictation.pause_ms,
    };
    let backend = Arc::new(Real { service, model, gpu, source, target, voice_commands: s.dictation.voice_commands });
    info!("dikte başladı translate={translate}");
    Session::new(cfg, field, host.output(), backend, tx).run(rx);
    info!("dikte bitti");
    Ok(())
}
