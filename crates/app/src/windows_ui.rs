//! Pencereler: ana pencere, dikte paneli, bildirim, çeviri kutusu, dil seçici ve ekran seçimi.
//!
//! Panel ve bildirimler odağı ÇALMAZ; kullanıcının yazdığı uygulama önde kalır.

use std::collections::HashMap;
use std::sync::Mutex;

use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use crate::controller::{Popup, Tone, Ui};
use crate::win::{screen, window};
use crate::{warn, APP_NAME};

/// Pencere sonradan yüklenirse son içeriği buradan alır.
#[derive(Default)]
pub struct Payloads {
    data: Mutex<HashMap<String, Value>>,
    /// Pencere başına son istek numarası: geç kalan bir "göster", sonraki "gizle"yi ezmesin.
    turns: Mutex<HashMap<String, u64>>,
}

impl Payloads {
    pub fn get(&self, label: &str) -> Option<Value> {
        self.data.lock().unwrap_or_else(|e| e.into_inner()).get(label).cloned()
    }

    pub fn set(&self, label: &str, value: Value) {
        self.data.lock().unwrap_or_else(|e| e.into_inner()).insert(label.into(), value);
    }

    fn turn(&self, label: &str) -> u64 {
        let mut turns = self.turns.lock().unwrap_or_else(|e| e.into_inner());
        let n = turns.entry(label.into()).or_default();
        *n += 1;
        *n
    }

    fn is_current(&self, label: &str, turn: u64) -> bool {
        self.turns.lock().unwrap_or_else(|e| e.into_inner()).get(label) == Some(&turn)
    }
}

#[derive(Clone, Copy)]
struct Spec {
    label: &'static str,
    width: f64,
    height: f64,
    /// Odağı almadan gösterilir.
    passive: bool,
}

const HUD: Spec = Spec { label: "hud", width: 620.0, height: 172.0, passive: true };
const TOAST: Spec = Spec { label: "toast", width: 372.0, height: 96.0, passive: true };
const POPUP: Spec = Spec { label: "popup", width: 460.0, height: 220.0, passive: true };
const PICKER: Spec = Spec { label: "picker", width: 420.0, height: 540.0, passive: false };

fn floating(app: &AppHandle, spec: Spec) -> tauri::Result<WebviewWindow> {
    if let Some(w) = app.get_webview_window(spec.label) {
        return Ok(w);
    }
    let w = WebviewWindowBuilder::new(app, spec.label, WebviewUrl::App(format!("{}.html", spec.label).into()))
        .title(APP_NAME)
        .inner_size(spec.width, spec.height)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .visible(false)
        .build()?;
    if spec.passive {
        window::set_no_activate(w.hwnd()?);
    }
    Ok(w)
}

/// İçeriği iletir, konumlandırır ve gösterir.
fn present(app: &AppHandle, spec: Spec, data: impl Serialize, place: impl Fn(&Area, f64) -> (f64, f64) + Send + 'static) {
    let value = serde_json::to_value(data).unwrap_or_default();
    app.state::<Payloads>().set(spec.label, value.clone());
    let turn = app.state::<Payloads>().turn(spec.label);
    let app = app.clone();
    // Pencere kurulumu ana iş parçacığını bekler; olay işleyicisinden çağrılınca kilitlenmesin.
    std::thread::spawn(move || {
        static BUILD: Mutex<()> = Mutex::new(());
        let _one_at_a_time = BUILD.lock().unwrap_or_else(|e| e.into_inner());
        let shown = floating(&app, spec).and_then(|w| {
            if !app.state::<Payloads>().is_current(spec.label, turn) {
                return Ok(());
            }
            // Pencere kurulurken içerik yenilenmiş olabilir.
            let _ = w.emit_to(spec.label, "data", app.state::<Payloads>().get(spec.label).unwrap_or(value));
            let area = Area::at_cursor(&w);
            let (x, y) = place(&area, area.scale);
            w.set_size(PhysicalSize::new((spec.width * area.scale) as u32, (spec.height * area.scale) as u32))?;
            w.set_position(PhysicalPosition::new(x as i32, y as i32))?;
            if spec.passive {
                window::show_no_activate(w.hwnd()?);
            } else {
                w.show()?;
                w.set_focus()?;
            }
            Ok(())
        });
        if let Err(e) = shown {
            warn!("pencere gösterilemedi {}: {e}", spec.label);
        }
    });
}

pub fn hide(app: &AppHandle, label: &str) {
    app.state::<Payloads>().turn(label);
    if let Some(w) = app.get_webview_window(label) {
        let passive = [HUD, TOAST, POPUP].iter().any(|s| s.label == label);
        match w.hwnd() {
            Ok(hwnd) if passive => window::hide(hwnd),
            _ => drop(w.hide()),
        }
    }
}

/// İmlecin bulunduğu ekranın görev çubuğu dışındaki alanı.
struct Area {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    scale: f64,
}

impl Area {
    fn at_cursor(w: &WebviewWindow) -> Area {
        let (cx, cy) = window::cursor();
        let monitors = w.available_monitors().unwrap_or_default();
        let inside = |m: &&tauri::Monitor| {
            let (p, s) = (m.position(), m.size());
            (p.x..p.x + s.width as i32).contains(&cx) && (p.y..p.y + s.height as i32).contains(&cy)
        };
        let Some(m) = monitors.iter().find(inside).or(monitors.first()) else {
            return Area { x: 0.0, y: 0.0, w: 1280.0, h: 720.0, scale: 1.0 };
        };
        let r = m.work_area();
        Area { x: r.position.x as f64, y: r.position.y as f64, w: r.size.width as f64, h: r.size.height as f64, scale: m.scale_factor() }
    }

    fn clamp(&self, x: f64, y: f64, w: f64, h: f64) -> (f64, f64) {
        (x.clamp(self.x, (self.x + self.w - w).max(self.x)), y.clamp(self.y, (self.y + self.h - h).max(self.y)))
    }
}

pub fn show_hud(app: &AppHandle, intro: impl Serialize) {
    present(app, HUD, intro, |a, k| (a.x + (a.w - HUD.width * k) / 2.0, a.y + a.h - (HUD.height + 12.0) * k));
}

pub fn show_picker(app: &AppHandle) {
    present(app, PICKER, Value::Null, |a, k| (a.x + (a.w - PICKER.width * k) / 2.0, a.y + (a.h - PICKER.height * k) / 2.0));
}

/// İçerik yüksekliğine göre boyutlandırır; alt kenara yaslı pencereler yukarı doğru büyür.
pub fn fit(w: &WebviewWindow, height: f64) {
    let k = w.scale_factor().unwrap_or(1.0);
    let (Ok(size), Ok(pos)) = (w.outer_size(), w.outer_position()) else { return };
    let area = Area::at_cursor(w);
    let h = (height.clamp(40.0, 640.0) * k).min(area.h).round() as u32;
    if h == size.height {
        return;
    }
    let grows_up = matches!(w.label(), "hud" | "toast");
    let y = if grows_up { pos.y + size.height as i32 - h as i32 } else { area.clamp(pos.x as f64, pos.y as f64, size.width as f64, h as f64).1 as i32 };
    let _ = w.set_size(PhysicalSize::new(size.width, h));
    let _ = w.set_position(PhysicalPosition::new(pos.x, y));
}

pub fn show_main(app: &AppHandle, page: Option<&str>) {
    let (app, page) = (app.clone(), page.map(String::from));
    std::thread::spawn(move || {
        if let Some(w) = app.get_webview_window("main") {
            let _ = w.unminimize();
            let _ = w.show();
            let _ = w.set_focus();
            if let Some(p) = page {
                let _ = w.emit_to("main", "page", p);
            }
            return;
        }
        let url = page.map_or("index.html".into(), |p| format!("index.html#{p}"));
        let built = WebviewWindowBuilder::new(&app, "main", WebviewUrl::App(url.into()))
            .title(APP_NAME)
            .inner_size(1060.0, 720.0)
            .min_inner_size(820.0, 560.0)
            .decorations(false)
            .shadow(true)
            .center()
            .visible(false) // ilk boyama bitince arayüz gösterir; beyaz parlama olmaz
            .build();
        if let Err(e) = built {
            warn!("ana pencere açılamadı: {e}");
        }
    });
}

// ---- ekran seçimi -----------------------------------------------------------------------

#[derive(Default)]
pub struct Snip(pub Mutex<HashMap<String, (screen::Monitor, screen::Image)>>);

pub fn start_snip(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        if !app.state::<Snip>().0.lock().unwrap_or_else(|e| e.into_inner()).is_empty() {
            return; // seçim zaten açık
        }
        for (i, m) in screen::monitors().into_iter().enumerate() {
            let label = format!("snip-{i}");
            let Some(img) = screen::capture(m) else { continue };
            app.state::<Snip>().0.lock().unwrap_or_else(|e| e.into_inner()).insert(label.clone(), (m, img));
            let built = WebviewWindowBuilder::new(&app, &label, WebviewUrl::App("snip.html".into()))
                .title(APP_NAME)
                .decorations(false)
                .transparent(true)
                .shadow(false)
                .resizable(false)
                .always_on_top(true)
                .skip_taskbar(true)
                .visible(false)
                .build()
                .and_then(|w| {
                    w.set_position(PhysicalPosition::new(m.x, m.y))?;
                    w.set_size(PhysicalSize::new(m.width, m.height))?;
                    w.show()?;
                    w.set_focus()
                });
            if let Err(e) = built {
                warn!("seçim penceresi açılamadı: {e}");
                end_snip(&app);
                return;
            }
        }
    });
}

/// Tüm seçim pencerelerini kapatır ve yakalanan görüntüleri bırakır.
pub fn end_snip(app: &AppHandle) -> HashMap<String, (screen::Monitor, screen::Image)> {
    let shots = std::mem::take(&mut *app.state::<Snip>().0.lock().unwrap_or_else(|e| e.into_inner()));
    for (label, w) in app.webview_windows() {
        if label.starts_with("snip-") {
            let _ = w.destroy();
        }
    }
    shots
}

// ---- bildirim ve çeviri kutusu ------------------------------------------------------------

pub struct Desktop(pub AppHandle);

#[derive(Serialize)]
struct Toast<'a> {
    tone: Tone,
    title: &'a str,
    body: &'a str,
}

impl Ui for Desktop {
    fn toast(&self, tone: Tone, title: &str, body: &str) {
        present(&self.0, TOAST, Toast { tone, title, body }, |a, k| {
            (a.x + a.w - (TOAST.width + 8.0) * k, a.y + a.h - (TOAST.height + 8.0) * k)
        });
    }

    fn hide_toast(&self) {
        hide(&self.0, "toast");
    }

    fn popup(&self, popup: Popup) {
        let (x, y) = popup.at;
        present(&self.0, POPUP, popup, move |a, k| {
            a.clamp(x as f64 + 8.0 * k, y as f64 + 14.0 * k, POPUP.width * k, POPUP.height * k)
        });
    }

    fn popup_update(&self, popup: Popup) {
        let value = serde_json::to_value(popup).unwrap_or_default();
        self.0.state::<Payloads>().set(POPUP.label, value.clone());
        let _ = self.0.emit_to(POPUP.label, "data", value);
    }

    fn popup_hide(&self) {
        hide(&self.0, POPUP.label);
    }
}
