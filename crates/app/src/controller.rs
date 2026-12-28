//! Kısayol → seçimi al → çevir → yerine yaz akışı ve OCR.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use base64::Engine;
use serde::Serialize;
use serde_json::json;

use crate::history::History;
use crate::i18n::{t, tf};
use crate::providers::{engine_read, gemini_generate, reader_model, Provider};
use crate::service::{Outcome, Service};
use crate::settings::{Settings, Store};
use crate::win::{clipboard, ocr, screen::Image, window};
use crate::{info, languages, prompts, selection, warn};

/// Hızlı işlemlerde gereksiz "çevriliyor" bildirimi gösterilmez.
const BUSY_DELAY: Duration = Duration::from_millis(900);

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Tone {
    Busy,
    Done,
    Error,
    Info,
}

#[derive(Clone, Serialize)]
pub struct Popup {
    pub original: String,
    pub text: String,
    pub target: String,
    pub provider: String,
    pub rtl: bool,
    /// Çeviri hâlâ yazılıyor.
    pub live: bool,
    /// Artan sıra: geç ulaşan eski içerik yenisinin üzerine yazılmaz.
    pub seq: u64,
    #[serde(skip)]
    pub at: (i32, i32),
}

pub trait Ui: Send + Sync + 'static {
    fn toast(&self, tone: Tone, title: &str, body: &str);
    fn hide_toast(&self);
    fn popup(&self, popup: Popup);
    /// Açık çeviri kutusunun içeriğini yerinden oynatmadan yeniler.
    fn popup_update(&self, popup: Popup);
    fn popup_hide(&self);
}

pub struct Controller {
    store: Arc<Store>,
    service: Arc<Service>,
    history: Arc<History>,
    ui: Arc<dyn Ui>,
    busy: AtomicBool,
    pub last: Mutex<String>,
}

struct Busy<'a>(&'a AtomicBool);

impl Drop for Busy<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

pub fn is_rtl(code: &str) -> bool {
    matches!(code.split('-').next().unwrap_or(""), "ar" | "he" | "fa" | "ur" | "ps" | "yi")
}

impl Controller {
    pub fn new(store: Arc<Store>, service: Arc<Service>, history: Arc<History>, ui: Arc<dyn Ui>) -> Self {
        Controller { store, service, history, ui, busy: AtomicBool::new(false), last: Mutex::default() }
    }

    fn begin(&self) -> Option<Busy<'_>> {
        if self.busy.swap(true, Ordering::AcqRel) {
            self.ui.toast(Tone::Info, &t("notify_busy_prev_title"), &t("notify_busy_prev_msg"));
            return None;
        }
        Some(Busy(&self.busy))
    }

    fn error(&self, title: &str, message: &str) {
        self.ui.toast(Tone::Error, &t(title), message);
    }

    /// İş `BUSY_DELAY` içinde bitmezse bilgi gösterir. İş, sonucu kendisi göstermeye başlayınca aldığı işlevi çağırır.
    fn with_progress<T>(&self, title: String, body: String, work: impl FnOnce(&dyn Fn()) -> T) -> T {
        let (done, wait) = mpsc::channel::<()>();
        let ui = self.ui.clone();
        let shown = std::thread::spawn(move || {
            let slow = wait.recv_timeout(BUSY_DELAY) == Err(mpsc::RecvTimeoutError::Timeout);
            if slow {
                ui.toast(Tone::Busy, &title, &body);
            }
            slow
        });
        let out = work(&|| {
            let _ = done.send(());
            self.ui.hide_toast();
        });
        drop(done);
        if shown.join().unwrap_or(false) {
            self.ui.hide_toast();
        }
        out
    }

    /// Alt+B / Alt+N / Alt+V / Alt+C
    pub fn run(&self, action: &str) {
        let Some(_busy) = self.begin() else { return };
        let s = self.store.get();
        let sel = match selection::capture() {
            Ok(sel) => sel,
            Err(e) => return self.error("notify_err_selection", &e),
        };
        let target = s.target_for(action);
        let (prompt, title, body, done) = match action {
            "alt_v" => (Some(prompts::IMPROVE), t("notify_improving_title"), t("notify_improving_msg"), t("notify_improved_title")),
            "alt_c" => (Some(prompts::GRAMMAR), t("notify_grammar_title"), t("notify_grammar_msg"), t("notify_grammar_done_title")),
            _ => (None, t("notify_translating_title"), tf("notify_translating_msg", &[("target", &languages::display(&target))]), t("notify_translated_title")),
        };
        if action == "alt_n" {
            if let Some(out) = self.translate_live(&sel.text, &target, window::cursor()) {
                self.save(&s, &sel.text, &out, &target);
            }
            return;
        }
        let out = match self.with_progress(title, body, |_| self.service.translate(&sel.text, &target, prompt, None)) {
            Ok(o) => o,
            Err(e) => return self.error("notify_err_translation", &e),
        };
        self.remember_last(&out.text);
        if let Err(e) = sel.replace(&out.text) {
            // Çeviri kaybolmasın.
            let label = if prompt.is_some() { done.clone() } else { languages::display(&target) };
            self.ui.popup(popup(&sel.text, &out.text, out.provider, &label, &target, window::cursor()));
            self.error("notify_err_replacement", &e);
            self.save(&s, &sel.text, &out, &target);
            return;
        }
        let label = match action {
            "alt_v" => "improve",
            "alt_c" => "grammar",
            _ => &target,
        };
        self.save(&s, &sel.text, &out, label);
        if s.general.notify_on_done {
            let place = if prompt.is_some() { String::new() } else { format!(" • {}", languages::display(&target)) };
            self.ui.toast(Tone::Done, &done, &format!("{}{place}{}", out.provider.label(), timing(&out)));
        }
    }

    /// Çevirir ve sonucu çeviri kutusunda, mümkünse yazıldıkça gösterir.
    fn translate_live(&self, text: &str, target: &str, at: (i32, i32)) -> Option<Outcome> {
        let label = languages::display(target);
        let shown = AtomicBool::new(false);
        let body = tf("notify_translating_msg", &[("target", &label)]);
        let out = self.with_progress(t("notify_translating_title"), body, |showing| {
            let live = |part: &str| {
                let popup = Popup { live: true, ..popup(text, part, Provider::Engine, &label, target, at) };
                if shown.swap(true, Ordering::Relaxed) {
                    self.ui.popup_update(popup);
                } else {
                    showing();
                    self.ui.popup(popup);
                }
            };
            self.service.translate(text, target, None, Some(&live))
        });
        let shown = shown.into_inner();
        match out {
            Ok(out) => {
                self.remember_last(&out.text);
                let popup = popup(text, &out.text, out.provider, &label, target, at);
                // Kullanıcı kutuyu bu arada kapattıysa yeniden açılmaz.
                if shown { self.ui.popup_update(popup) } else { self.ui.popup(popup) }
                Some(out)
            }
            Err(e) => {
                if shown {
                    self.ui.popup_hide();
                }
                self.error("notify_err_translation", &e);
                None
            }
        }
    }

    fn remember_last(&self, text: &str) {
        *self.last.lock().unwrap_or_else(|e| e.into_inner()) = text.into();
    }

    fn save(&self, s: &Settings, src: &str, out: &Outcome, target: &str) {
        if s.privacy.history_enabled && self.history.add(src, &out.text, target, out.provider.id()).is_err() {
            warn!("geçmişe yazılamadı");
        }
    }

    /// Dikte cümlesi tamamlandı.
    pub fn dictated(&self, source: &str, text: &str, target: &str) {
        self.remember_last(text);
        let s = self.store.get();
        if source != text {
            self.service.remember(source, text, target);
        }
        if s.privacy.history_enabled && self.history.add(source, text, target, "dictation").is_err() {
            warn!("geçmişe yazılamadı");
        }
    }

    /// Ayarlar sayfasındaki deneme kutusu ve ana sayfa çevirisi.
    pub fn translate_text(&self, text: &str, target: &str) -> Result<Outcome, String> {
        let out = self.service.translate(text, target, None, None)?;
        self.remember_last(&out.text);
        self.save(&self.store.get(), text, &out, target);
        Ok(out)
    }

    /// Ekrandan kırpılan görüntüyü okuyup çevirir.
    pub fn ocr(&self, image: Image, at: (i32, i32)) {
        let Some(_busy) = self.begin() else { return };
        let s = self.store.get();
        let target = s.target_for("alt_o");
        let read = || self.with_progress(t("ocr_reading_title"), t("ocr_reading_msg"), |_| read_text(&s, &image));
        let text = match read() {
            Ok(text) if !text.is_empty() => text,
            Ok(_) => return self.error("ocr_empty_title", &t("ocr_empty_msg")),
            Err(e) => return self.error("ocr_empty_title", &e),
        };
        if s.ocr.copy_to_clipboard {
            let _ = clipboard::write_text(&text, false);
        }
        if let Some(out) = self.translate_live(&text, &target, at) {
            self.save(&s, &text, &out, &target);
        }
    }
}

fn popup(original: &str, text: &str, provider: Provider, label: &str, target: &str, at: (i32, i32)) -> Popup {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    Popup {
        original: original.trim().into(),
        text: text.trim().into(),
        target: label.into(),
        provider: provider.label().into(),
        rtl: is_rtl(target),
        live: false,
        seq: SEQ.fetch_add(1, Ordering::Relaxed) + 1,
        at,
    }
}

fn timing(o: &Outcome) -> String {
    if o.cached { t("notify_from_cache") } else { tf("notify_seconds", &[("seconds", &format!("{:.1}", o.seconds))]) }
}

fn read_text(s: &Settings, image: &Image) -> Result<String, String> {
    const PROMPT: &str = "Extract all text visible in this image accurately and verbatim, in its original language and script. \
                          Do not translate. Keep the line breaks. Do not add any descriptions, headers, intros, notes or markdown \
                          wrapper. Output ONLY the plain extracted text.";
    let engine = s.ocr.engine.as_str();
    if engine == "local" {
        return engine_read(s, image, PROMPT).map_err(|e| e.message);
    }
    if engine != "gemini" {
        let windows = ocr::recognize(image).inspect_err(|e| warn!("Windows OCR hatası: {e}")).ok();
        if let Some(r) = &windows {
            info!("Windows OCR len={} quality={:.2} complete={}", r.text.len(), r.quality, r.complete);
            if r.is_sure() {
                return Ok(r.text.clone());
            }
        }
        // Windows bu yazıyı bilmiyor olabilir: önce bilgisayardaki model, sonra izin varsa Gemini.
        if engine != "windows" && reader_model(s).is_some() {
            match engine_read(s, image, PROMPT) {
                Ok(text) if !text.is_empty() => {
                    info!("yerel model OCR len={}", text.len());
                    return Ok(text);
                }
                Ok(_) => {}
                Err(e) => warn!("yerel model OCR hatası: {:?}", e.kind),
            }
        }
        if engine == "windows" || !s.ocr.fallback_to_ai || !Provider::Gemini.is_configured(s) {
            return match windows {
                Some(r) if r.quality >= 0.65 || r.text.is_empty() => Ok(r.text),
                Some(_) => Err(t("ocr_script_msg")), // anlamsız harfler çevrilmez
                None => Ok(String::new()),
            };
        }
    }
    let png = base64::engine::general_purpose::STANDARD.encode(image.png());
    let parts = json!([{"inlineData": {"mimeType": "image/png", "data": png}}, {"text": PROMPT}]);
    gemini_generate(s, None, parts).map(|x| x.trim().to_string()).map_err(|e| e.message)
}
