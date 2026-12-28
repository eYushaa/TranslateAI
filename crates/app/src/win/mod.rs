//! Win32 katmanı.
pub mod autostart;
pub mod clipboard;
pub mod field;
pub mod hook;
pub mod hotkeys;
pub mod input;
pub mod ocr;
pub mod screen;
pub mod secrets;
pub mod window;

/// Rust metnini sıfırla biten UTF-16'ya çevirir.
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
