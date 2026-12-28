//! Seçili metni kayıpsız alma ve çeviriyi yalnızca o seçimin yerine yazma.
//!
//! Seçim yoksa alan ASLA topluca seçilip silinmez. Pano her durumda (hata dahil) eski hâline döner.

use std::time::{Duration, Instant};

use crate::i18n::t;
use crate::win::{clipboard, input};
use crate::{info, warn};

/// Seçim yokken Ctrl+C ile geçerli satırı kopyalayan düzenleyiciler.
const LINE_COPY: [&str; 8] = [
    "code.exe", "cursor.exe", "devenv.exe", "sublime_text.exe", "idea64.exe", "pycharm64.exe", "rider64.exe", "webstorm64.exe",
];

pub struct Selection {
    pub text: String,
    target: input::Target,
}

/// Kapsamdan çıkarken panoyu eski hâline getirir.
struct Restore(Option<clipboard::Snapshot>);

impl Drop for Restore {
    fn drop(&mut self) {
        if let Some(s) = self.0.take() {
            clipboard::restore(s);
        }
    }
}

pub fn capture() -> Result<Selection, String> {
    input::suppress_menu();
    let target = input::foreground().ok_or_else(|| t("e_no_window"))?;
    if let Some(reason) = target.unsupported() {
        return Err(reason);
    }
    if !input::wait_modifiers_released(Duration::from_millis(1500)) {
        return Err(t("e_release_keys"));
    }
    input::suppress_menu();

    let text = {
        let _restore = Restore(Some(clipboard::snapshot()?));
        // Pano sıra numarası nöbetçiden sonra değişirse gelen metin seçimdir.
        let sentinel = format!("\u{2060}TRAI-{}\u{2060}", clipboard::sequence());
        clipboard::write_text(&sentinel, true)?;
        let seq = clipboard::sequence();
        input::copy()?;
        let started = Instant::now();
        let mut retried = false;
        loop {
            std::thread::sleep(Duration::from_millis(20));
            if clipboard::sequence() != seq {
                if let Some(got) = clipboard::read_text().filter(|g| !g.is_empty() && *g != sentinel) {
                    break got;
                }
            } else if !retried && started.elapsed() > Duration::from_millis(250) {
                retried = true;
                let _ = input::copy();
            }
            if started.elapsed() > Duration::from_secs(1) {
                break String::new();
            }
        }
    };

    let whole_line = LINE_COPY.contains(&target.process.as_str()) && text.ends_with(['\n', '\r']) && !text.trim().contains('\n');
    if text.trim().is_empty() || whole_line {
        return Err(t("e_no_selection"));
    }
    if input::foreground().is_none_or(|now| now.hwnd != target.hwnd) {
        return Err(t("e_focus_changed"));
    }
    info!("seçim alındı len={} app={}", text.len(), target.process);
    Ok(Selection { text, target })
}

/// Özgün metin CRLF kullanıyorsa çeviri de CRLF kullanır.
fn match_newlines(original: &str, translated: &str) -> String {
    let lf = translated.replace("\r\n", "\n").replace('\r', "\n");
    if original.contains("\r\n") { lf.replace('\n', "\r\n") } else { lf }
}

impl Selection {
    fn verify(&self) -> Result<(), String> {
        let now = input::foreground();
        match now {
            Some(n) if n.hwnd == self.target.hwnd && n.focus == self.target.focus => {
                let moved = self.target.caret.is_some() && n.caret != self.target.caret;
                if moved { Err(t("e_caret_changed")) } else { Ok(()) }
            }
            _ => Err(t("e_focus_changed")),
        }
    }

    pub fn replace(&self, translated: &str) -> Result<(), String> {
        self.verify()?;
        if !input::wait_modifiers_released(Duration::from_millis(1500)) {
            return Err(t("e_release_keys"));
        }
        let text = match_newlines(&self.text, translated);
        let _restore = Restore(Some(clipboard::snapshot()?));
        clipboard::write_text(&text, true)?;
        self.verify()?; // yazma ile yapıştırma arasında son denetim
        if let Err(e) = input::paste() {
            warn!("yapıştırma engellendi");
            return Err(e);
        }
        // Hedef uygulama panoyu eşzamansız okuyabilir.
        std::thread::sleep(Duration::from_millis(450));
        info!("metin değiştirildi len={}", text.len());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newline_style_follows_original() {
        assert_eq!(match_newlines("a\r\nb", "x\ny"), "x\r\ny");
        assert_eq!(match_newlines("a\nb", "x\r\ny"), "x\ny");
    }
}
