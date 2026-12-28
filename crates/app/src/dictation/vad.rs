//! Konuşma başlangıcı/bitişi algılama (uyarlanır gürültü tabanlı enerji ölçümü).

pub const RATE: usize = 16_000;
/// Bundan kısa sözler sesli komut olabilir.
pub const SHORT: usize = RATE * 5 / 2;
const FRAME: usize = RATE / 50; // 20 ms
const PRE_ROLL: usize = RATE * 3 / 10;
/// Whisper en çok 30 saniyelik pencere işler.
const HARD_LIMIT: usize = RATE * 27;

#[derive(Debug, PartialEq)]
pub enum Event {
    Start,
    /// Söz bitti: ses parçası (baştaki ön kayıt dahil) ve sonundaki sessizliğin örnek sayısı.
    End(Vec<f32>, usize),
}

pub struct Vad {
    pause_frames: usize,
    noise_db: f32,
    pending: Vec<f32>,
    pre: Vec<f32>,
    speech: Option<Vec<f32>>,
    onset: usize,
    silent: usize,
    voiced: usize,
}

fn db(frame: &[f32]) -> f32 {
    let power = frame.iter().map(|s| s * s).sum::<f32>() / frame.len() as f32;
    10.0 * (power + 1e-10).log10()
}

impl Vad {
    pub fn new(pause_ms: u32) -> Self {
        Vad { pause_frames: pause_ms as usize / 20, noise_db: -55.0, pending: Vec::new(), pre: Vec::new(), speech: None, onset: 0, silent: 0, voiced: 0 }
    }

    /// Süren cümlenin sesi.
    pub fn current(&self) -> Option<&[f32]> {
        self.speech.as_deref()
    }

    /// Şu an kısa bir duraklama mı var?
    pub fn pausing(&self) -> bool {
        self.silent * 20 >= 260
    }

    pub fn push(&mut self, samples: &[f32]) -> Vec<Event> {
        self.pending.extend_from_slice(samples);
        let mut events = Vec::new();
        let mut used = 0;
        while self.pending.len() - used >= FRAME {
            let frame: Vec<f32> = self.pending[used..used + FRAME].to_vec();
            used += FRAME;
            events.extend(self.frame(&frame));
        }
        self.pending.drain(..used);
        events
    }

    fn frame(&mut self, frame: &[f32]) -> Option<Event> {
        let level = db(frame);
        let loud = level > (self.noise_db + 9.0).max(-52.0);
        // Taban sessizlikte hızla iner, sürekli gürültüde yavaşça yükselir.
        let rate = if level < self.noise_db { 0.15 } else if loud { 0.001 } else { 0.03 };
        self.noise_db = (self.noise_db + rate * (level - self.noise_db)).clamp(-75.0, -35.0);

        let Some(speech) = self.speech.as_mut() else {
            self.pre.extend_from_slice(frame);
            let extra = self.pre.len().saturating_sub(PRE_ROLL);
            self.pre.drain(..extra);
            self.onset = if loud { self.onset + 1 } else { self.onset.saturating_sub(1) };
            if self.onset < 3 {
                return None;
            }
            self.speech = Some(std::mem::take(&mut self.pre));
            (self.onset, self.silent, self.voiced) = (0, 0, 3);
            return Some(Event::Start);
        };
        speech.extend_from_slice(frame);
        if loud {
            self.silent = 0;
            self.voiced += 1;
        } else {
            self.silent += 1;
        }
        // Uzun konuşmada daha kısa duraklamalar da cümle sınırı sayılır.
        let limit = match speech.len() / RATE {
            0..=11 => self.pause_frames,
            12..=19 => self.pause_frames.min(18),
            _ => self.pause_frames.min(8),
        };
        (self.silent >= limit || speech.len() >= HARD_LIMIT).then(|| self.finish()).flatten()
    }

    /// Süren cümleyi hemen bitirir (dikte kapatılırken). Çok kısa sesler (tıklama, nefes) atılır.
    pub fn finish(&mut self) -> Option<Event> {
        let speech = self.speech.take()?;
        let enough = self.voiced * 20 >= 120;
        let silence = self.silent * FRAME;
        (self.silent, self.voiced, self.onset) = (0, 0, 0);
        Some(Event::End(if enough { speech } else { Vec::new() }, silence))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn noise(seconds: f32, amp: f32) -> Vec<f32> {
        let mut x = 12345u32;
        (0..(seconds * RATE as f32) as usize)
            .map(|_| {
                x = x.wrapping_mul(1664525).wrapping_add(1013904223);
                (x as f32 / u32::MAX as f32 - 0.5) * 2.0 * amp
            })
            .collect()
    }

    fn run(parts: &[(f32, f32)]) -> Vec<Event> {
        let mut vad = Vad::new(700);
        parts.iter().flat_map(|(s, a)| noise(*s, *a)).collect::<Vec<_>>().chunks(777).flat_map(|c| vad.push(c)).collect()
    }

    #[test]
    fn splits_sentences_on_pause() {
        let ev = run(&[(1.0, 0.002), (1.5, 0.2), (0.4, 0.002), (1.0, 0.2), (1.0, 0.002), (1.0, 0.2), (1.0, 0.002)]);
        let ends: Vec<f32> = ev.iter().filter_map(|e| if let Event::End(a, _) = e { Some(a.len() as f32 / RATE as f32) } else { None }).collect();
        assert_eq!(ends.len(), 2, "{ends:?}");
        assert!(ends[0] > 3.0 && ends[0] < 4.2, "{ends:?}");
    }

    #[test]
    fn ignores_steady_noise_and_clicks() {
        assert!(run(&[(6.0, 0.004)]).is_empty());
        let ev = run(&[(1.0, 0.001), (0.05, 0.5), (1.0, 0.001)]);
        assert!(ev.iter().all(|e| !matches!(e, Event::End(a, _) if !a.is_empty())));
    }

    #[test]
    fn long_speech_is_cut_before_model_limit() {
        let ev = run(&[(0.5, 0.001), (60.0, 0.2)]);
        assert!(ev.iter().filter(|e| matches!(e, Event::End(..))).count() >= 2);
    }
}
