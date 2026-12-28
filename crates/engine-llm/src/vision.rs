//! Görüntüdeki yazıyı modelin görüntü dosyasıyla (mmproj) okuma.

use std::ffi::CString;
use std::num::NonZeroU32;
use std::sync::atomic::Ordering;
use std::time::Instant;

use llama_cpp_2::context::params::LlamaContextParams;
use llama_cpp_2::llama_backend::LlamaBackend;
use llama_cpp_2::llama_batch::LlamaBatch;
use llama_cpp_2::model::LlamaModel;
use llama_cpp_2::mtmd::{mtmd_default_marker, MtmdBitmap, MtmdContext, MtmdContextParams, MtmdInputText};

use crate::{argmax, threads, Failure, Generation, ABORT_UPTO};

/// Görüntüye ayrılan belirteç sayısı: az olursa küçük yazılar okunmaz.
const IMAGE_TOKENS: (i32, i32) = (280, 1120);
/// Görüntünün tamamı tek grupta çözülmelidir.
const BATCH: u32 = 1152;

pub struct Image<'a> {
    pub width: u32,
    pub height: u32,
    pub rgb: &'a [u8],
}

/// İlk okumada yüklenir, model değişene kadar bellekte kalır.
pub struct Reader<'m> {
    backend: &'m LlamaBackend,
    model: &'m LlamaModel,
    path: String,
    eyes: MtmdContext,
}

fn other(e: impl ToString) -> Failure {
    Failure::Other(e.to_string())
}

impl<'m> Reader<'m> {
    pub fn open<'r>(slot: &'r mut Option<Self>, backend: &'m LlamaBackend, model: &'m LlamaModel, path: &str, gpu: bool) -> Result<&'r mut Self, Failure> {
        if slot.as_ref().is_none_or(|r| r.path != path) {
            *slot = None;
            let params = MtmdContextParams {
                use_gpu: gpu,
                print_timings: false,
                n_threads: threads(),
                media_marker: CString::new(mtmd_default_marker()).map_err(other)?,
                image_min_tokens: IMAGE_TOKENS.0,
                image_max_tokens: IMAGE_TOKENS.1,
            };
            let eyes = MtmdContext::init_from_file(path, model, &params).map_err(other)?;
            if !eyes.support_vision() {
                return Err(Failure::Other("görüntü desteği yok".into()));
            }
            *slot = Some(Reader { backend, model, path: path.into(), eyes });
        }
        slot.as_mut().ok_or_else(|| Failure::Other(String::new()))
    }

    /// Çeviri bağlamına dokunmaz; kendi geçici bağlamını kullanır.
    pub fn read(&mut self, id: u64, image: &Image, ask: &dyn Fn(&str) -> String, max_tokens: u32) -> Result<Generation, Failure> {
        if image.width == 0 || image.height == 0 || image.rgb.len() != image.width as usize * image.height as usize * 3 {
            return Err(Failure::Other("bozuk görüntü".into()));
        }
        let bitmap = MtmdBitmap::from_image_data(image.width, image.height, image.rgb).map_err(other)?;
        let vocab = self.model.vocab();
        let prompt = ask(mtmd_default_marker());
        let bos = vocab.token_to_piece(vocab.bos(), true, None);
        let add_special = bos.is_empty() || !prompt.as_bytes().starts_with(&bos);
        let chunks = self.eyes.tokenize(MtmdInputText { text: prompt, add_special, parse_special: true }, &[&bitmap]).map_err(other)?;

        let n_ctx = chunks.total_tokens() as u32 + max_tokens + 8;
        let params = LlamaContextParams::default()
            .with_n_ctx(NonZeroU32::new(n_ctx))
            .with_n_batch(BATCH)
            .with_n_ubatch(BATCH)
            .with_n_threads(threads())
            .with_n_threads_batch(threads());
        let mut ctx = self.model.new_context(self.backend, params).map_err(other)?;
        let mut pos = chunks.eval_chunks(&mut self.eyes, &mut ctx, 0, 0, BATCH as i32, true).map_err(other)?;

        let started = Instant::now();
        let mut batch = LlamaBatch::new(1, 1);
        let mut next = argmax(ctx.get_logits_ith(-1));
        let mut out = Vec::new();
        let mut bytes = Vec::new();
        let truncated = loop {
            if vocab.is_eog(next) {
                break false;
            }
            out.push(next);
            vocab.token_to_piece_into(next, &mut bytes, true, None);
            if out.len() as u32 >= max_tokens || repeats(&out) {
                break true;
            }
            if id <= ABORT_UPTO.load(Ordering::Relaxed) {
                return Err(Failure::Aborted);
            }
            batch.clear();
            batch.add(next, pos, &[0], true).map_err(other)?;
            ctx.decode(&mut batch).map_err(other)?;
            pos += 1;
            next = argmax(ctx.get_logits_ith(0));
        };
        Ok(Generation { text: String::from_utf8_lossy(&bytes).into_owned(), truncated, tokens: out.len() as u32, gen_ms: started.elapsed().as_millis() as u64 })
    }
}

/// Model aynı parçayı durmadan yineliyor mu? (Okunamayan görüntülerde olabilir.)
fn repeats<T: PartialEq>(out: &[T]) -> bool {
    const TIMES: usize = 8;
    (1..=24).any(|n| {
        let Some(from) = out.len().checked_sub(n * TIMES.max(48 / n)) else { return false };
        let tail = &out[from..];
        tail.iter().zip(&tail[n..]).all(|(a, b)| a == b)
    })
}

#[cfg(test)]
mod tests {
    use super::repeats;

    #[test]
    fn notices_endless_repetition() {
        assert!(repeats(&[7; 48]));
        assert!(!repeats(&[7; 30]));
        let loops: Vec<i32> = (0..100).map(|i| i % 5).collect();
        assert!(repeats(&loops));
        assert!(!repeats(&(0..200).collect::<Vec<i32>>()));
    }
}
