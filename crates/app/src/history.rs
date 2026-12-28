//! Çeviri geçmişi. Varsayılan KAPALI; açıksa yalnızca bu bilgisayardaki `history.jsonl` dosyasına yazılır.

use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

const MAX_ENTRIES: usize = 500;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Entry {
    pub t: i64,
    pub src: String,
    pub dst: String,
    pub target: String,
    pub provider: String,
}

pub struct History {
    path: PathBuf,
    lock: Mutex<()>,
}

impl History {
    pub fn new(path: PathBuf) -> Self {
        History { path, lock: Mutex::new(()) }
    }

    fn read(&self) -> Vec<Entry> {
        let text = std::fs::read_to_string(&self.path).unwrap_or_default();
        text.lines().filter_map(|l| serde_json::from_str(l).ok()).collect()
    }

    pub fn add(&self, src: &str, dst: &str, target: &str, provider: &str) -> std::io::Result<()> {
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let entry = Entry { t: chrono::Utc::now().timestamp(), src: src.into(), dst: dst.into(), target: target.into(), provider: provider.into() };
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&self.path)?;
        writeln!(f, "{}", serde_json::to_string(&entry)?)?;
        drop(f);
        let all = self.read();
        if all.len() > MAX_ENTRIES + 50 {
            let mut out = String::new();
            for e in &all[all.len() - MAX_ENTRIES..] {
                out.push_str(&serde_json::to_string(e)?);
                out.push('\n');
            }
            std::fs::write(&self.path, out)?;
        }
        Ok(())
    }

    /// En yeni önce.
    pub fn entries(&self) -> Vec<Entry> {
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut v = self.read();
        v.reverse();
        v.truncate(MAX_ENTRIES);
        v
    }

    pub fn clear(&self) -> std::io::Result<()> {
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        match std::fs::remove_file(&self.path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_newest_first_and_trims() {
        let dir = tempfile::tempdir().unwrap();
        let h = History::new(dir.path().join("h.jsonl"));
        for i in 0..560 {
            h.add(&format!("s{i}"), "d", "en", "google").unwrap();
        }
        let e = h.entries();
        assert_eq!(e[0].src, "s559");
        assert!(e.len() <= MAX_ENTRIES);
        h.clear().unwrap();
        assert!(h.entries().is_empty());
        h.clear().unwrap();
    }
}
