//! Klavye girişi (SendInput) ve ön plandaki pencere/odak bilgisi.

use std::time::{Duration, Instant};

use windows::core::PWSTR;
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, WPARAM};
use windows::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n::t;

/// Kendi gönderdiğimiz girişlerin işareti; dikte kancası bunları kullanıcı girişi saymaz.
pub const INJECT_TAG: usize = 0x5452_4149;

fn key(vk: VIRTUAL_KEY, scan: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: INJECT_TAG } },
    }
}

fn vk(vk: VIRTUAL_KEY, down: bool) -> INPUT {
    let scan = unsafe { MapVirtualKeyW(vk.0 as u32, MAPVK_VK_TO_VSC) } as u16;
    key(vk, scan, if down { KEYBD_EVENT_FLAGS(0) } else { KEYEVENTF_KEYUP })
}

fn send(events: &[INPUT]) -> Result<(), String> {
    let sent = unsafe { SendInput(events, size_of::<INPUT>() as i32) };
    if sent as usize == events.len() { Ok(()) } else { Err(t("e_input_blocked")) }
}

fn pause(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

/// Alt bırakıldığında hedef uygulamanın menü çubuğunu açıp seçimi bozmasını engeller.
pub fn suppress_menu() {
    let _ = send(&[vk(VK_CONTROL, true), vk(VK_CONTROL, false)]);
}

pub fn wait_modifiers_released(timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        let held = [VK_MENU, VK_SHIFT, VK_CONTROL, VK_LWIN, VK_RWIN].iter().any(|k| unsafe { GetAsyncKeyState(k.0 as i32) } < 0);
        if !held {
            return true;
        }
        pause(10);
    }
    false
}

fn chord(modifier: VIRTUAL_KEY, k: VIRTUAL_KEY) -> Result<(), String> {
    send(&[vk(modifier, true)])?;
    pause(15);
    let main = send(&[vk(k, true)]).and_then(|_| {
        pause(15);
        send(&[vk(k, false)])
    });
    pause(15);
    send(&[vk(modifier, false)])?; // değiştirici tuş hata olsa da basılı kalmamalı
    main
}

pub fn copy() -> Result<(), String> {
    chord(VK_CONTROL, VK_C)
}
pub fn paste() -> Result<(), String> {
    chord(VK_CONTROL, VK_V)
}
pub fn enter() -> Result<(), String> {
    send(&[vk(VK_RETURN, true), vk(VK_RETURN, false)])
}
pub fn ctrl_enter() -> Result<(), String> {
    chord(VK_CONTROL, VK_RETURN)
}
/// Mesaj kutularında göndermeden yeni satır açar.
pub fn shift_enter() -> Result<(), String> {
    chord(VK_SHIFT, VK_RETURN)
}

/// Tuşların hedefe gönderilme hızı.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pace {
    /// 32 tuşluk gruplar hâlinde.
    Fast,
    /// Tek tek. Bazı yeni Windows alanları harfi tuş kuyruktan çıkarken okur ve toplu gelen tuşların hepsini
    /// son harf sanır ("merhaba" → "aaaaaaa").
    Single,
}

fn send_paced(events: &[INPUT], pace: Pace) -> Result<(), String> {
    let (size, gap) = if pace == Pace::Fast { (64, 6) } else { (2, 12) };
    for (i, chunk) in events.chunks(size).enumerate() {
        if i > 0 {
            pause(gap);
        }
        send(chunk)?;
    }
    Ok(())
}

pub fn backspace(count: usize, pace: Pace) -> Result<(), String> {
    let events: Vec<_> = (0..count).flat_map(|_| [vk(VK_BACK, true), vk(VK_BACK, false)]).collect();
    send_paced(&events, pace)
}

/// Klavye düzeninden bağımsız olarak Unicode metin yazar. Satır sonu içermemelidir.
pub fn type_text(text: &str, pace: Pace) -> Result<(), String> {
    let events: Vec<_> = text
        .encode_utf16()
        .flat_map(|c| [key(VIRTUAL_KEY(0), c, KEYEVENTF_UNICODE), key(VIRTUAL_KEY(0), c, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP)])
        .collect();
    send_paced(&events, pace)
}

/// RichEdit alanları (Not Defteri, WordPad…): metin tuş olarak değil, tek parça hâlinde alana eklenir.
/// Bu iletilerin adres çevirisini Windows yapar; başka süreçteki alanlarda da geçerlidir.
pub struct RichEdit(HWND);

const EM_GETSEL: u32 = 0x00B0;
const EM_SETSEL: u32 = 0x00B1;
const EM_SCROLLCARET: u32 = 0x00B7;
const EM_REPLACESEL: u32 = 0x00C2;

impl RichEdit {
    fn message(&self, msg: u32, w: usize, l: isize) -> Option<()> {
        let done = unsafe { SendMessageTimeoutW(self.0, msg, WPARAM(w), LPARAM(l), SMTO_ABORTIFHUNG, 2000, None) };
        (done.0 != 0).then_some(())
    }

    fn selection(&self) -> Option<(u32, u32)> {
        let (mut from, mut to) = (u32::MAX, u32::MAX);
        self.message(EM_GETSEL, &mut from as *mut u32 as usize, &mut to as *mut u32 as isize)?;
        (from != u32::MAX && to != u32::MAX).then_some((from, to))
    }

    fn replace(&self, text: &str) -> Option<()> {
        let wide: Vec<u16> = text.replace('\n', "\r").encode_utf16().chain([0]).collect();
        self.message(EM_REPLACESEL, 1, wide.as_ptr() as isize)
    }

    /// İmlece ekler. Alan iletiyi uygulamadıysa `false`; çağıran tuşlarla yazar.
    pub fn insert(&self, text: &str) -> bool {
        let Some(before) = self.selection() else { return false };
        let _ = self.replace(text);
        let moved = self.selection().is_some_and(|now| now != before);
        let _ = self.message(EM_SCROLLCARET, 0, 0);
        moved
    }

    /// İmleçten önceki metni siler. Seçim varsa ya da yeterli metin yoksa dokunmaz.
    pub fn erase(&self, text: &str) -> bool {
        let units = text.encode_utf16().count() as u32;
        let Some((from, to)) = self.selection() else { return false };
        if from != to || from < units {
            return false;
        }
        let _ = self.message(EM_SETSEL, (from - units) as usize, to as isize);
        let _ = self.replace("");
        if self.selection() == Some((from - units, from - units)) {
            return true;
        }
        let _ = self.message(EM_SETSEL, to as usize, to as isize);
        false
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    pub hwnd: isize,
    pub focus: isize,
    pub pid: u32,
    pub process: String,
    pub class: String,
    /// (imleç penceresi, dikdörtgen) – yalnızca klasik imleçli uygulamalarda dolu.
    pub caret: Option<(isize, [i32; 4])>,
    password: bool,
}

fn class_name(hwnd: HWND) -> String {
    let mut buf = [0u16; 256];
    let n = unsafe { GetClassNameW(hwnd, &mut buf) }.max(0) as usize;
    String::from_utf16_lossy(&buf[..n])
}

fn process_name(pid: u32) -> String {
    unsafe {
        let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return String::new() };
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len).is_ok();
        let _ = CloseHandle(h);
        let path = String::from_utf16_lossy(&buf[..if ok { len as usize } else { 0 }]);
        path.rsplit('\\').next().unwrap_or("").to_lowercase()
    }
}

/// Belirlenemezse (erişim reddi) güvenli tarafta kalıp `true` döner.
fn is_elevated(process: HANDLE) -> bool {
    unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(process, TOKEN_QUERY, &mut token).is_err() {
            return true;
        }
        let mut info = TOKEN_ELEVATION::default();
        let mut len = 0;
        let ok = GetTokenInformation(token, TokenElevation, Some(&mut info as *mut _ as *mut _), size_of::<TOKEN_ELEVATION>() as u32, &mut len);
        let _ = CloseHandle(token);
        ok.is_err() || info.TokenIsElevated != 0
    }
}

fn elevated_above_us(pid: u32) -> bool {
    unsafe {
        if !is_elevated(GetCurrentProcess()) {
            return match OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
                Ok(h) => {
                    let e = is_elevated(h);
                    let _ = CloseHandle(h);
                    e
                }
                Err(_) => true,
            };
        }
    }
    false
}

pub fn foreground() -> Option<Target> {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_invalid() {
            return None;
        }
        let mut pid = 0;
        let tid = GetWindowThreadProcessId(hwnd, Some(&mut pid));
        let mut info = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
        let mut focus = hwnd;
        let mut caret = None;
        if GetGUIThreadInfo(tid, &mut info).is_ok() {
            if !info.hwndFocus.is_invalid() {
                focus = info.hwndFocus;
            }
            if !info.hwndCaret.is_invalid() {
                let r = info.rcCaret;
                caret = Some((info.hwndCaret.0 as isize, [r.left, r.top, r.right, r.bottom]));
            }
        }
        let password = class_name(focus).eq_ignore_ascii_case("edit") && GetWindowLongW(focus, GWL_STYLE) & ES_PASSWORD != 0;
        Some(Target {
            hwnd: hwnd.0 as isize,
            focus: focus.0 as isize,
            pid,
            process: process_name(pid),
            class: class_name(hwnd),
            caret,
            password,
        })
    }
}

impl Target {
    pub fn rich_edit(&self) -> Option<RichEdit> {
        let hwnd = HWND(self.focus as *mut _);
        class_name(hwnd).to_lowercase().contains("richedit").then_some(RichEdit(hwnd))
    }

    /// Yeni Windows arayüz bileşenleri (WinUI/XAML) ve RichEdit tuşları tek tek almalı.
    pub fn pace(&self) -> Pace {
        let class = class_name(HWND(self.focus as *mut _)).to_lowercase();
        let modern = ["richedit", "inputsite", "corewindow", "applicationframe", "desktopchildsitebridge"];
        if modern.iter().any(|m| class.contains(m)) { Pace::Single } else { Pace::Fast }
    }

    /// Güvenle çalışılamıyorsa kullanıcıya gösterilecek açıklama.
    pub fn unsupported(&self) -> Option<String> {
        // Konsollarda Ctrl+C kopyalamaz, çalışan programı keser.
        if matches!(self.class.as_str(), "ConsoleWindowClass" | "CASCADIA_HOSTING_WINDOW_CLASS" | "mintty" | "VirtualConsoleClass") {
            return Some(t("e_console"));
        }
        if self.password {
            return Some(t("e_password"));
        }
        elevated_above_us(self.pid).then(|| t("e_elevated"))
    }

    pub fn is_ours(&self) -> bool {
        self.pid == std::process::id()
    }

    /// Aynı pencere ve aynı alan hâlâ odakta mı?
    pub fn still_focused(&self) -> bool {
        foreground().is_some_and(|n| n.hwnd == self.hwnd && n.focus == self.focus)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Gerçek bir RichEdit penceresi gerekir: TRANSLATEAI_TEST_HWND=<tutamaç> cargo test -- --ignored rich_edit
    #[test]
    #[ignore]
    fn rich_edit_in_another_process() {
        let hwnd: isize = std::env::var("TRANSLATEAI_TEST_HWND").unwrap().trim().parse().unwrap();
        let field = RichEdit(HWND(hwnd as *mut _));
        let read = || {
            let mut buf = [0u16; 4000];
            let mut n = 0usize;
            unsafe { SendMessageTimeoutW(field.0, WM_GETTEXT, WPARAM(4000), LPARAM(buf.as_mut_ptr() as isize), SMTO_ABORTIFHUNG, 2000, Some(&mut n)) };
            String::from_utf16_lossy(&buf[..n]).replace("\r\n", "\n").replace('\r', "\n")
        };
        assert_eq!(read(), "önceki ");
        let samples = [
            ("أقوم الآن بالتكرار", " مرة أخرى. آمل ألا يظهر خطأ."),
            ("نعم، أقوم الآن بتكرار", " مرة أخرى."),
            ("אני בודק שוב", " עכשיו, מקווה שלא תהיה שגיאה."),
            ("Yarın İzmir'e gidiyoruz", ", ağır çığ düşmüş 👍🏽."),
            ("今、もう一度", "試しています。"),
            ("Satır", "\nyeni satır\n\nparagraf"),
        ];
        for (head, tail) in samples {
            assert!(field.insert(head) && field.insert(tail), "eklenemedi: {head}");
            assert_eq!(read(), format!("önceki {head}{tail}"));
            assert!(field.erase(tail), "silinemedi: {tail}");
            assert_eq!(read(), format!("önceki {head}"));
            assert!(field.insert(tail) && field.erase(&format!("{head}{tail}")));
            assert_eq!(read(), "önceki ");
        }
        let long = "أقوم بالتكرار مرة أخرى الآن. ".repeat(60);
        assert!(field.insert(&long));
        assert_eq!(read(), format!("önceki {long}"));
        assert!(field.erase(&long));
        assert!(!field.erase("önceki metinden uzun bir şey"), "alandakinden fazlası silinmemeli");
        assert_eq!(read(), "önceki ");
    }
}
