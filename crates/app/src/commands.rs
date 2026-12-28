//! Arayüzün çağırdığı komutlar.

use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};

use crate::dictation::{self, models, Command};
use crate::history::Entry;
use crate::providers::{Provider, ALL};
use crate::settings::Settings;
use crate::win::{clipboard, ocr, secrets, window};
use crate::windows_ui::{self, Payloads};
use crate::{change_settings, i18n, languages, paths, prompts, App};

type Res<T> = Result<T, String>;

/// Ağ/disk/model işleri arayüzü dondurmasın.
async fn off_thread<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Res<T> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| e.to_string())
}

#[tauri::command]
fn boot(app: State<App>) -> Value {
    let s = app.store.get();
    let langs: Vec<Value> =
        languages::all().iter().map(|l| json!([l.code, languages::display(&l.code), l.native, format!("{} {} {}", l.turkish, l.native, l.english)])).collect();
    json!({
        "version": env!("CARGO_PKG_VERSION"),
        "lang": i18n::language(),
        "uiLanguages": i18n::UI_LANGUAGES,
        "text": i18n::bundle(),
        "languages": langs,
        "settings": *s,
        "presets": prompts::PRESETS,
        "hotkeys": *app.hotkey_status.lock().unwrap_or_else(|e| e.into_inner()),
    })
}

/// `patch`: ayar ağacının değişen dalları, ör. `{"dictation": {"verify": false}}`.
#[tauri::command]
async fn save(handle: AppHandle, patch: Value) -> Res<Value> {
    off_thread(move || {
        change_settings(&handle, |s| {
            let mut tree = serde_json::to_value(&*s).unwrap_or_default();
            overlay(&mut tree, &patch);
            *s = Settings::from_value(&tree);
        });
        boot(handle.state())
    })
    .await
}

fn overlay(base: &mut Value, patch: &Value) {
    match (base, patch) {
        (Value::Object(b), Value::Object(p)) => p.iter().for_each(|(k, v)| overlay(b.entry(k.clone()).or_insert(Value::Null), v)),
        (b, p) => *b = p.clone(),
    }
}

#[tauri::command]
async fn translate(handle: AppHandle, text: String, target: String) -> Res<Value> {
    off_thread(move || {
        let out = handle.state::<App>().controller.translate_text(&text, &target)?;
        Ok(json!({"text": out.text, "provider": out.provider.label(), "seconds": out.seconds, "cached": out.cached}))
    })
    .await?
}

#[tauri::command]
async fn providers(handle: AppHandle) -> Res<Value> {
    off_thread(move || {
        let app = handle.state::<App>();
        let s = app.store.get();
        let list: Vec<Value> = ALL
            .iter()
            .map(|p| {
                let has_key = p.secret_name().is_some_and(|n| secrets::get(n).is_some());
                json!({"id": p.id(), "label": p.label(), "configured": p.is_configured(&s), "offsite": p.is_offsite(),
                       "needsKey": p.secret_name().is_some(), "hasKey": has_key, "model": p.model(&s)})
            })
            .collect();
        json!({"list": list, "inUse": app.service.active().id(), "modelsDir": paths::models_dir()})
    })
    .await
}

fn provider(id: &str) -> Res<Provider> {
    Provider::from_id(id).ok_or_else(|| format!("? {id}"))
}

#[tauri::command]
async fn list_models(handle: AppHandle, id: String) -> Res<Vec<String>> {
    let p = provider(&id)?;
    off_thread(move || p.list_models(&handle.state::<App>().store.get()).map_err(|e| e.message)).await?
}

#[tauri::command]
async fn test_provider(handle: AppHandle, id: String) -> Res<String> {
    let p = provider(&id)?;
    off_thread(move || p.test(&handle.state::<App>().store.get()).map_err(|e| e.message)).await?
}

#[tauri::command]
fn set_key(id: String, value: String) -> Res<()> {
    let name = provider(&id)?.secret_name().ok_or("?")?;
    debug_assert!(secrets::KNOWN.contains(&name));
    secrets::set(name, value.trim())
}

#[tauri::command]
fn whisper_models() -> Vec<models::Entry> {
    models::list()
}

fn model_progress(handle: &AppHandle, done: u64, total: u64) {
    let _ = handle.emit_to("main", "model-progress", json!({"done": done, "total": total}));
}

#[tauri::command]
async fn whisper_download(handle: AppHandle, file: String) -> Res<()> {
    off_thread(move || models::download(&file, |done, total| model_progress(&handle, done, total))).await?
}

#[tauri::command]
fn download_cancel() {
    crate::download::cancel();
}

#[tauri::command]
async fn whisper_delete(file: String) -> Res<()> {
    off_thread(move || models::delete(&file)).await?
}

#[tauri::command]
async fn llm_models() -> Res<Vec<crate::llm_models::Entry>> {
    off_thread(crate::llm_models::list).await
}

#[tauri::command]
async fn llm_add(handle: AppHandle, file: String) -> Res<()> {
    off_thread(move || crate::llm_models::add(&file, |done, total| model_progress(&handle, done, total))).await?
}

#[tauri::command]
async fn llm_boost(handle: AppHandle, file: String) -> Res<()> {
    off_thread(move || crate::llm_models::boost(&file, |done, total| model_progress(&handle, done, total))).await?
}

#[tauri::command]
async fn llm_delete(file: String) -> Res<()> {
    off_thread(move || crate::llm_models::delete(&file)).await?
}

#[tauri::command]
async fn microphones() -> Res<Vec<String>> {
    off_thread(dictation::microphones).await
}

#[tauri::command]
fn voice_commands(lang: String) -> Value {
    json!(dictation::commands::examples(&lang))
}

#[tauri::command]
fn history_list(app: State<App>) -> Vec<Entry> {
    app.history.entries()
}

#[tauri::command]
fn history_clear(app: State<App>) -> Res<()> {
    app.history.clear().map_err(|e| e.to_string())
}

#[tauri::command]
fn context_clear(app: State<App>) {
    app.service.clear();
}

#[tauri::command]
async fn ocr_languages() -> Res<Vec<String>> {
    off_thread(ocr::installed_languages).await
}

#[tauri::command]
fn open_dir(which: String) -> Res<()> {
    let dir = match which.as_str() {
        "models" => paths::models_dir(),
        "whisper" => paths::whisper_dir(),
        _ => paths::data_dir(),
    };
    std::process::Command::new("explorer.exe").arg(dir).spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[tauri::command]
fn copy_text(text: String) -> Res<()> {
    clipboard::write_text(&text, false)
}

#[tauri::command]
fn perform(handle: AppHandle, action: String) {
    crate::perform(&handle, &action);
}

/// Yeni kısayol tuşlanırken mevcut kısayollar tetiklenmesin.
#[tauri::command]
fn pause_hotkeys(handle: AppHandle, paused: bool) {
    let app = handle.state::<App>();
    if paused { app.hotkeys.stop() } else { app.apply_hotkeys(&handle) }
}

#[tauri::command]
fn dictation_command(app: State<App>, name: String) {
    let c = match name.as_str() {
        "delete" => Command::DeleteSentence,
        "undo" => Command::Undo,
        "send" => Command::Send,
        "copy" => Command::Copy,
        _ => return app.dictation.toggle(),
    };
    app.dictation.command(c);
}

#[tauri::command]
fn pick_language(handle: AppHandle, code: String) {
    let code = languages::normalize(&code);
    change_settings(&handle, |s| {
        s.languages.alt_b_target = code.clone();
        let recent = &mut s.languages.recent_targets;
        recent.retain(|c| *c != code);
        recent.insert(0, code);
        recent.truncate(8);
    });
    windows_ui::hide(&handle, "picker");
}

#[tauri::command]
fn snip_done(handle: AppHandle, window: WebviewWindow, x: f64, y: f64, w: f64, h: f64) {
    let mut shots = windows_ui::end_snip(&handle);
    let crop = shots.remove(window.label()).and_then(|(_, img)| img.crop(x as u32, y as u32, w as u32, h as u32));
    let at = crate::win::window::cursor();
    if let Some(image) = crop {
        let c = handle.state::<App>().controller.clone();
        std::thread::spawn(move || {
            crate::win::field::init_com();
            c.ocr(image, at);
        });
    }
}

#[tauri::command]
async fn ocr_reader(handle: AppHandle) -> Res<crate::llm_models::Eyes> {
    off_thread(move || {
        let s = handle.state::<App>().store.get();
        crate::llm_models::eyes(crate::providers::reader_model(&s).map(|(m, _)| m), &s.providers.translateai.model)
    })
    .await
}

#[tauri::command]
async fn ocr_reader_add(handle: AppHandle, file: String) -> Res<()> {
    off_thread(move || crate::llm_models::add_eyes(&file, |done, total| model_progress(&handle, done, total))).await?
}

#[tauri::command]
fn snip_cancel(handle: AppHandle) {
    windows_ui::end_snip(&handle);
}

/// Pencerenin gösterilecek son içeriği.
#[tauri::command]
fn payload(window: WebviewWindow, data: State<Payloads>) -> Option<Value> {
    let mut value = data.get(window.label())?;
    // Panel ilk kez açılırken yüklenmeden önce gönderilen son durum da kaybolmasın.
    if let (Some(o), Some(view)) = (value.as_object_mut(), data.get("hud-view").filter(|_| window.label() == "hud")) {
        o.insert("view".into(), view);
    }
    Some(value)
}

#[tauri::command]
fn fit(window: WebviewWindow, height: f64) {
    windows_ui::fit(&window, height);
}

#[tauri::command]
fn window_do(window: WebviewWindow, action: String) {
    let _ = match action.as_str() {
        "show" => window.show().and_then(|_| window.set_focus()),
        "minimize" => window.minimize(),
        "maximize" if window.is_maximized().unwrap_or(false) => window.unmaximize(),
        "maximize" => window.maximize(),
        "close" => window.close(),
        _ => {
            windows_ui::hide(window.app_handle(), window.label());
            Ok(())
        }
    };
}

/// Fare imleci pencerenin üzerinde mi? (Odak almayan pencerelerde otomatik kapanmayı bekletir.)
#[tauri::command]
fn hovered(window: WebviewWindow) -> bool {
    let (x, y) = window::cursor();
    let (Ok(p), Ok(s)) = (window.outer_position(), window.outer_size()) else { return false };
    (p.x..p.x + s.width as i32).contains(&x) && (p.y..p.y + s.height as i32).contains(&y)
}

pub fn handler() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        boot, save, translate, providers, list_models, test_provider, set_key, whisper_models, whisper_download, download_cancel, llm_models, llm_add, llm_boost, llm_delete,
        whisper_delete, microphones, voice_commands, history_list, history_clear, context_clear, ocr_languages, ocr_reader, ocr_reader_add, open_dir, copy_text,
        perform, pause_hotkeys, dictation_command, pick_language, snip_done, snip_cancel, payload, fit, window_do, hovered,
        #[cfg(private)]
        crate::private::private_call
    ]
}
