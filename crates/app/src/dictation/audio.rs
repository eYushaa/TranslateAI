//! Mikrofon: seçili aygıttan 16 kHz tek kanal ses.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SampleFormat, SizedSample, Stream, StreamConfig};

use super::vad::RATE;
use crate::i18n::t;
use crate::warn;

pub fn microphones() -> Vec<String> {
    let Ok(devices) = cpal::default_host().input_devices() else { return Vec::new() };
    devices.filter_map(|d| Some(d.description().ok()?.name().to_string())).collect()
}

/// Alan ortalamasıyla örnekleme hızını 16 kHz'e indirir (basit alçak geçiren süzgeç görevi de görür).
struct Resampler {
    ratio: f64,
    /// Süren çıkış örneğinde biriken (toplam, ağırlık).
    acc: (f64, f64),
    last: f32,
}

impl Resampler {
    fn new(from: u32) -> Self {
        Resampler { ratio: from as f64 / RATE as f64, acc: (0.0, 0.0), last: 0.0 }
    }

    fn push(&mut self, input: impl Iterator<Item = f32>, out: &mut Vec<f32>) {
        for x in input {
            // Giriş örneği, gerekirse iki çıkış örneği arasında ağırlığı oranında paylaştırılır.
            let mut left = 1.0f64;
            while left > 1e-9 {
                let take = left.min(self.ratio - self.acc.1);
                let at = 1.0 - left + take / 2.0;
                let v = if self.ratio < 1.0 { self.last + (x - self.last) * at as f32 } else { x };
                self.acc.0 += v as f64 * take;
                self.acc.1 += take;
                left -= take;
                if self.acc.1 >= self.ratio - 1e-9 {
                    out.push((self.acc.0 / self.acc.1) as f32);
                    self.acc = (0.0, 0.0);
                }
            }
            self.last = x;
        }
    }
}

/// Bırakıldığında kayıt durur.
pub struct Capture(#[allow(dead_code)] Option<Stream>);

/// `on_audio(None)`: aygıt koptu.
pub fn start(name: &str, on_audio: impl Fn(Option<Vec<f32>>) + Send + Clone + 'static) -> Result<Capture, String> {
    #[cfg(debug_assertions)]
    if let Some(path) = std::env::var_os("TRANSLATEAI_DICTATION_PCM") {
        return Ok(replay(path.into(), on_audio));
    }
    let host = cpal::default_host();
    let chosen = (!name.is_empty())
        .then(|| host.input_devices().ok()?.find(|d| d.description().is_ok_and(|x| x.name() == name)))
        .flatten();
    let device = chosen.or_else(|| host.default_input_device()).ok_or_else(|| t("e_no_mic"))?;
    let config = device.default_input_config().map_err(|_| t("e_no_mic"))?;
    let (format, config) = (config.sample_format(), config.config());
    let stream = match format {
        SampleFormat::F32 => open::<f32>(&device, config, on_audio),
        SampleFormat::I16 => open::<i16>(&device, config, on_audio),
        SampleFormat::I32 => open::<i32>(&device, config, on_audio),
        SampleFormat::U8 => open::<u8>(&device, config, on_audio),
        _ => return Err(t("e_no_mic")),
    };
    let stream = stream.and_then(|s| s.play().map(|_| s)).map_err(|e| {
        warn!("mikrofon açılamadı: {e}");
        t("e_mic_open")
    })?;
    Ok(Capture(Some(stream)))
}

/// Uçtan uca deneme: 16 kHz f32 ses dosyasını mikrofondan geliyormuş gibi gerçek zamanlı verir.
#[cfg(debug_assertions)]
fn replay(path: std::path::PathBuf, on_audio: impl Fn(Option<Vec<f32>>) + Send + 'static) -> Capture {
    std::thread::spawn(move || {
        let bytes = std::fs::read(path).unwrap_or_default();
        let samples: Vec<f32> = bytes.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
        let started = std::time::Instant::now();
        for (i, part) in samples.chunks(320).chain(std::iter::repeat_n(&[0.0; 320][..], 50 * 60)).enumerate() {
            std::thread::sleep(std::time::Duration::from_millis(20 * i as u64).saturating_sub(started.elapsed()));
            on_audio(Some(part.to_vec()));
        }
    });
    Capture(None)
}

fn open<T>(device: &cpal::Device, config: StreamConfig, on_audio: impl Fn(Option<Vec<f32>>) + Send + Clone + 'static) -> Result<Stream, cpal::Error>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let channels = config.channels.max(1) as usize;
    let mut resampler = Resampler::new(config.sample_rate);
    let failed = on_audio.clone();
    device.build_input_stream(
        config,
        move |data: &[T], _| {
            let mut out = Vec::with_capacity(data.len() / channels);
            let mono = data.chunks_exact(channels).map(|f| f.iter().map(|s| f32::from_sample(*s)).sum::<f32>() / channels as f32);
            resampler.push(mono, &mut out);
            on_audio(Some(out));
        },
        move |e| {
            warn!("mikrofon hatası: {e}");
            if matches!(e.kind(), cpal::ErrorKind::DeviceNotAvailable | cpal::ErrorKind::StreamInvalidated) {
                failed(None);
            }
        },
        None,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(rate: u32, hz: f32) -> Vec<f32> {
        (0..rate).map(|i| (i as f32 / rate as f32 * hz * std::f32::consts::TAU).sin()).collect()
    }

    #[test]
    fn resamples_common_rates() {
        for rate in [8000, 16_000, 44_100, 48_000, 96_000] {
            let mut out = Vec::new();
            let mut r = Resampler::new(rate);
            tone(rate, 200.0).chunks(480).for_each(|c| r.push(c.iter().copied(), &mut out));
            assert!((out.len() as i32 - RATE as i32).abs() <= 1, "{rate}: {}", out.len());
            let crossings = out.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count();
            assert!((199..=201).contains(&crossings), "{rate}: {crossings}");
        }
    }
}
