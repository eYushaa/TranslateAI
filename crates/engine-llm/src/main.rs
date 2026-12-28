//! GGUF çeviri motoru: stdin'den istek okur, stdout'a yanıt yazar (bkz. `translateai-proto`).
#![cfg_attr(windows, windows_subsystem = "windows")]

mod template;
mod vision;

use std::collections::VecDeque;
use std::io;
use std::num::NonZeroU32;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use llama_cpp_2::context::params::{LlamaContextParams, LlamaContextType};
use llama_cpp_2::context::LlamaContext;
use llama_cpp_2::gguf::GgufContext;
use llama_cpp_2::llama_backend::LlamaBackend;
use llama_cpp_2::llama_batch::LlamaBatch;
use llama_cpp_2::model::params::LlamaModelParams;
use llama_cpp_2::model::LlamaModel;
use llama_cpp_2::speculative::{MtpSpeculative, MtpSpeculativeParams};
use llama_cpp_2::token::LlamaToken;
use translateai_proto::{read_frame, write_frame, LlmRequest, Reply};

/// Bu kimliğe kadar (dahil) olan işler iptal edildi; daha sonra gelenler etkilenmez.
static ABORT_UPTO: AtomicU64 = AtomicU64::new(0);
const BATCH: usize = 512;
/// MTP katmanı/modeliyle adım başına üretilen taslak. RTX 3060 ölçümü: Index 2B 1 → +%15, 2 → kazanç yok;
/// Gemma 4 E4B (ayrı model) 1 → +%24, 2 → +%11 (Türkçe ve Arapçaya çeviride taslaksızdan yavaş).
const DRAFT: i32 = 1;
/// Ayrı taslak modeli ana modelin önbelleğini kullanır ve belirteçleri tek tek işler; küçük grup 1 GB bellek kazandırır.
const DRAFT_UBATCH: u32 = 8;
/// Metinden kopyalanan taslağın en küçük ve en büyük boyu. 9 ve üstü gruplar tek matris çarpımıyla
/// işlendiğinden 32'ye kadar neredeyse aynı sürede biter.
const COPY_MIN: usize = 3;
const COPY_MAX: usize = 31;
/// Yinelemeli (ör. Qwen 3.5) modellerde geri sarılabilen en çok belirteç.
const ROLLBACK: usize = 7;
/// Kopya için aranan ardışık eşleşme uzunluğu.
const NGRAM: usize = 3;
const NGRAM_MAX: usize = 6;
/// Ara metin en sık bu aralıkla gönderilir.
const PARTIAL_EVERY: Duration = Duration::from_millis(50);
/// Taslak kaynağı olarak saklanan son çeviri sayısı.
const RECENT: usize = 4;

/// Bir sonraki yüklenecek model.
struct LoadJob {
    id: u64,
    path: String,
    n_ctx: u32,
    gpu_layers: i32,
    draft: bool,
}

fn reply(msg: Reply) {
    if write_frame(&mut io::stdout().lock(), &msg, &[]).is_err() {
        std::process::exit(0); // ana uygulama gitti
    }
}

fn threads() -> i32 {
    std::thread::available_parallelism().map_or(4, |n| (n.get() / 2).clamp(2, 16)) as i32
}

struct Loaded {
    model: LlamaModel,
    gpu: bool,
    /// Modelin kendi çoklu belirteç tahmini (MTP) katmanı da yüklendi.
    own_mtp: bool,
}

/// Dosyadaki MTP katmanı bu mimarilerde sınandı; diğerlerinde yok sayılır.
fn has_mtp(path: &str) -> bool {
    let Some(g) = GgufContext::from_file(Path::new(path)) else { return false };
    let arch = match g.find_key("general.architecture") {
        i if i >= 0 => g.val_str(i).unwrap_or_default().to_owned(),
        _ => return false,
    };
    let layers = g.find_key(&format!("{arch}.nextn_predict_layers"));
    matches!(arch.as_str(), "qwen35" | "qwen35moe") && layers >= 0 && g.val_u32(layers) == 1
}

fn load_model(backend: &LlamaBackend, job: &LoadJob) -> Result<Loaded, String> {
    let layers = if job.gpu_layers < 0 { 999 } else { job.gpu_layers as u32 };
    let load = |layers, mtp| {
        let params = LlamaModelParams::default().with_n_gpu_layers(layers).with_load_mtp(mtp);
        LlamaModel::load_from_file(backend, &job.path, &params).map_err(|e| e.to_string())
    };
    if layers > 0 && backend.supports_gpu_offload() {
        // Üst verisinde MTP yazdığı hâlde katmanı çıkarılmış dosyalar var; onlar MTP'siz açılır.
        if job.draft && has_mtp(&job.path) {
            if let Ok(model) = load(layers, true) {
                return Ok(Loaded { model, gpu: true, own_mtp: true });
            }
        }
        if let Ok(model) = load(layers, false) {
            return Ok(Loaded { model, gpu: true, own_mtp: false });
        }
    }
    load(0, false).map(|model| Loaded { model, gpu: false, own_mtp: false })
}

/// Modelin yanındaki `mtp-*.gguf` dosyalarından mimarisi ve genişliği uyan taslak modeli (Gemma 4).
fn load_draft(backend: &LlamaBackend, path: &str, model: &LlamaModel) -> Option<LlamaModel> {
    let arch = |m: &LlamaModel| m.meta_val_str("general.architecture").unwrap_or_default();
    let wanted = format!("{}-assistant", arch(model));
    let params = LlamaModelParams::default().with_n_gpu_layers(999);
    std::fs::read_dir(Path::new(path).parent()?)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let name = p.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
            name.starts_with("mtp-") && name.ends_with(".gguf")
        })
        .filter_map(|p| LlamaModel::load_from_file(backend, p, &params).ok())
        .find(|d| arch(d) == wanted && d.n_embd_out() == model.n_embd_out())
}

fn context_params(n_ctx: u32) -> LlamaContextParams {
    LlamaContextParams::default()
        .with_n_ctx(NonZeroU32::new(n_ctx.max(512)))
        .with_n_batch(BATCH as u32)
        .with_n_threads(threads())
        .with_n_threads_batch(threads())
        .with_n_rs_seq(ROLLBACK as u32)
        // Ortak önek (sistem istemi) önbelleği kayan pencereli modellerde de geri sarılabilsin.
        .with_swa_full(true)
}

/// Çözücü bağlam; taslak modeli varsa her adımda birkaç belirteç birden sınanır.
enum Runner<'a> {
    Plain(LlamaContext<'a>),
    Mtp { spec: MtpSpeculative<'a>, shared: bool },
}

impl<'a> Runner<'a> {
    fn new(backend: &LlamaBackend, loaded: &'a Loaded, draft: Option<&'a LlamaModel>, n_ctx: u32) -> Result<Self, String> {
        let model = &loaded.model;
        let target = model.new_context(backend, context_params(n_ctx)).map_err(|e| e.to_string())?;
        let mtp_params = context_params(n_ctx).with_context_type(LlamaContextType::Mtp).with_n_rs_seq(0);
        let (ctx, shared) = match draft {
            Some(d) => (d.new_context_with_ctx_other(backend, mtp_params.with_n_ubatch(DRAFT_UBATCH), &target), true),
            None if loaded.own_mtp => (model.new_context_with_ctx_other(backend, mtp_params, &target), false),
            None => return Ok(Self::Plain(target)),
        };
        let Ok(ctx) = ctx else { return Ok(Self::Plain(target)) };
        let params = MtpSpeculativeParams { n_max: DRAFT, n_min: 0, p_min: 0.0 };
        match MtpSpeculative::new(target, ctx, params) {
            Ok(spec) => Ok(Self::Mtp { spec, shared }),
            Err(_) => model.new_context(backend, context_params(n_ctx)).map(Self::Plain).map_err(|e| e.to_string()),
        }
    }

    fn ctx(&mut self) -> &mut LlamaContext<'a> {
        match self {
            Self::Plain(c) => c,
            Self::Mtp { spec, .. } => spec.target_context_mut(),
        }
    }

    /// `batch` önbelleğin `pos` konumundan başlar.
    fn decode(&mut self, batch: &mut LlamaBatch<'_>, pos: usize) -> Result<(), Failure> {
        self.ctx().decode(batch).map_err(|e| Failure::Other(e.to_string()))?;
        if let Self::Mtp { spec, shared } = self {
            // Taslak üretirken yazılan geçici konumlar silinir; aynı konumlar şimdi gerçek değerlerle dolacak.
            if !*shared {
                let _ = spec.draft_context_mut().kv_cache_seq_rm(0, Some(pos as u32), None);
            }
            spec.process(batch).map_err(|e| Failure::Other(e.to_string()))?;
        }
        Ok(())
    }

    /// `pos` ve sonrasını önbellekten siler; kısmi silme desteklenmiyorsa `false`.
    fn rewind(&mut self, pos: usize) -> bool {
        if self.ctx().kv_cache_seq_rm(0, Some(pos as u32), None).is_err() {
            return false;
        }
        match self {
            Self::Mtp { spec, shared: false } => spec.draft_context_mut().kv_cache_seq_rm(0, Some(pos as u32), None).is_ok(),
            _ => true,
        }
    }

    fn clear(&mut self) {
        self.ctx().clear_kv_cache();
        if let Self::Mtp { spec, shared: false } = self {
            spec.draft_context_mut().clear_kv_cache();
        }
    }
}

struct Generation {
    text: String,
    truncated: bool,
    tokens: u32,
    gen_ms: u64,
}

enum Failure {
    Aborted,
    Overflow,
    Other(String),
}

/// Sonunda yarım kalmış harf varsa o atılır; bir harf birden çok belirtece bölünebilir.
fn whole_chars(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).trim_end_matches('\u{FFFD}').into()
}

/// En olası belirteç.
fn argmax(logits: &[f32]) -> LlamaToken {
    const LANES: usize = 16;
    let mut best = [f32::NEG_INFINITY; LANES];
    let chunks = logits.chunks_exact(LANES);
    let rest = chunks.remainder().iter().copied().fold(f32::NEG_INFINITY, f32::max);
    for c in chunks {
        for (b, v) in best.iter_mut().zip(c) {
            *b = if *v > *b { *v } else { *b };
        }
    }
    let max = best.into_iter().fold(rest, f32::max);
    LlamaToken(logits.iter().position(|v| *v == max).unwrap_or(0) as i32)
}

/// Son `n` belirteç önceki çevirilerde ya da bu istemde/çıktıda geçtiyse devamını taslak olarak önerir.
/// Denetleme ve yazım düzeltmede çıktı istemi, canlı diktede ise bir önceki çeviriyi büyük ölçüde yineler.
fn lookup<'t>(history: &'t [LlamaToken], recent: &'t VecDeque<Vec<LlamaToken>>, n: usize, max: usize) -> &'t [LlamaToken] {
    let Some(split) = history.len().checked_sub(n) else { return &[] };
    let key = &history[split..];
    let find = |text: &'t [LlamaToken], end: usize| {
        let i = text[..end].windows(n).rposition(|w| w == key)? + n;
        (i < text.len()).then(|| &text[i..(i + max).min(text.len())])
    };
    recent.iter().rev().find_map(|t| find(t, t.len())).or_else(|| find(history, history.len() - 1)).unwrap_or(&[])
}

/// `cached`: bağlamda hâlihazırda duran belirteçler. Ortak önek yeniden hesaplanmaz.
fn generate(
    model: &LlamaModel,
    run: &mut Runner<'_>,
    cached: &mut Vec<LlamaToken>,
    recent: &mut VecDeque<Vec<LlamaToken>>,
    id: u64,
    prompt: &str,
    max_tokens: u32,
    stream: bool,
) -> Result<Generation, Failure> {
    let vocab = model.vocab();
    let bos_piece = vocab.token_to_piece(vocab.bos(), true, None);
    // Şablon BOS'u metin olarak yazdıysa ikinci kez eklenmez.
    let has_bos = !bos_piece.is_empty() && prompt.as_bytes().starts_with(&bos_piece);
    let tokens = vocab.tokenize(prompt.as_bytes(), !has_bos, true);
    let n_ctx = run.ctx().n_ctx() as usize;
    if tokens.is_empty() {
        return Err(Failure::Other("boş istem".into()));
    }
    if tokens.len() + 32 > n_ctx {
        return Err(Failure::Overflow);
    }

    // Son belirteç her zaman yeniden çözülür: örnekleme onun çıktısını kullanır.
    let mut keep = cached.iter().zip(&tokens).take_while(|(a, b)| a == b).count().min(tokens.len() - 1);
    if keep < cached.len() && !run.rewind(keep) {
        run.clear();
        keep = 0;
    }
    cached.truncate(keep);

    let mut batch = LlamaBatch::new(BATCH, 1);
    while cached.len() < tokens.len() {
        if id <= ABORT_UPTO.load(Ordering::Relaxed) {
            return Err(Failure::Aborted);
        }
        let pos = cached.len();
        let end = (pos + BATCH).min(tokens.len());
        batch.clear();
        for (i, tok) in tokens[pos..end].iter().enumerate() {
            batch.add(*tok, (pos + i) as i32, &[0], pos + i + 1 == tokens.len()).map_err(|e| Failure::Other(e.to_string()))?;
        }
        run.decode(&mut batch, pos)?;
        cached.extend_from_slice(&tokens[pos..end]);
    }
    if let Runner::Mtp { spec, .. } = run {
        spec.begin(&tokens).map_err(|e| Failure::Other(e.to_string()))?;
    }

    let started = Instant::now();
    let mut told = started;
    // Sonraki çeviride ilk belirteçten başlayarak eşleşebilsin diye istemin sonu da saklanır.
    let output_from = tokens.len().saturating_sub(NGRAM);
    let mut bytes = Vec::new();
    let mut count = 0;
    // `next` seçildi ama henüz çözülmedi.
    let mut next = argmax(run.ctx().get_logits_ith(batch.n_tokens() - 1));
    let mut history = tokens;
    let mut resync = false;
    let copy_max = if model.is_hybrid() || model.is_recurrent() { ROLLBACK } else { COPY_MAX };
    // Kopya tuttukça uzar; tutmayınca kısalır ve daha uzun bir eşleşme aranır.
    let (mut copy, mut ngram) = (COPY_MIN, NGRAM);
    let (mut tried, mut hits) = (0, 0);
    let truncated = 'out: loop {
        if vocab.is_eog(next) {
            break false;
        }
        // Denetim belirteçleri (ör. düşünme kanalı işaretleri) metin olarak görünür kalır; ana uygulama temizler.
        vocab.token_to_piece_into(next, &mut bytes, true, None);
        history.push(next);
        count += 1;
        if count >= max_tokens {
            break true;
        }
        if id <= ABORT_UPTO.load(Ordering::Relaxed) {
            return Err(Failure::Aborted);
        }
        if stream && told.elapsed() >= PARTIAL_EVERY {
            told = Instant::now();
            reply(Reply::Partial { id, text: whole_chars(&bytes) });
        }
        let pos = cached.len();
        if pos + 1 + COPY_MAX >= n_ctx {
            return Err(Failure::Overflow);
        }

        let mut draft = lookup(&history, recent, ngram, copy).to_vec();
        let from_text = !draft.is_empty();
        // Tahminleri çoğunlukla tutmayan bir hızlandırıcı yalnızca yavaşlatır; bu çeviride bırakılır.
        let worth_it = tried < 24 || hits * 3 >= tried;
        if let (Runner::Mtp { spec, .. }, false, false, true) = (&mut *run, from_text, resync, worth_it) {
            draft = spec.draft(pos as i32, next, &history[..history.len() - 1]).map_err(|e| Failure::Other(e.to_string()))?;
        }
        batch.clear();
        for (i, tok) in std::iter::once(&next).chain(&draft).enumerate() {
            batch.add(*tok, (pos + i) as i32, &[0], true).map_err(|e| Failure::Other(e.to_string()))?;
        }
        run.decode(&mut batch, pos)?;

        // Taslağın yalnızca modelin kendi seçimiyle aynı olan baş kısmı kabul edilir.
        let mut accepted = 0;
        let mut choice = argmax(run.ctx().get_logits_ith(0));
        while accepted < draft.len() && choice == draft[accepted] {
            accepted += 1;
            choice = argmax(run.ctx().get_logits_ith(accepted as i32));
        }
        cached.push(next);
        cached.extend_from_slice(&draft[..accepted]);
        if accepted < draft.len() && !run.rewind(cached.len()) {
            return Err(Failure::Other("önbellek geri sarılamadı".into()));
        }
        if let (Runner::Mtp { spec, .. }, false, false) = (&mut *run, from_text, draft.is_empty()) {
            tried += draft.len();
            hits += accepted;
            spec.accept(accepted as u16).map_err(|e| Failure::Other(e.to_string()))?;
        }
        resync = from_text && accepted < draft.len();
        if from_text {
            (copy, ngram) = if resync { (COPY_MIN, (ngram + 1).min(NGRAM_MAX)) } else { ((copy * 2 + 1).min(copy_max), NGRAM) };
        }
        for tok in &draft[..accepted] {
            if vocab.is_eog(*tok) {
                break 'out false;
            }
            vocab.token_to_piece_into(*tok, &mut bytes, true, None);
            history.push(*tok);
            count += 1;
        }
        next = choice;
    };
    if recent.len() == RECENT {
        recent.pop_front();
    }
    recent.push_back(history.split_off(output_from));
    Ok(Generation { text: String::from_utf8_lossy(&bytes).into_owned(), truncated, tokens: count, gen_ms: started.elapsed().as_millis() as u64 })
}

/// Ekran kartı programları grup boyuna göre ilk kullanımda derlenir (yeni kurulumda toplam 1 dakikayı bulabilir;
/// sonra sürücü önbelleğinden gelir). Hepsi burada derlenir ki çeviri sırasında takılma olmasın.
fn warm_up(model: &LlamaModel, run: &mut Runner<'_>) {
    let tokens = model.vocab().tokenize("a b c d ".repeat(BATCH / 4).as_bytes(), true, false);
    let mut batch = LlamaBatch::new(BATCH, 1);
    for n in [1, 2, 3, 4, 5, 6, 7, 8, 9, 17, 33, 70, 140, 280, BATCH] {
        // Birden çok çıktı yalnızca taslak sınanırken istenir.
        let all = n <= COPY_MAX + 2;
        batch.clear();
        for (i, tok) in tokens.iter().take(n).enumerate() {
            let _ = batch.add(*tok, i as i32, &[0], all || i + 1 == n);
        }
        run.clear();
        if run.decode(&mut batch, 0).is_err() {
            break;
        }
        if let (Runner::Mtp { spec, .. }, true) = (&mut *run, n > 1) {
            if spec.draft(n as i32, tokens[0], &tokens[..n]).is_ok_and(|d| !d.is_empty()) {
                let _ = spec.accept(0);
            }
        }
    }
    run.clear();
}

/// Bir modeli yükler ve yeni bir `Load` gelene kadar istekleri yanıtlar.
fn serve(backend: &LlamaBackend, job: LoadJob, rx: &Receiver<(LlmRequest, Vec<u8>)>) -> Option<LoadJob> {
    let loaded = load_model(backend, &job);
    let draft = loaded.as_ref().ok().filter(|l| l.gpu && job.draft && !l.own_mtp).and_then(|l| load_draft(backend, &job.path, &l.model));
    let context = loaded.as_ref().map_err(Clone::clone).and_then(|l| Ok((&l.model, Runner::new(backend, l, draft.as_ref(), job.n_ctx)?, l.gpu)));
    let (model, mut run, gpu) = match context {
        Ok(v) => v,
        Err(message) => {
            reply(Reply::Error { id: job.id, message, overflow: false });
            return next_load(rx);
        }
    };
    let tmpl = model.chat_template(None).ok().and_then(|t| t.to_string().ok());
    let vocab = model.vocab();
    let piece = |t| String::from_utf8_lossy(&vocab.token_to_piece(t, true, None)).into_owned();
    let (bos, eos) = (piece(vocab.bos()), piece(vocab.eos()));
    let mut cached = Vec::new();
    let mut recent = VecDeque::new();
    let mut reader = None;
    if gpu {
        warm_up(model, &mut run);
    }
    reply(Reply::Loaded { id: job.id, device: if gpu { "gpu" } else { "cpu" }.into() });

    loop {
        let (request, pixels) = rx.recv().ok()?;
        match request {
            LlmRequest::Load { id, path, n_ctx, gpu_layers, draft } => return Some(LoadJob { id, path, n_ctx, gpu_layers, draft }),
            LlmRequest::Read { id, mmproj, width, height, prompt, max_tokens } => {
                let started = Instant::now();
                let ask = |marker: &str| template::render(tmpl.as_deref(), "", &format!("{marker}{prompt}"), &bos, &eos);
                let image = vision::Image { width, height, rgb: &pixels };
                let result = vision::Reader::open(&mut reader, backend, model, &mmproj, gpu).and_then(|r| r.read(id, &image, &ask, max_tokens));
                reply(match result {
                    Ok(g) => Reply::Text { id, text: g.text, truncated: g.truncated, tokens: g.tokens, gen_ms: g.gen_ms, ms: started.elapsed().as_millis() as u64 },
                    Err(Failure::Aborted) => Reply::Aborted { id },
                    Err(Failure::Overflow) => Reply::Error { id, message: "bağlam sınırı aşıldı".into(), overflow: false },
                    Err(Failure::Other(message)) => Reply::Error { id, message, overflow: false },
                });
            }
            LlmRequest::Chat { id, system, user, max_tokens, stream } => {
                let started = Instant::now();
                let prompt = template::render(tmpl.as_deref(), &system, &user, &bos, &eos);
                let result = generate(model, &mut run, &mut cached, &mut recent, id, &prompt, max_tokens, stream);
                reply(match result {
                    Ok(g) => Reply::Text { id, text: g.text, truncated: g.truncated, tokens: g.tokens, gen_ms: g.gen_ms, ms: started.elapsed().as_millis() as u64 },
                    Err(Failure::Aborted) => Reply::Aborted { id },
                    Err(Failure::Overflow) => Reply::Error { id, message: "bağlam sınırı aşıldı".into(), overflow: true },
                    Err(Failure::Other(message)) => {
                        // Yarım kalan çözme önbelleği bozmuş olabilir.
                        run.clear();
                        cached.clear();
                        Reply::Error { id, message, overflow: false }
                    }
                });
            }
            LlmRequest::Abort { .. } => {}
        }
    }
}

fn next_load(rx: &Receiver<(LlmRequest, Vec<u8>)>) -> Option<LoadJob> {
    loop {
        match rx.recv().ok()?.0 {
            LlmRequest::Load { id, path, n_ctx, gpu_layers, draft } => return Some(LoadJob { id, path, n_ctx, gpu_layers, draft }),
            LlmRequest::Chat { id, .. } | LlmRequest::Read { id, .. } => reply(Reply::Error { id, message: "model yüklenmedi".into(), overflow: false }),
            LlmRequest::Abort { .. } => {}
        }
    }
}

fn main() {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut stdin = io::stdin().lock();
        while let Ok((req, payload)) = read_frame::<LlmRequest>(&mut stdin) {
            if let LlmRequest::Abort { upto } = req {
                ABORT_UPTO.fetch_max(upto, Ordering::Relaxed);
            } else if tx.send((req, payload)).is_err() {
                break;
            }
        }
        std::process::exit(0);
    });

    let mut backend = match LlamaBackend::init() {
        Ok(b) => b,
        Err(_) => std::process::exit(2),
    };
    backend.void_logs();
    let mut job = next_load(&rx);
    while let Some(j) = job {
        job = serve(&backend, j, &rx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toks(v: &[i32]) -> Vec<LlamaToken> {
        v.iter().copied().map(LlamaToken).collect()
    }

    #[test]
    fn argmax_picks_first_highest() {
        let mut v = vec![-3.0f32; 100];
        assert_eq!(argmax(&v), LlamaToken(0));
        v[37] = 2.0;
        v[98] = 2.0;
        assert_eq!(argmax(&v), LlamaToken(37));
        v[99] = 5.0;
        assert_eq!(argmax(&v), LlamaToken(99));
    }

    #[test]
    fn partial_text_drops_half_letters() {
        assert_eq!(whole_chars("çöz".as_bytes()), "çöz");
        assert_eq!(whole_chars(&"çöz日".as_bytes()[..7]), "çöz");
    }

    #[test]
    fn lookup_continues_repeated_text() {
        let none = VecDeque::new();
        let h = toks(&[1, 2, 3, 4, 5, 9, 1, 2, 3]);
        assert_eq!(lookup(&h, &none, 3, 2), toks(&[4, 5]));
        assert!(lookup(&h, &none, 4, 2).is_empty());
        assert!(lookup(&toks(&[1, 2]), &none, 3, 2).is_empty());
        // Önceki çeviri istemden önce gelir; sonunda devamı yoksa istem denenir.
        let recent = VecDeque::from([toks(&[1, 2, 3, 7])]);
        assert_eq!(lookup(&h, &recent, 3, 8), toks(&[7]));
        let ended = VecDeque::from([toks(&[0, 1, 2, 3])]);
        assert_eq!(lookup(&h, &ended, 3, 1), toks(&[4]));
    }
}
