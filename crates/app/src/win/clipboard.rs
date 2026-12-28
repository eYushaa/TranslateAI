//! Pano: içeriği yedekler, geçici metin yazar ve eski içeriği geri yükler.
//!
//! HGLOBAL tabanlı biçimler ham bayt olarak saklanır. GDI tutamaçları ve OLE nesneleri kopyalanamaz (Windows
//! CF_BITMAP'i zaten CF_DIB'den üretir). Geçici metin yazılırken "geçmişe ekleme / buluta yükleme" dışlama
//! biçimleri eklenir; böylece Win+V geçmişinde ara metinler birikmez.

use std::time::Duration;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL};
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE};

use crate::i18n::t;
use crate::warn;

const CF_BITMAP: u32 = 2;
const CF_METAFILEPICT: u32 = 3;
const CF_PALETTE: u32 = 9;
const CF_UNICODETEXT: u32 = 13;
const CF_ENHMETAFILE: u32 = 14;
const MAX_SNAPSHOT: usize = 64 * 1024 * 1024;
const OLE_NAMES: [&str; 6] =
    ["DataObject", "Embed Source", "Link Source", "Embedded Object", "Object Descriptor", "Link Source Descriptor"];

#[derive(Default)]
pub struct Snapshot(Vec<(u32, Vec<u8>)>);

struct Open;

impl Open {
    fn new() -> Result<Self, String> {
        for _ in 0..25 {
            if unsafe { OpenClipboard(None) }.is_ok() {
                return Ok(Open);
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        Err(t("e_clipboard_busy"))
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        let _ = unsafe { CloseClipboard() };
    }
}

pub fn sequence() -> u32 {
    unsafe { GetClipboardSequenceNumber() }
}

fn is_copyable(fmt: u32) -> bool {
    if matches!(fmt, CF_BITMAP | CF_METAFILEPICT | CF_PALETTE | CF_ENHMETAFILE) || (0x80..=0x8E).contains(&fmt) || (0x300..=0x3FF).contains(&fmt) {
        return false;
    }
    if fmt >= 0xC000 {
        let mut buf = [0u16; 128];
        let n = unsafe { GetClipboardFormatNameW(fmt, &mut buf) }.max(0) as usize;
        return !OLE_NAMES.contains(&String::from_utf16_lossy(&buf[..n]).as_str());
    }
    true
}

unsafe fn read_format(fmt: u32) -> Option<Vec<u8>> {
    let h = HGLOBAL(GetClipboardData(fmt).ok()?.0);
    let size = GlobalSize(h);
    let ptr = GlobalLock(h) as *const u8;
    if ptr.is_null() || size == 0 {
        return None;
    }
    let data = std::slice::from_raw_parts(ptr, size).to_vec();
    let _ = GlobalUnlock(h);
    Some(data)
}

fn set_format(fmt: u32, data: &[u8]) -> bool {
    unsafe {
        let Ok(h) = GlobalAlloc(GMEM_MOVEABLE, data.len().max(1)) else { return false };
        let ptr = GlobalLock(h) as *mut u8;
        if !ptr.is_null() {
            std::ptr::copy_nonoverlapping(data.as_ptr(), ptr, data.len());
            let _ = GlobalUnlock(h);
            if SetClipboardData(fmt, Some(HANDLE(h.0))).is_ok() {
                return true; // sahiplik sisteme geçti
            }
        }
        let _ = GlobalFree(Some(h));
        false
    }
}

pub fn snapshot() -> Result<Snapshot, String> {
    let _open = Open::new()?;
    let mut items = Vec::new();
    let mut total = 0;
    let mut fmt = 0;
    loop {
        fmt = unsafe { EnumClipboardFormats(fmt) };
        if fmt == 0 {
            break;
        }
        if !is_copyable(fmt) {
            continue;
        }
        if let Some(data) = unsafe { read_format(fmt) } {
            total += data.len();
            if total > MAX_SNAPSHOT {
                warn!("pano yedeği kısmi: içerik çok büyük");
                break;
            }
            items.push((fmt, data));
        }
    }
    Ok(Snapshot(items))
}

pub fn restore(snap: Snapshot) {
    let Ok(_open) = Open::new() else {
        warn!("pano geri yüklenemedi: meşgul");
        return;
    };
    let _ = unsafe { EmptyClipboard() };
    for (fmt, data) in snap.0 {
        if !set_format(fmt, &data) {
            warn!("pano biçimi geri yüklenemedi: {fmt}");
        }
    }
}

pub fn read_text() -> Option<String> {
    let _open = Open::new().ok()?;
    let data = unsafe { read_format(CF_UNICODETEXT) }?;
    let units: Vec<u16> = data.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).take_while(|c| *c != 0).collect();
    Some(String::from_utf16_lossy(&units))
}

/// `transient`: geçici ara metin; pano geçmişine ve buluta alınmaz.
pub fn write_text(text: &str, transient: bool) -> Result<(), String> {
    let data: Vec<u8> = super::wide(text).iter().flat_map(|c| c.to_le_bytes()).collect();
    let _open = Open::new()?;
    let _ = unsafe { EmptyClipboard() };
    if !set_format(CF_UNICODETEXT, &data) {
        return Err(t("e_clipboard_busy"));
    }
    if transient {
        let names: [PCWSTR; 3] =
            [w!("ExcludeClipboardContentFromMonitorProcessing"), w!("CanIncludeInClipboardHistory"), w!("CanUploadToCloudClipboard")];
        for name in names {
            let id = unsafe { RegisterClipboardFormatW(name) };
            if id != 0 {
                set_format(id, &0u32.to_le_bytes());
            }
        }
    }
    Ok(())
}
