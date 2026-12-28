//! Whisper motoru: stdin'den istek okur, stdout'a yanıt yazar.
//!
//! Ayrı süreç olmasının nedeni: ekran kartı sürücüsü çökse bile ana uygulama ayakta kalır ve dikte
//! kapandığında ekran kartı belleği tamamen boşalır.
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::io;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::time::Instant;

use translateai_proto::{bytes_to_samples, read_frame, write_frame, AsrRequest, AsrSegment, Reply};
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters, WhisperState};

/// whisper.cpp 1 saniyeden kısa sesi reddeder; kısa komutlar ("sil") sessizlikle doldurulur.
const MIN_SAMPLES: usize = 16_000 + 1_600;

/// Bu kimliğe kadar (dahil) olan işler iptal edildi; daha sonra gelenler etkilenmez.
static ABORT_UPTO: AtomicU64 = AtomicU64::new(0);
static CURRENT: AtomicU64 = AtomicU64::new(u64::MAX);

fn aborted() -> bool {
    CURRENT.load(Ordering::Relaxed) <= ABORT_UPTO.load(Ordering::Relaxed)
}

unsafe extern "C" fn should_abort(_: *mut std::ffi::c_void) -> bool {
    aborted()
}

struct Engine {
    // `state` bağlamı kendi içinde Arc ile tutar.
    state: WhisperState,
    multilingual: bool,
}

fn load(path: &str, gpu: bool) -> Result<Engine, String> {
    let mut params = WhisperContextParameters::default();
    params.use_gpu(gpu).flash_attn(gpu);
    let ctx = WhisperContext::new_with_params(path, params).map_err(|e| e.to_string())?;
    let state = ctx.create_state().map_err(|e| e.to_string())?;
    let mut engine = Engine { multilingual: ctx.is_multilingual(), state };
    // Isınma: ekran kartı programları ilk çözümlemede derlenir; bu gecikme kullanıcı konuşurken yaşanmasın.
    let hum: Vec<f32> = (0..MIN_SAMPLES).map(|i| (i as f32 * 0.09).sin() * 0.05).collect();
    if gpu {
        let _ = transcribe(&mut engine, &hum, Some("en"), 5, 0, "");
    }
    let _ = transcribe(&mut engine, &hum, Some("en"), 1, 768, "");
    Ok(engine)
}

fn transcribe(
    engine: &mut Engine,
    audio: &[f32],
    lang: Option<&str>,
    beam: i32,
    audio_ctx: i32,
    prompt: &str,
) -> Result<(String, Vec<AsrSegment>), String> {
    let strategy = if beam > 1 {
        SamplingStrategy::BeamSearch { beam_size: beam, patience: -1.0 }
    } else {
        SamplingStrategy::Greedy { best_of: 1 }
    };
    let mut p = FullParams::new(strategy);
    let threads = std::thread::available_parallelism().map_or(4, |n| (n.get() / 2).clamp(2, 8));
    p.set_n_threads(threads as i32);
    p.set_language(Some(if engine.multilingual { lang.unwrap_or("auto") } else { "en" }));
    p.set_translate(false);
    p.set_no_context(true);
    p.set_audio_ctx(audio_ctx);
    p.set_suppress_blank(true);
    p.set_suppress_nst(true);
    p.set_print_special(false);
    p.set_print_progress(false);
    p.set_print_realtime(false);
    p.set_print_timestamps(false);
    if beam <= 1 {
        p.set_temperature_inc(0.0); // canlı taslakta yeniden deneme gecikmesi istemiyoruz
    }
    if !prompt.is_empty() {
        p.set_initial_prompt(&prompt.replace('\0', " "));
    }
    // SAFETY: işlev yalnızca statik atomikleri okur, kullanıcı verisi kullanmaz.
    unsafe { p.set_abort_callback(Some(should_abort)) };

    let mut padded;
    let audio = if audio.len() < MIN_SAMPLES {
        padded = audio.to_vec();
        padded.resize(MIN_SAMPLES, 0.0);
        &padded[..]
    } else {
        audio
    };
    engine.state.full(p, audio).map_err(|e| e.to_string())?;

    let segments = engine
        .state
        .as_iter()
        .map(|s| {
            let n = s.n_tokens();
            let sum: f32 = (0..n).filter_map(|i| s.get_token(i)).map(|t| t.token_probability()).sum();
            AsrSegment {
                t0_ms: s.start_timestamp() * 10,
                t1_ms: s.end_timestamp() * 10,
                text: s.to_str_lossy().map(|c| c.into_owned()).unwrap_or_default(),
                no_speech: s.no_speech_probability(),
                confidence: if n > 0 { sum / n as f32 } else { 0.0 },
            }
        })
        .collect();
    let lang = whisper_rs::get_lang_str(engine.state.full_lang_id_from_state()).unwrap_or("").to_string();
    Ok((lang, segments))
}

fn main() {
    whisper_rs::install_logging_hooks(); // whisper.cpp günlükleri stdout/stderr'i kirletmesin
    let (tx, rx) = mpsc::channel::<(AsrRequest, Vec<u8>)>();

    std::thread::spawn(move || {
        let mut stdin = io::stdin().lock();
        while let Ok((req, payload)) = read_frame::<AsrRequest>(&mut stdin) {
            if let AsrRequest::Abort { upto } = req {
                ABORT_UPTO.fetch_max(upto, Ordering::Relaxed);
            } else if tx.send((req, payload)).is_err() {
                break;
            }
        }
        // Ana uygulama kapandı: C++ yıkıcılarını beklemeden çık.
        std::process::exit(0);
    });

    let mut stdout = io::stdout().lock();
    let mut engine: Option<Engine> = None;
    for (req, payload) in rx {
        let started = Instant::now();
        let reply = match req {
            AsrRequest::Load { id, path, gpu } => {
                engine = None;
                let (loaded, device) = match load(&path, gpu) {
                    Ok(e) => (Ok(e), if gpu { "gpu" } else { "cpu" }),
                    Err(_) if gpu => (load(&path, false), "cpu"),
                    Err(e) => (Err(e), ""),
                };
                match loaded {
                    Ok(e) => {
                        engine = Some(e);
                        Reply::Loaded { id, device: device.into() }
                    }
                    Err(message) => Reply::Error { id, message, overflow: false },
                }
            }
            AsrRequest::Transcribe { id, lang, beam, audio_ctx, prompt } => match engine.as_mut() {
                None => Reply::Error { id, message: "model yüklenmedi".into(), overflow: false },
                Some(e) => {
                    CURRENT.store(id, Ordering::Relaxed);
                    let audio = bytes_to_samples(&payload);
                    match transcribe(e, &audio, lang.as_deref(), beam, audio_ctx, &prompt) {
                        _ if aborted() => Reply::Aborted { id },
                        Ok((lang, segments)) => Reply::Transcript { id, lang, segments, ms: started.elapsed().as_millis() as u64 },
                        Err(message) => Reply::Error { id, message, overflow: false },
                    }
                }
            },
            AsrRequest::Abort { .. } => continue,
        };
        CURRENT.store(u64::MAX, Ordering::Relaxed);
        if write_frame(&mut stdout, &reply, &[]).is_err() {
            break;
        }
    }
}
