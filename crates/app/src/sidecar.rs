//! Yerel motor süreçleri (Whisper / GGUF) ile iletişim.
//!
//! Aynı anda tek istek işlenir; `abort` ise süren isteği başka iş parçacığından kesebilir.

use std::io::BufReader;
use std::os::windows::process::CommandExt;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use serde::Serialize;
use translateai_proto::{read_frame, write_frame, Reply};

use crate::{info, warn};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, PartialEq)]
pub enum Failure {
    /// Motor dosyası yok ya da başlatılamadı.
    Missing,
    /// Süreç yanıt vermeden kapandı.
    Crashed,
    Timeout,
    Aborted,
    Overflow,
    Engine(String),
}

struct Conn {
    child: Child,
    rx: Receiver<Reply>,
}

impl Drop for Conn {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub struct Sidecar {
    exe: &'static str,
    /// Vulkan arka ucunun ayarları; süreç başlamadan verilmelidir.
    env: &'static [&'static str],
    conn: Mutex<Option<Conn>>,
    stdin: Mutex<Option<ChildStdin>>,
    last_id: AtomicU64,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Sidecar {
    pub const fn new(exe: &'static str, env: &'static [&'static str]) -> Self {
        Sidecar { exe, env, conn: Mutex::new(None), stdin: Mutex::new(None), last_id: AtomicU64::new(0) }
    }

    pub fn available(&self) -> bool {
        crate::paths::exe_dir().join(self.exe).is_file()
    }

    pub fn next_id(&self) -> u64 {
        self.last_id.fetch_add(1, Ordering::Relaxed) + 1
    }

    /// Süreci kapatır; ekran kartı belleği boşalır.
    pub fn stop(&self) {
        *lock(&self.stdin) = None;
        *lock(&self.conn) = None;
    }

    /// Şimdiye kadar gönderilmiş işleri keser.
    pub fn abort<T: Serialize>(&self, make: impl FnOnce(u64) -> T) {
        let upto = self.last_id.load(Ordering::Relaxed);
        if let Some(w) = lock(&self.stdin).as_mut() {
            let _ = write_frame(w, &make(upto), &[]);
        }
    }

    fn spawn(&self) -> Result<Conn, Failure> {
        let path = crate::paths::exe_dir().join(self.exe);
        let mut child = Command::new(&path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .envs(self.env.iter().map(|name| (name, "1")))
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| {
                warn!("{} başlatılamadı: {e}", self.exe);
                Failure::Missing
            })?;
        let mut out = BufReader::new(child.stdout.take().expect("stdout yönlendirildi"));
        *lock(&self.stdin) = child.stdin.take();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            while let Ok((reply, _)) = read_frame::<Reply>(&mut out) {
                if tx.send(reply).is_err() {
                    break;
                }
            }
        });
        info!("{} başlatıldı", self.exe);
        Ok(Conn { child, rx })
    }

    /// `fresh`: süreç bu çağrıda (yeniden) başlatıldıysa `true` alır; çağıran modeli yeniden yüklemelidir.
    pub fn ensure(&self) -> Result<bool, Failure> {
        let mut conn = lock(&self.conn);
        if let Some(c) = conn.as_mut() {
            if matches!(c.child.try_wait(), Ok(None)) {
                return Ok(false);
            }
            warn!("{} beklenmedik biçimde kapanmış", self.exe);
        }
        *conn = None;
        *conn = Some(self.spawn()?);
        Ok(true)
    }

    pub fn request<T: Serialize>(&self, id: u64, req: &T, payload: &[u8], timeout: Duration) -> Result<Reply, Failure> {
        self.request_live(id, req, payload, timeout, &|_| {})
    }

    /// `live`: yanıt tamamlanana kadar o ana dek yazılmış metinle çağrılır.
    pub fn request_live<T: Serialize>(&self, id: u64, req: &T, payload: &[u8], timeout: Duration, live: &dyn Fn(&str)) -> Result<Reply, Failure> {
        let mut guard = lock(&self.conn);
        let conn = guard.as_mut().ok_or(Failure::Crashed)?;
        let sent = match lock(&self.stdin).as_mut() {
            Some(w) => write_frame(w, req, payload).is_ok(),
            None => false,
        };
        let failure = loop {
            if !sent {
                break Failure::Crashed;
            }
            match conn.rx.recv_timeout(timeout) {
                Ok(r) if r.id() != id => continue, // zaman aşımına uğramış eski bir işin yanıtı
                Ok(Reply::Partial { text, .. }) => live(&text),
                Ok(Reply::Error { overflow: true, .. }) => return Err(Failure::Overflow),
                Ok(Reply::Error { message, .. }) => return Err(Failure::Engine(message)),
                Ok(Reply::Aborted { .. }) => return Err(Failure::Aborted),
                Ok(r) => return Ok(r),
                Err(RecvTimeoutError::Timeout) => break Failure::Timeout,
                Err(RecvTimeoutError::Disconnected) => break Failure::Crashed,
            }
        };
        warn!("{} yanıt vermedi: {failure:?}", self.exe);
        *guard = None; // takılan/çöken süreç bir sonraki istekte temiz başlar
        Err(failure)
    }
}
