//! Sağlayıcı seçimi, isteğe bağlı yedekleme, bağlam belleği ve kısa süreli bellek içi önbellek.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};

use crate::i18n::{t, tf};
use crate::prompts::{self, ContextItem};
use crate::providers::{Chat, Error, Kind, Provider};
use crate::settings::{Settings, Store};
use crate::warn;

const CACHE_TTL: Duration = Duration::from_secs(600);
const CACHE_MAX: usize = 64;

#[derive(Clone, Debug)]
pub struct Outcome {
    pub text: String,
    pub provider: Provider,
    pub cached: bool,
    pub seconds: f32,
}

pub struct Service {
    store: Arc<Store>,
    cache: Mutex<VecDeque<([u8; 32], Instant, String)>>,
    context: Mutex<VecDeque<(Instant, ContextItem)>>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Boş çıktı ve model gevezeliği asla kullanıcının metninin yerine yazılmaz.
fn sane(original: &str, translated: &str) -> bool {
    !translated.trim().is_empty() && translated.chars().count() <= 8 * original.chars().count() + 200
}

/// Denenecek sağlayıcılar, sırasıyla.
pub fn chain(s: &Settings, need_llm: bool, configured: impl Fn(Provider) -> bool) -> Vec<Provider> {
    let p = &s.providers;
    let active = Provider::from_id(&p.active).filter(|a| configured(*a));
    let mut out: Vec<Provider> = active.into_iter().filter(|a| !need_llm || a.is_llm()).collect();
    let mut add = |c: Provider| {
        if !out.contains(&c) && configured(c) && (!need_llm || c.is_llm()) {
            out.push(c);
        }
    };
    if active.is_none() && !need_llm {
        add(Provider::Google); // hiçbir şey ayarlanmamışsa anahtarsız yedek
    }
    if p.auto_fallback {
        p.fallback_order.iter().filter_map(|id| Provider::from_id(id)).for_each(&mut add);
    }
    if need_llm {
        [Provider::Engine, Provider::LmStudio, Provider::LocalLlm, Provider::Gemini].into_iter().for_each(add);
    }
    out
}

impl Service {
    pub fn new(store: Arc<Store>) -> Self {
        Service { store, cache: Default::default(), context: Default::default() }
    }

    pub fn active(&self) -> Provider {
        let s = self.store.get();
        chain(&s, false, |p| p.is_configured(&s)).first().copied().unwrap_or(Provider::Google)
    }

    /// Dikte denetimi için LLM: etkin sağlayıcı LLM ise o, değilse yalnızca YEREL motor.
    /// Metin, kullanıcının seçmediği bir bulut servisine sessizce gönderilmez.
    pub fn verifier(&self) -> Option<Provider> {
        let s = self.store.get();
        Some(self.active()).filter(|p| p.is_llm()).or_else(|| Some(Provider::Engine).filter(|p| p.is_configured(&s)))
    }

    pub fn clear(&self) {
        lock(&self.context).clear();
        lock(&self.cache).clear();
    }

    fn recent_context(&self, s: &Settings, current: &str) -> Vec<ContextItem> {
        if !s.languages.context_enabled {
            return Vec::new();
        }
        let ttl = Duration::from_secs(s.languages.context_ttl_minutes * 60);
        let mut ctx = lock(&self.context);
        ctx.retain(|(at, _)| at.elapsed() < ttl);
        let items: Vec<_> = ctx.iter().map(|(_, c)| c).filter(|c| c.source != current.trim()).cloned().collect();
        items[items.len().saturating_sub(s.languages.context_max_messages)..].to_vec()
    }

    pub fn remember(&self, source: &str, translation: &str, target: &str) {
        let item = ContextItem { source: source.trim().into(), translation: translation.trim().into(), target: target.into() };
        if item.source.is_empty() || item.translation.is_empty() {
            return;
        }
        let mut ctx = lock(&self.context);
        if ctx.back().is_some_and(|(_, c)| c.source == item.source) {
            ctx.pop_back();
        }
        ctx.push_back((Instant::now(), item));
        if ctx.len() > 30 {
            ctx.pop_front();
        }
    }

    /// `prompt`: çeviri yerine düzenleme istemi (LLM gerektirir).
    /// `live`: çeviri yazıldıkça o ana kadarki metinle çağrılır.
    pub fn translate(&self, text: &str, target: &str, prompt: Option<&str>, live: Option<&dyn Fn(&str)>) -> Result<Outcome, String> {
        let s = self.store.get();
        let source = if s.general.auto_detect_source { "auto" } else { &s.languages.source };
        let context = if prompt.is_none() { self.recent_context(&s, text) } else { Vec::new() };
        let out = self.run(&s, text, target, source, prompt, &context, live).map_err(|e| e.message)?;
        if prompt.is_none() {
            self.remember(text, &out.text, target);
        }
        Ok(out)
    }

    /// Dikte taslağı: bağlam belleğine yazılmaz, kaynak dil biliniyorsa iletilir.
    pub fn translate_draft(&self, text: &str, target: &str, source: Option<&str>) -> Result<Outcome, Error> {
        let s = self.store.get();
        let context = self.recent_context(&s, text);
        self.run(&s, text, target, source.unwrap_or("auto"), None, &context, None)
    }

    /// Tamamlanan cümleyi taslakla karşılaştırır; yalnızca yanlış kısımları düzeltilmiş çeviriyi döner.
    pub fn verify(&self, provider: Provider, source_text: &str, draft: &str, source: Option<&str>, target: &str) -> Result<String, Error> {
        let s = self.store.get();
        let (system, user) = prompts::verify(source_text, draft, source.unwrap_or("auto"), target);
        let out = provider.chat(&s, &Chat { system: &|_| system.clone(), live: None, user: &user, basis: &format!("{source_text}{draft}") })?;
        let out = strip_label(&out);
        // Model açıklama yazdıysa ya da cümlenin çoğunu attıysa taslak korunur.
        let (n, d) = (out.chars().count(), draft.chars().count().max(source_text.chars().count() / 3));
        if out.is_empty() || n > d * 5 / 2 + 60 || n * 4 < d || (out.contains('\n') && !draft.contains('\n')) {
            return Err(Error { kind: Kind::BadResponse, message: String::new() });
        }
        Ok(out)
    }

    #[allow(clippy::too_many_arguments)]
    fn run(&self, s: &Settings, text: &str, target: &str, source: &str, prompt: Option<&str>, context: &[ContextItem], live: Option<&dyn Fn(&str)>) -> Result<Outcome, Error> {
        let fail = |kind, message| Err(Error { kind, message });
        if text.trim().is_empty() {
            return fail(Kind::Config, t("e_empty_text"));
        }
        let providers = chain(s, prompt.is_some(), |p| p.is_configured(s));
        if providers.is_empty() {
            return fail(Kind::Config, t("e_no_llm"));
        }
        let mut errors: Vec<Error> = Vec::new();
        for p in providers {
            let key = s.privacy.cache_enabled.then(|| cache_key(s, p, text, target, source, prompt, context));
            if let Some(hit) = key.and_then(|k| self.cached(&k)) {
                return Ok(Outcome { text: hit, provider: p, cached: true, seconds: 0.0 });
            }
            let started = Instant::now();
            match p.translate(s, text, target, source, prompt.unwrap_or(""), context, live) {
                Ok(out) if sane(text, &out) => {
                    if let Some(k) = key {
                        let mut cache = lock(&self.cache);
                        cache.push_back((k, Instant::now(), out.clone()));
                        if cache.len() > CACHE_MAX {
                            cache.pop_front();
                        }
                    }
                    return Ok(Outcome { text: out, provider: p, cached: false, seconds: started.elapsed().as_secs_f32() });
                }
                Ok(_) => errors.push(Error { kind: Kind::BadResponse, message: tf("e_empty_out", &[("name", p.label())]) }),
                Err(e) if e.kind == Kind::Aborted => return Err(e),
                Err(e) => {
                    warn!("sağlayıcı hatası provider={} kind={:?} len={}", p.id(), e.kind, text.len());
                    errors.push(e);
                }
            }
        }
        let kind = errors[0].kind;
        fail(kind, errors.into_iter().map(|e| e.message).collect::<Vec<_>>().join("\n"))
    }

    fn cached(&self, key: &[u8; 32]) -> Option<String> {
        let mut cache = lock(&self.cache);
        cache.retain(|(_, at, _)| at.elapsed() < CACHE_TTL);
        cache.iter().find(|(k, ..)| k == key).map(|(.., v)| v.clone())
    }
}

fn cache_key(s: &Settings, p: Provider, text: &str, target: &str, source: &str, prompt: Option<&str>, context: &[ContextItem]) -> [u8; 32] {
    let mut h = Sha256::new();
    let mut add = |part: &str| {
        h.update((part.len() as u64).to_le_bytes());
        h.update(part);
    };
    [p.id(), &p.model(s), prompt.unwrap_or(&s.languages.prompt), target, source, text].into_iter().for_each(&mut add);
    for c in context {
        [c.source.as_str(), &c.translation, &c.target].into_iter().for_each(&mut add);
    }
    h.finalize().into()
}

/// Bazı küçük modeller istemdeki etiketi yanıta kopyalar.
fn strip_label(out: &str) -> String {
    let o = out.trim();
    let o = ["DRAFT:", "FINAL:", "CORRECTED:"].iter().find_map(|l| o.strip_prefix(l)).unwrap_or(o);
    o.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(active: &str, fallback: bool) -> Settings {
        let mut s = Settings::default();
        s.providers.active = active.into();
        s.providers.auto_fallback = fallback;
        s
    }

    #[test]
    fn chain_rules() {
        use Provider::*;
        let ok = |list: &'static [Provider]| move |p: Provider| list.contains(&p);
        assert_eq!(chain(&settings("gemini", false), false, ok(&[Gemini, Google])), [Gemini]);
        assert_eq!(chain(&settings("gemini", false), false, ok(&[Google])), [Google]);
        assert_eq!(chain(&settings("gemini", true), false, ok(&[Gemini, Google, LmStudio])), [Gemini, LmStudio, Google]);
        assert_eq!(chain(&settings("google", false), true, ok(&[Google, Gemini, Engine])), [Engine, Gemini]);
        assert!(chain(&settings("google", false), true, ok(&[Google])).is_empty());
    }

    #[test]
    fn rejects_runaway_output() {
        assert!(sane("abc", "xyz"));
        assert!(!sane("abc", "  "));
        assert!(!sane("abc", &"x".repeat(500)));
        assert_eq!(strip_label("DRAFT: hello"), "hello");
    }
}
