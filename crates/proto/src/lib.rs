//! Ana uygulama ile yerel motor süreçleri (Whisper / GGUF) arasındaki çerçeve protokolü.
//!
//! Çerçeve: `u32 json_uzunluğu (LE) | u32 yük_uzunluğu (LE) | json | yük`. Yük yalnızca ham ses (f32 LE, 16 kHz mono)
//! taşımak için kullanılır; diğer her şey JSON'dur.

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::io::{self, Read, Write};

/// Bozuk bir akışın gigabaytlarca bellek ayırtmasını önler.
const MAX_JSON: usize = 16 * 1024 * 1024;
const MAX_PAYLOAD: usize = 64 * 1024 * 1024;

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum AsrRequest {
    Load { id: u64, path: String, gpu: bool },
    Transcribe {
        id: u64,
        /// `None` → dil otomatik algılanır.
        lang: Option<String>,
        /// 1 → açgözlü (canlı taslak), >1 → ışın araması (cümle sonu).
        beam: i32,
        /// 0 → tam bağlam; kısa seslerde küçültmek kodlamayı hızlandırır.
        audio_ctx: i32,
        /// Önceki cümle: isim ve terim yazımını tutarlı kılar.
        prompt: String,
    },
    /// Kimliği en çok `upto` olan işleri keser (kimlikler artan sıradadır). Kendi yanıtı yoktur.
    Abort { upto: u64 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AsrSegment {
    pub t0_ms: i64,
    pub t1_ms: i64,
    pub text: String,
    pub no_speech: f32,
    /// Belirteçlerin ortalama olasılığı (0–1).
    pub confidence: f32,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum LlmRequest {
    /// `draft`: varsa hızlandırıcı (MTP) katmanı ya da modeli de kullanılsın.
    Load { id: u64, path: String, n_ctx: u32, gpu_layers: i32, draft: bool },
    /// `stream`: üretilen metin bittikçe değil, yazıldıkça da (`Reply::Partial`) gönderilir.
    Chat { id: u64, system: String, user: String, max_tokens: u32, stream: bool },
    /// Görüntüdeki yazıyı okur. Yük: `width * height` RGB piksel. `mmproj`: modelin görüntü dosyası.
    Read { id: u64, mmproj: String, width: u32, height: u32, prompt: String, max_tokens: u32 },
    Abort { upto: u64 },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Reply {
    Loaded { id: u64, device: String },
    Transcript { id: u64, lang: String, segments: Vec<AsrSegment>, ms: u64 },
    /// `tokens` belirteç `gen_ms` sürede üretildi; `ms` istemin okunmasını da içerir.
    Text { id: u64, text: String, truncated: bool, tokens: u32, gen_ms: u64, ms: u64 },
    /// Şu ana kadar üretilen metnin tamamı.
    Partial { id: u64, text: String },
    Aborted { id: u64 },
    /// `overflow`: girdi bağlam penceresine sığmadı; çağıran daha büyük bağlamla yeniden dener.
    Error { id: u64, message: String, overflow: bool },
}

impl Reply {
    pub fn id(&self) -> u64 {
        match self {
            Reply::Loaded { id, .. }
            | Reply::Transcript { id, .. }
            | Reply::Text { id, .. }
            | Reply::Partial { id, .. }
            | Reply::Aborted { id }
            | Reply::Error { id, .. } => *id,
        }
    }
}

pub fn write_frame<T: Serialize>(w: &mut impl Write, msg: &T, payload: &[u8]) -> io::Result<()> {
    let json = serde_json::to_vec(msg)?;
    w.write_all(&(json.len() as u32).to_le_bytes())?;
    w.write_all(&(payload.len() as u32).to_le_bytes())?;
    w.write_all(&json)?;
    w.write_all(payload)?;
    w.flush()
}

pub fn read_frame<T: DeserializeOwned>(r: &mut impl Read) -> io::Result<(T, Vec<u8>)> {
    let mut head = [0u8; 8];
    r.read_exact(&mut head)?;
    let json_len = u32::from_le_bytes(head[..4].try_into().unwrap()) as usize;
    let payload_len = u32::from_le_bytes(head[4..].try_into().unwrap()) as usize;
    if json_len > MAX_JSON || payload_len > MAX_PAYLOAD {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "çerçeve çok büyük"));
    }
    let mut json = vec![0u8; json_len];
    r.read_exact(&mut json)?;
    let mut payload = vec![0u8; payload_len];
    r.read_exact(&mut payload)?;
    Ok((serde_json::from_slice(&json)?, payload))
}

pub fn samples_to_bytes(samples: &[f32]) -> Vec<u8> {
    samples.iter().flat_map(|s| s.to_le_bytes()).collect()
}

pub fn bytes_to_samples(bytes: &[u8]) -> Vec<f32> {
    bytes.chunks_exact(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_roundtrip_with_audio() {
        let mut buf = Vec::new();
        let audio = [0.0f32, -1.0, 0.5];
        write_frame(&mut buf, &AsrRequest::Load { id: 7, path: "ğ.bin".into(), gpu: true }, &samples_to_bytes(&audio)).unwrap();
        let (msg, payload): (AsrRequest, _) = read_frame(&mut buf.as_slice()).unwrap();
        assert!(matches!(msg, AsrRequest::Load { id: 7, ref path, gpu: true } if path == "ğ.bin"));
        assert_eq!(bytes_to_samples(&payload), audio);
    }

    #[test]
    fn oversized_frame_is_rejected() {
        let mut buf = u32::MAX.to_le_bytes().to_vec();
        buf.extend(0u32.to_le_bytes());
        assert!(read_frame::<Reply>(&mut buf.as_slice()).is_err());
    }
}
