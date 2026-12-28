//! Windows genelinde kısayollar. `RegisterHotKey` iş parçacığına bağlı olduğundan kendi mesaj döngüsü vardır.

use std::collections::HashMap;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use windows::Win32::Foundation::{ERROR_HOTKEY_ALREADY_REGISTERED, LPARAM, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n::{t, tf};

const NAMED: [(&str, u32); 22] = [
    ("Space", 0x20), ("Enter", 0x0D), ("Return", 0x0D), ("Tab", 0x09), ("Esc", 0x1B), ("Escape", 0x1B), ("Backspace", 0x08),
    ("Delete", 0x2E), ("Del", 0x2E), ("Insert", 0x2D), ("Ins", 0x2D), ("Home", 0x24), ("End", 0x23), ("PageUp", 0x21),
    ("PgUp", 0x21), ("PageDown", 0x22), ("PgDn", 0x22), ("Left", 0x25), ("Up", 0x26), ("Right", 0x27), ("Down", 0x28), ("Pause", 0x13),
];

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Hotkey {
    pub modifiers: u32,
    pub vk: u32,
}

/// `"Ctrl+Shift+F5"` → değiştiriciler + sanal tuş.
pub fn parse(text: &str) -> Result<Hotkey, String> {
    if text.trim().is_empty() {
        return Err(t("e_hk_empty"));
    }
    let invalid = || tf("e_hk_invalid", &[("key", text)]);
    let (mut modifiers, mut vk) = (0, None);
    for token in text.split('+').map(str::trim) {
        let low = token.to_lowercase();
        let m = match low.as_str() {
            "alt" => MOD_ALT.0,
            "ctrl" | "control" | "strg" => MOD_CONTROL.0,
            "shift" => MOD_SHIFT.0,
            "win" | "meta" | "super" => MOD_WIN.0,
            _ => 0,
        };
        if m != 0 {
            modifiers |= m;
            continue;
        }
        let mut chars = token.chars();
        let code = match (chars.next(), chars.next()) {
            (Some(c), None) if c.is_ascii_alphanumeric() => c.to_ascii_uppercase() as u32,
            _ => match low.strip_prefix('f').and_then(|n| n.parse::<u32>().ok()) {
                Some(n @ 1..=24) => 0x6F + n,
                _ => NAMED.iter().find(|(n, _)| n.eq_ignore_ascii_case(token)).ok_or_else(invalid)?.1,
            },
        };
        if vk.replace(code).is_some() {
            return Err(invalid());
        }
    }
    match vk {
        None => Err(invalid()),
        Some(_) if modifiers == 0 => Err(t("e_hk_mod")),
        Some(vk) => Ok(Hotkey { modifiers, vk }),
    }
}

pub type Status = HashMap<String, Option<String>>;

pub struct Manager {
    on_press: Arc<dyn Fn(&str) + Send + Sync>,
    thread: Mutex<Option<(u32, JoinHandle<()>)>>,
}

impl Manager {
    pub fn new(on_press: impl Fn(&str) + Send + Sync + 'static) -> Self {
        Manager { on_press: Arc::new(on_press), thread: Mutex::new(None) }
    }

    pub fn stop(&self) {
        if let Some((tid, handle)) = self.thread.lock().unwrap_or_else(|e| e.into_inner()).take() {
            let _ = unsafe { PostThreadMessageW(tid, WM_QUIT, WPARAM(0), LPARAM(0)) };
            let _ = handle.join();
        }
    }

    /// Ad → `None` (kayıtlı) ya da hata iletisi.
    pub fn apply(&self, bindings: &[(&'static str, &str)], enabled: bool) -> Status {
        self.stop();
        let mut status: Status = bindings.iter().map(|(n, _)| (n.to_string(), None)).collect();
        if !enabled {
            return status;
        }
        let mut seen: HashMap<Hotkey, &str> = HashMap::new();
        let mut valid = Vec::new();
        for (name, text) in bindings {
            match parse(text) {
                Err(e) => {
                    status.insert(name.to_string(), Some(e));
                }
                Ok(hk) if seen.contains_key(&hk) => {
                    status.insert(name.to_string(), Some(tf("e_hk_dup", &[("key", text)])));
                }
                Ok(hk) => {
                    seen.insert(hk, name);
                    valid.push((*name, text.to_string(), hk));
                }
            }
        }
        if valid.is_empty() {
            return status;
        }
        let (tx, rx) = mpsc::channel();
        let on_press = self.on_press.clone();
        let handle = std::thread::spawn(move || message_loop(valid, tx, on_press));
        if let Ok((tid, failures)) = rx.recv() {
            for (name, msg) in failures {
                status.insert(name.to_string(), Some(msg));
            }
            *self.thread.lock().unwrap_or_else(|e| e.into_inner()) = Some((tid, handle));
        }
        status
    }
}

type Ready = (u32, Vec<(&'static str, String)>);

fn message_loop(keys: Vec<(&'static str, String, Hotkey)>, ready: mpsc::Sender<Ready>, on_press: Arc<dyn Fn(&str) + Send + Sync>) {
    unsafe {
        let mut msg = MSG::default();
        let _ = PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE); // mesaj kuyruğunu oluşturur
        let mut failures = Vec::new();
        let mut registered = HashMap::new();
        for (i, (name, text, hk)) in keys.into_iter().enumerate() {
            let id = i as i32 + 1;
            match RegisterHotKey(None, id, HOT_KEY_MODIFIERS(hk.modifiers) | MOD_NOREPEAT, hk.vk) {
                Ok(()) => {
                    registered.insert(id, name);
                }
                Err(e) if e.code() == ERROR_HOTKEY_ALREADY_REGISTERED.to_hresult() => failures.push((name, tf("e_hk_used", &[("key", &text)]))),
                Err(_) => failures.push((name, tf("e_hk_invalid", &[("key", &text)]))),
            }
        }
        let _ = ready.send((GetCurrentThreadId(), failures));
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            if msg.message == WM_HOTKEY {
                if let Some(name) = registered.get(&(msg.wParam.0 as i32)) {
                    on_press(name);
                }
            }
        }
        for id in registered.keys() {
            let _ = UnregisterHotKey(None, *id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_combinations() {
        assert_eq!(parse("Alt+B").unwrap(), Hotkey { modifiers: MOD_ALT.0, vk: 0x42 });
        assert_eq!(parse("ctrl + shift+f12").unwrap(), Hotkey { modifiers: MOD_CONTROL.0 | MOD_SHIFT.0, vk: 0x7B });
        assert_eq!(parse("Win+PageUp").unwrap().vk, 0x21);
        for bad in ["", "B", "Alt", "Alt+B+C", "Alt+ş", "Alt+F25", "Alt++"] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn reports_duplicates_and_conflicts() {
        let m = Manager::new(|_| {});
        let s = m.apply(&[("a", "Ctrl+Alt+Shift+F23"), ("b", "Alt+Shift+Ctrl+F23")], true);
        assert!(s["a"].is_none() && s["b"].is_some());
        let other = Manager::new(|_| {}).apply(&[("a", "Ctrl+Alt+Shift+F23")], true);
        assert!(other["a"].is_some());
        m.stop();
    }
}
