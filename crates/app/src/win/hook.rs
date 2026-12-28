//! Dikte sırasında kullanıcının klavye/fare kullanıp kullanmadığını izler.
//!
//! Yalnızca dikte açıkken kurulur. Hangi tuşa basıldığı KAYDEDİLMEZ; sadece "kullanıcı bir şey yaptı" sayacı artar.
//! Böylece uygulama, kullanıcının elle değiştirdiği metni kendi metni sanıp silmez.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::thread::JoinHandle;

use windows::Win32::Foundation::{LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use super::input::INJECT_TAG;

static ACTIVITY: AtomicU64 = AtomicU64::new(0);

pub fn activity() -> u64 {
    ACTIVITY.load(Ordering::Acquire)
}

unsafe extern "system" fn on_key(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code >= 0 && matches!(w.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN) {
        let k = &*(l.0 as *const KBDLLHOOKSTRUCT);
        let vk = VIRTUAL_KEY(k.vkCode as u16);
        let modifier = matches!(
            vk,
            VK_LSHIFT | VK_RSHIFT | VK_LCONTROL | VK_RCONTROL | VK_LMENU | VK_RMENU | VK_LWIN | VK_RWIN | VK_CAPITAL | VK_SHIFT | VK_CONTROL | VK_MENU
        );
        // Alt+… birleşimleri kısayoldur (ör. dikteyi kapatan Alt+D), metni değiştirmez.
        let alt = k.flags.0 & LLKHF_ALTDOWN.0 != 0;
        if k.dwExtraInfo != INJECT_TAG && !modifier && !alt {
            ACTIVITY.fetch_add(1, Ordering::Release);
        }
    }
    CallNextHookEx(None, code, w, l)
}

unsafe extern "system" fn on_mouse(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code >= 0 && matches!(w.0 as u32, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN) {
        let m = &*(l.0 as *const MSLLHOOKSTRUCT);
        if !over_our_window(m.pt) {
            ACTIVITY.fetch_add(1, Ordering::Release);
        }
    }
    CallNextHookEx(None, code, w, l)
}

unsafe fn over_our_window(pt: POINT) -> bool {
    let mut pid = 0;
    GetWindowThreadProcessId(GetAncestor(WindowFromPoint(pt), GA_ROOT), Some(&mut pid));
    pid == std::process::id()
}

pub struct Guard(Option<(u32, JoinHandle<()>)>);

impl Guard {
    pub fn install() -> Self {
        let (tx, rx) = mpsc::channel();
        let handle = std::thread::spawn(move || unsafe {
            let hooks: Vec<HHOOK> = [
                SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_key), None, 0),
                SetWindowsHookExW(WH_MOUSE_LL, Some(on_mouse), None, 0),
            ]
            .into_iter()
            .flatten()
            .collect();
            let mut msg = MSG::default();
            let _ = PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE);
            let _ = tx.send(GetCurrentThreadId());
            while GetMessageW(&mut msg, None, 0, 0).0 > 0 {}
            for h in hooks {
                let _ = UnhookWindowsHookEx(h);
            }
        });
        Guard(rx.recv().ok().map(|tid| (tid, handle)))
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        if let Some((tid, handle)) = self.0.take() {
            let _ = unsafe { PostThreadMessageW(tid, WM_QUIT, WPARAM(0), LPARAM(0)) };
            let _ = handle.join();
        }
    }
}
