//! Windows ile birlikte başlatma (HKCU\…\Run). Yönetici izni gerektirmez.

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::ERROR_FILE_NOT_FOUND;
use windows::Win32::System::Registry::*;

const RUN: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const NAME: PCWSTR = w!("TranslateAI");

pub fn set_enabled(enabled: bool) -> Result<(), String> {
    let result = unsafe {
        if enabled {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let data = super::wide(&format!("\"{}\" --background", exe.display()));
            RegSetKeyValueW(HKEY_CURRENT_USER, RUN, NAME, REG_SZ.0, Some(data.as_ptr().cast()), (data.len() * 2) as u32)
        } else {
            match RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, NAME) {
                ERROR_FILE_NOT_FOUND => return Ok(()),
                r => r,
            }
        }
    };
    result.ok().map_err(|e| e.message())
}
