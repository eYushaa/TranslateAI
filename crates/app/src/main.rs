//! TranslateAI: Windows genelinde çeviri, ekrandan okuma ve dikte.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(unsafe_op_in_unsafe_fn)]

mod commands;
mod controller;
mod dictation;
mod download;
mod history;
mod i18n;
mod languages;
mod llm_models;
mod log;
mod paths;
#[cfg(private)]
#[path = "../private/mod.rs"]
mod private;
mod prompts;
mod providers;
mod selection;
mod service;
mod settings;
mod sidecar;
mod textproc;
mod win;
mod windows_ui;

use std::sync::{Arc, Mutex};

use tauri::menu::{CheckMenuItemBuilder, Menu, MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, RunEvent, WindowEvent};

use controller::{Controller, Tone, Ui};
use dictation::Dictation;
use i18n::{t, tf};
use settings::{Settings, Store};
use windows_ui::Desktop;

pub const APP_NAME: &str = "TranslateAI";

pub struct App {
    pub store: Arc<Store>,
    pub service: Arc<service::Service>,
    pub history: Arc<history::History>,
    pub controller: Arc<Controller>,
    pub dictation: Dictation,
    pub hotkeys: win::hotkeys::Manager,
    pub hotkey_status: Mutex<win::hotkeys::Status>,
}

impl App {
    /// Kısayolları kaydeder; çakışmaları bildirir.
    pub fn apply_hotkeys(&self, app: &AppHandle) {
        let s = self.store.get();
        let status = self.hotkeys.apply(&s.hotkeys.bindings(), s.hotkeys.enabled);
        let problems: Vec<_> = status.values().flatten().cloned().collect();
        *self.hotkey_status.lock().unwrap_or_else(|e| e.into_inner()) = status;
        if !problems.is_empty() {
            Desktop(app.clone()).toast(Tone::Error, &t("notify_hk_warn"), &problems.join("\n"));
        }
    }
}

/// Kısayol, tepsi ve arayüz düğmelerinin ortak girişi.
pub fn perform(app: &AppHandle, action: &str) {
    let state = app.state::<App>();
    match action {
        "alt_m" => windows_ui::show_picker(app),
        "alt_o" => windows_ui::start_snip(app),
        "alt_d" => state.dictation.toggle(),
        "alt_b" | "alt_n" | "alt_v" | "alt_c" => {
            let (c, action) = (state.controller.clone(), action.to_string());
            std::thread::spawn(move || c.run(&action));
        }
        "copy_last" => {
            let last = state.controller.last.lock().unwrap_or_else(|e| e.into_inner()).clone();
            let ui = Desktop(app.clone());
            if last.is_empty() || win::clipboard::write_text(&last, false).is_err() {
                ui.toast(Tone::Info, &t("notify_no_copy_title"), &t("notify_no_copy_msg"));
            } else {
                ui.toast(Tone::Done, &t("notify_copied_title"), &t("notify_copied_msg"));
            }
        }
        "autostart" => {
            let on = !state.store.get().general.start_with_windows;
            change_settings(app, |s| s.general.start_with_windows = on);
        }
        "hotkeys" => {
            let on = !state.store.get().hotkeys.enabled;
            change_settings(app, |s| s.hotkeys.enabled = on);
        }
        "history" => windows_ui::show_main(app, Some("history")),
        "quit" => app.exit(0),
        _ => windows_ui::show_main(app, None),
    }
}

/// Ayarı kaydeder ve etkilenen her şeyi günceller.
pub fn change_settings(app: &AppHandle, change: impl FnOnce(&mut Settings)) -> Option<Arc<Settings>> {
    let state = app.state::<App>();
    let old = state.store.get();
    let ui = Desktop(app.clone());
    let new = match state.store.update(change) {
        Ok(s) => s,
        Err(e) => {
            ui.toast(Tone::Error, &t("err_save"), &e.to_string());
            return None;
        }
    };
    if old.general.start_with_windows != new.general.start_with_windows {
        if let Err(e) = win::autostart::set_enabled(new.general.start_with_windows) {
            ui.toast(Tone::Error, &t("err_autostart_title"), &tf("err_autostart_msg", &[("exc", &e)]));
        }
    }
    let changed_keys = old.hotkeys.enabled != new.hotkeys.enabled || old.hotkeys.bindings() != new.hotkeys.bindings();
    if changed_keys {
        state.apply_hotkeys(app);
    }
    if old.providers.translateai.model != new.providers.translateai.model {
        providers::stop_engine();
    }
    if changed_keys || old.general.ui_language != new.general.ui_language || old.general.start_with_windows != new.general.start_with_windows {
        refresh_tray(app);
    }
    let _ = app.emit("settings", &*new);
    Some(new)
}

fn tray_menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let s = app.state::<App>().store.get();
    let item = |id: &str, key: &str, hotkey: &str| {
        let label = t(key);
        MenuItemBuilder::with_id(id, if hotkey.is_empty() { label } else { format!("{label}\t{hotkey}") }).build(app)
    };
    MenuBuilder::new(app)
        .item(&item("open", "tray_open", "")?)
        .separator()
        .item(&item("alt_d", "tray_dictation", &s.hotkeys.alt_d)?)
        .item(&item("alt_o", "tray_ocr", &s.hotkeys.alt_o)?)
        .item(&item("alt_m", "tray_change_lang", &s.hotkeys.alt_m)?)
        .item(&item("copy_last", "tray_copy_last", "")?)
        .item(&item("history", "tray_history", "")?)
        .separator()
        .item(&CheckMenuItemBuilder::with_id("hotkeys", t("tray_enable_hotkeys")).checked(s.hotkeys.enabled).build(app)?)
        .item(&CheckMenuItemBuilder::with_id("autostart", t("tray_autostart")).checked(s.general.start_with_windows).build(app)?)
        .separator()
        .item(&item("quit", "tray_quit", "")?)
        .build()
}

fn refresh_tray(app: &AppHandle) {
    if let (Some(tray), Ok(menu)) = (app.tray_by_id("main"), tray_menu(app)) {
        let _ = tray.set_menu(Some(menu));
    }
}

struct DictationHost(AppHandle);
struct DictationOutput(AppHandle);

impl dictation::Host for DictationHost {
    fn opened(&self, intro: dictation::Intro) {
        self.0.state::<windows_ui::Payloads>().set("hud-view", serde_json::Value::Null);
        windows_ui::show_hud(&self.0, intro);
        let _ = self.0.emit("dictation", true);
    }
    fn closed(&self) {
        let _ = self.0.emit("dictation", false);
        let _ = self.0.emit_to("hud", "closed", ());
    }
    fn failed(&self, message: String, needs_model: bool) {
        Desktop(self.0.clone()).toast(Tone::Error, &t("dict_failed"), &message);
        if needs_model {
            windows_ui::show_main(&self.0, Some("dictation"));
        }
    }
    fn output(&self) -> Box<dyn dictation::Output> {
        Box::new(DictationOutput(self.0.clone()))
    }
}

impl dictation::Output for DictationOutput {
    fn view(&self, view: &dictation::View) {
        self.0.state::<windows_ui::Payloads>().set("hud-view", serde_json::to_value(view).unwrap_or_default());
        let _ = self.0.emit_to("hud", "view", view);
    }
    fn level(&self, level: f32) {
        let _ = self.0.emit_to("hud", "level", level);
    }
    fn sentence(&self, source: &str, text: &str, target: &str) {
        self.0.state::<App>().controller.dictated(source, text, target);
    }
    fn copy(&self, text: &str) {
        let _ = win::clipboard::write_text(text, false);
    }
}

fn setup(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let store = Arc::new(Store::open(&paths::settings_path()));
    let service = Arc::new(service::Service::new(store.clone()));
    let history = Arc::new(history::History::new(paths::history_path()));
    let ui = Arc::new(Desktop(app.clone()));
    let controller = Arc::new(Controller::new(store.clone(), service.clone(), history.clone(), ui.clone()));
    let host = Arc::new(DictationHost(app.clone()));
    let handle = app.clone();
    app.manage(App {
        dictation: Dictation::new(store.clone(), service.clone(), host),
        store: store.clone(),
        service,
        history,
        controller,
        hotkeys: win::hotkeys::Manager::new(move |name| perform(&handle, name)),
        hotkey_status: Mutex::default(),
    });

    let s = store.get();
    TrayIconBuilder::with_id("main")
        .icon(app.default_window_icon().cloned().ok_or("simge yok")?)
        .tooltip(APP_NAME)
        .menu(&tray_menu(app)?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, e| perform(app, e.id().as_ref()))
        .on_tray_icon_event(|tray, e| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                windows_ui::show_main(tray.app_handle(), None);
            }
        })
        .build(app)?;

    // Uygulama taşındıysa başlangıç girdisindeki yol da düzelir.
    // Ayrı bir veri klasörüyle çalıştırılan kopya, asıl kurulumun girdisine dokunmaz.
    let separate = std::env::var_os("TRANSLATEAI_HOME").is_some();
    if let Err(e) = if separate { Ok(()) } else { win::autostart::set_enabled(s.general.start_with_windows) } {
        warn!("başlangıç girdisi eşitlenemedi: {e}");
    }
    app.state::<App>().apply_hotkeys(app);
    if store.first_run {
        let _ = store.update(|_| {});
    }
    if store.first_run || !std::env::args().any(|a| a == "--background") {
        windows_ui::show_main(app, None);
    }
    info!("başladı v{} first_run={}", env!("CARGO_PKG_VERSION"), store.first_run);
    Ok(())
}

fn main() {
    let builder = tauri::Builder::default();
    #[cfg(private)]
    let builder = private::attach(builder);
    let app = builder
        .plugin(tauri_plugin_single_instance::init(|app, _, _| windows_ui::show_main(app, None)))
        .manage(windows_ui::Payloads::default())
        .manage(windows_ui::Snip::default())
        .invoke_handler(commands::handler())
        .setup(|app| setup(app.handle()))
        .on_window_event(|w, e| {
            if let (WindowEvent::CloseRequested { api, .. }, "main") = (e, w.label()) {
                if w.state::<App>().store.get().general.minimize_to_tray {
                    api.prevent_close();
                    let _ = w.hide();
                } else {
                    w.app_handle().exit(0);
                }
            }
        })
        .build(tauri::generate_context!());
    match app {
        Ok(app) => app.run(|app, e| match e {
            // Pencereler kapansa da tepside çalışmaya devam eder.
            RunEvent::ExitRequested { api, code: None, .. } => api.prevent_exit(),
            RunEvent::Exit => {
                app.state::<App>().hotkeys.stop();
                providers::stop_engine();
                dictation::stop_engine();
            }
            _ => {}
        }),
        Err(e) => warn!("başlatılamadı: {e}"),
    }
}
