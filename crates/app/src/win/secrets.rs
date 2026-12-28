//! API anahtarları Windows Kimlik Bilgisi Yöneticisi'nde saklanır, ayar dosyasına yazılmaz.
//!
//! Python sürümünün (`keyring`) yazdığı kayıtlar ve DPAPI yedek dosyası da okunur.

use base64::Engine;
use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Foundation::{LocalFree, ERROR_NOT_FOUND, HLOCAL};
use windows::Win32::Security::Credentials::*;
use windows::Win32::Security::Cryptography::{CryptUnprotectData, CRYPT_INTEGER_BLOB};

use super::wide;
use crate::APP_NAME;

pub const KNOWN: [&str; 4] = ["gemini_api_key", "lmstudio_api_key", "local_llm_api_key", "google_cloud_api_key"];

/// (kullanıcı adı, gizli değer)
fn read(target: &str) -> Option<(String, String)> {
    unsafe {
        let mut cred = std::ptr::null_mut();
        CredReadW(PCWSTR(wide(target).as_ptr()), CRED_TYPE_GENERIC, None, &mut cred).ok()?;
        let c = &*cred;
        let blob = if c.CredentialBlob.is_null() { &[][..] } else { std::slice::from_raw_parts(c.CredentialBlob, c.CredentialBlobSize as usize) };
        let units: Vec<u16> = blob.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
        let user = c.UserName.to_string().unwrap_or_default();
        CredFree(cred.cast());
        Some((user, String::from_utf16_lossy(&units)))
    }
}

fn compound(name: &str) -> String {
    format!("{name}@{APP_NAME}")
}

fn read_dpapi(name: &str) -> Option<String> {
    let text = std::fs::read_to_string(crate::paths::data_dir().join("secrets.dpapi.json")).ok()?;
    let json: serde_json::Value = serde_json::from_str(&text).ok()?;
    let mut raw = base64::engine::general_purpose::STANDARD.decode(json.get(name)?.as_str()?).ok()?;
    unsafe {
        let input = CRYPT_INTEGER_BLOB { cbData: raw.len() as u32, pbData: raw.as_mut_ptr() };
        let mut out = CRYPT_INTEGER_BLOB::default();
        CryptUnprotectData(&input, None, None, None, None, 0, &mut out).ok()?;
        let value = String::from_utf8(std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec());
        let _ = LocalFree(Some(HLOCAL(out.pbData.cast())));
        value.ok()
    }
}

pub fn get(name: &str) -> Option<String> {
    let plain = read(APP_NAME).filter(|(user, _)| user == name);
    plain.or_else(|| read(&compound(name))).map(|(_, v)| v).or_else(|| read_dpapi(name)).filter(|v| !v.is_empty())
}

fn remove(target: &str) -> Result<(), String> {
    match unsafe { CredDeleteW(PCWSTR(wide(target).as_ptr()), CRED_TYPE_GENERIC, None) } {
        Err(e) if e.code() != ERROR_NOT_FOUND.to_hresult() => Err(e.message()),
        _ => Ok(()),
    }
}

/// Boş değer kaydı siler.
pub fn set(name: &str, value: &str) -> Result<(), String> {
    if read(APP_NAME).is_some_and(|(user, _)| user == name) {
        remove(APP_NAME)?;
    }
    if value.is_empty() {
        forget_dpapi(name);
        return remove(&compound(name));
    }
    let (mut target, mut user) = (wide(&compound(name)), wide(name));
    let mut blob: Vec<u8> = value.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let cred = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: PWSTR(target.as_mut_ptr()),
        UserName: PWSTR(user.as_mut_ptr()),
        CredentialBlobSize: blob.len() as u32,
        CredentialBlob: blob.as_mut_ptr(),
        Persist: CRED_PERSIST_ENTERPRISE,
        ..Default::default()
    };
    unsafe { CredWriteW(&cred, 0) }.map_err(|e| e.message())
}

/// Silinen anahtar eski DPAPI dosyasından geri gelmesin.
fn forget_dpapi(name: &str) {
    let path = crate::paths::data_dir().join("secrets.dpapi.json");
    let Some(mut json) = std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()) else { return };
    if json.as_object_mut().is_some_and(|o| o.remove(name).is_some()) {
        let _ = std::fs::write(&path, json.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let name = "test_key_translateai_rs";
        set(name, "ğizli-değer").unwrap();
        assert_eq!(get(name).as_deref(), Some("ğizli-değer"));
        set(name, "").unwrap();
        assert_eq!(get(name), None);
        set(name, "").unwrap(); // olmayan kaydı silmek hata değildir
    }
}
