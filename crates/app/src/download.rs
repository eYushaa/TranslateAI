//! Hugging Face'ten model indirme: sürümü sabit adres, SHA-256 doğrulaması ve iptal. Yalnızca kullanıcı isterse çalışır.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use sha2::{Digest, Sha256};

use crate::i18n::t;
use crate::{info, warn};

pub struct Remote {
    /// `sahip/depo/resolve/<sürüm>/dosya`
    pub path: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
}

impl Remote {
    pub fn file(&self) -> &'static str {
        self.path.rsplit('/').next().unwrap_or(self.path)
    }
}

static CANCEL: AtomicBool = AtomicBool::new(false);
static BUSY: AtomicBool = AtomicBool::new(false);

pub fn cancel() {
    CANCEL.store(true, Ordering::Relaxed);
}

/// Aynı anda tek model işi yapılır.
pub fn exclusive<T>(work: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    struct Release;
    impl Drop for Release {
        fn drop(&mut self) {
            BUSY.store(false, Ordering::Release);
        }
    }
    if BUSY.swap(true, Ordering::AcqRel) {
        return Err(t("e_download_busy"));
    }
    let _release = Release;
    CANCEL.store(false, Ordering::Relaxed);
    work()
}

pub fn failed(detail: impl std::fmt::Display) -> String {
    warn!("model eklenemedi: {detail}");
    t("e_download")
}

fn part_of(dest: &Path) -> PathBuf {
    let mut p = dest.as_os_str().to_owned();
    p.push(".part");
    p.into()
}

/// Dosyayı indirir, özetini doğrular ve ancak ondan sonra yerine koyar. İptalde ileti boştur.
pub fn fetch(remote: &Remote, dest: &Path, progress: &dyn Fn(u64)) -> Result<(), String> {
    let agent = crate::providers::download_agent();
    let mut resp = agent.get(format!("https://huggingface.co/{}", remote.path)).call().map_err(failed)?;
    store(remote, dest, resp.body_mut().with_config().limit(remote.bytes + 1).reader(), progress)
}

fn store(remote: &Remote, dest: &Path, body: impl Read, progress: &dyn Fn(u64)) -> Result<(), String> {
    let part = part_of(dest);
    if let Some(dir) = dest.parent() {
        std::fs::create_dir_all(dir).map_err(failed)?;
    }
    let result = copy_verified(remote, &part, body, progress).and_then(|()| std::fs::rename(&part, dest).map_err(failed));
    match &result {
        Ok(()) => info!("model eklendi {} bytes={}", remote.file(), remote.bytes),
        Err(_) => {
            let _ = std::fs::remove_file(&part);
        }
    }
    result
}

fn copy_verified(remote: &Remote, part: &Path, mut body: impl Read, progress: &dyn Fn(u64)) -> Result<(), String> {
    let mut out = std::fs::File::create(part).map_err(failed)?;
    let mut hash = Sha256::new();
    let mut buf = vec![0u8; 1 << 18];
    let (mut done, mut reported) = (0u64, 0u64);
    loop {
        if CANCEL.load(Ordering::Relaxed) {
            return Err(String::new());
        }
        let n = body.read(&mut buf).map_err(failed)?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n]).map_err(failed)?;
        hash.update(&buf[..n]);
        done += n as u64;
        if done - reported > 2_000_000 {
            reported = done;
            progress(done);
        }
    }
    out.sync_all().map_err(failed)?;
    let digest: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if digest != remote.sha256 {
        return Err(failed("özet uyuşmuyor"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const HELLO: Remote = Remote { path: "a/b/resolve/x/m.gguf", bytes: 5, sha256: "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824" };

    #[test]
    fn only_verified_files_are_kept() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("yeni").join(HELLO.file());
        assert!(store(&HELLO, &dest, &b"hellO"[..], &|_| ()).is_err());
        assert_eq!(std::fs::read_dir(dest.parent().unwrap()).unwrap().count(), 0);
        store(&HELLO, &dest, &b"hello"[..], &|_| ()).unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), b"hello");
        assert_eq!(std::fs::read_dir(dest.parent().unwrap()).unwrap().count(), 1);
    }
}
