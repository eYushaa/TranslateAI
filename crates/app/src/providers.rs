//! Çeviri sağlayıcıları.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use serde_json::{json, Value};
use translateai_proto::{LlmRequest, Reply};
use ureq::http::Response;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
use ureq::{Agent, Body};

use crate::i18n::{t, tf};
use crate::prompts::{self, ContextItem, MAX_TRIM};
use crate::settings::{Endpoint, Settings};
use crate::sidecar::{Failure, Sidecar};
use crate::textproc::{chunk_text, translate_preserving};
use crate::win::{screen::Image, secrets};
use crate::{info, languages, paths, warn};

const GOOGLE_FREE: &str = "https://translate.googleapis.com/translate_a/single";
const GOOGLE_CLOUD: &str = "https://translation.googleapis.com/language/translate/v2";
/// Bağlam yetmediğinde denenecek pencere boyutları.
const CTX_STEPS: [u32; 4] = [4096, 8192, 16_384, 50_000];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Config,
    Unreachable,
    Timeout,
    Auth,
    Quota,
    ModelMissing,
    BadResponse,
    Blocked,
    /// Daha yeni bir istek geldiği için bilerek kesildi.
    Aborted,
}

#[derive(Debug, Clone)]
pub struct Error {
    pub kind: Kind,
    /// Kullanıcıya gösterilebilir ileti.
    pub message: String,
}

type Res<T> = Result<T, Error>;

fn err<T>(kind: Kind, message: String) -> Res<T> {
    Err(Error { kind, message })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provider {
    Engine,
    Google,
    LocalLlm,
    LmStudio,
    Gemini,
}

pub const ALL: [Provider; 5] = [Provider::Engine, Provider::LmStudio, Provider::LocalLlm, Provider::Gemini, Provider::Google];

/// Bir LLM çağrısı: bağlam sığmazsa sistem istemi daha kısa bağlamla yeniden kurulabilir.
pub struct Chat<'a> {
    pub system: &'a dyn Fn(usize) -> String,
    /// Yazıldıkça gelen, temizlenmiş ara metin (yalnızca yerel motor).
    pub live: Option<&'a dyn Fn(&str)>,
    pub user: &'a str,
    /// Yanıtın beklenen en büyük uzunluğu için temel alınan metin.
    pub basis: &'a str,
}

impl Provider {
    pub fn from_id(id: &str) -> Option<Self> {
        ALL.into_iter().find(|p| p.id() == id)
    }

    pub fn id(self) -> &'static str {
        match self {
            Provider::Engine => "translateai",
            Provider::Google => "google",
            Provider::LocalLlm => "local_llm",
            Provider::LmStudio => "lmstudio",
            Provider::Gemini => "gemini",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Provider::Engine => "TranslateAI Engine",
            Provider::Google => "Google Translate",
            Provider::LocalLlm => "OpenAI Compatible",
            Provider::LmStudio => "LM Studio",
            Provider::Gemini => "Google Gemini",
        }
    }

    pub fn secret_name(self) -> Option<&'static str> {
        match self {
            Provider::Engine => None,
            Provider::Google => Some("google_cloud_api_key"),
            Provider::LocalLlm => Some("local_llm_api_key"),
            Provider::LmStudio => Some("lmstudio_api_key"),
            Provider::Gemini => Some("gemini_api_key"),
        }
    }

    pub fn is_llm(self) -> bool {
        self != Provider::Google
    }

    /// Metin bu bilgisayardan dışarı çıkar mı?
    pub fn is_offsite(self) -> bool {
        matches!(self, Provider::Google | Provider::Gemini)
    }

    fn key(self) -> String {
        self.secret_name().and_then(secrets::get).unwrap_or_default()
    }

    fn endpoint(self, s: &Settings) -> &Endpoint {
        match self {
            Provider::LmStudio => &s.providers.lmstudio,
            Provider::Gemini => &s.providers.gemini,
            _ => &s.providers.local_llm,
        }
    }

    pub fn model(self, s: &Settings) -> String {
        match self {
            Provider::Engine => engine_model(s).and_then(|p| Some(p.file_name()?.to_string_lossy().into_owned())).unwrap_or_default(),
            Provider::Google => String::new(),
            p => p.endpoint(s).model.trim().trim_start_matches("models/").to_string(),
        }
    }

    pub fn is_configured(self, s: &Settings) -> bool {
        match self {
            Provider::Engine => ENGINE.available() && engine_model(s).is_some(),
            Provider::Google => !s.providers.google.use_cloud_api || !self.key().is_empty(),
            Provider::Gemini => !self.key().is_empty() && !self.model(s).is_empty(),
            _ => !self.endpoint(s).base_url.trim().is_empty() && !self.model(s).is_empty(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn translate(self, s: &Settings, text: &str, target: &str, source: &str, template: &str, context: &[ContextItem], live: Option<&dyn Fn(&str)>) -> Res<String> {
        if self == Provider::Google {
            return google_translate(s, text, target, source);
        }
        let template = if template.is_empty() { &s.languages.prompt } else { template };
        let system = |trim| prompts::system(template, target, source, context, trim);
        self.chat(s, &Chat { system: &system, live, user: text, basis: text })
    }

    pub fn chat(self, s: &Settings, chat: &Chat) -> Res<String> {
        if !self.is_configured(s) {
            return err(Kind::Config, tf("e_config", &[("name", self.label())]));
        }
        let out = match self {
            Provider::Engine => engine_chat(s, chat)?,
            Provider::Gemini => gemini_chat(s, chat)?,
            Provider::Google => return err(Kind::Config, t("e_no_llm")),
            _ => openai_chat(self, s, chat)?,
        };
        let out = prompts::clean(&out, chat.basis);
        if out.trim().is_empty() {
            return err(Kind::BadResponse, tf("e_empty_out", &[("name", self.label())]));
        }
        Ok(out)
    }

    pub fn list_models(self, s: &Settings) -> Res<Vec<String>> {
        let mut models: Vec<String> = match self {
            Provider::Engine => engine_models(),
            Provider::Google => Vec::new(),
            Provider::Gemini => {
                if self.key().is_empty() {
                    return err(Kind::Config, tf("e_config", &[("name", self.label())]));
                }
                let url = format!("{}/models?pageSize=200", self.base(s));
                let v = self.json(s, agent(s).get(url).header("x-goog-api-key", self.key()).call())?;
                v["models"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|m| m["supportedGenerationMethods"].as_array().is_some_and(|a| a.iter().any(|x| x == "generateContent")))
                    .filter_map(|m| Some(m["name"].as_str()?.trim_start_matches("models/").to_string()))
                    .collect()
            }
            _ => {
                let mut req = agent(s).get(format!("{}/models", self.base(s)));
                if !self.key().is_empty() {
                    req = req.header("Authorization", format!("Bearer {}", self.key()));
                }
                let v = self.json(s, req.call())?;
                v["data"].as_array().into_iter().flatten().filter_map(|m| Some(m["id"].as_str()?.to_string())).collect()
            }
        };
        models.sort_unstable();
        Ok(models)
    }

    /// Başarılıysa kısa bilgi iletisi döner.
    pub fn test(self, s: &Settings) -> Res<String> {
        let sample = match self {
            Provider::Gemini | Provider::LmStudio | Provider::LocalLlm => {
                let models = self.list_models(s)?;
                let model = self.model(s);
                if model.is_empty() || !models.contains(&model) {
                    return err(Kind::ModelMissing, tf("e_model", &[("name", self.label()), ("model", &model)]));
                }
                return Ok(tf("ok_models", &[("name", self.label()), ("n", &models.len().to_string())]));
            }
            _ => self.translate(s, "Merhaba dünya", "en", "tr", "", &[], None)?,
        };
        Ok(tf("ok_sample", &[("name", self.label()), ("text", sample.trim())]))
    }

    fn base(self, s: &Settings) -> String {
        self.endpoint(s).base_url.trim().trim_end_matches('/').to_string()
    }

    /// Ağ/HTTP hatalarını kullanıcı iletisine çevirir ve JSON gövdeyi döner.
    fn json(self, s: &Settings, result: Result<Response<Body>, ureq::Error>) -> Res<Value> {
        let name = ("name", self.label());
        let mut resp = result.map_err(|e| match e {
            ureq::Error::Timeout(_) => Error { kind: Kind::Timeout, message: tf("e_timeout", &[name]) },
            _ if self == Provider::LmStudio => Error { kind: Kind::Unreachable, message: tf("e_lmstudio", &[("url", &self.base(s))]) },
            _ => Error { kind: Kind::Unreachable, message: tf("e_unreachable", &[name]) },
        })?;
        let code = resp.status().as_u16();
        let body = resp.body_mut().with_config().limit(32 * 1024 * 1024).read_to_string().unwrap_or_default();
        if code < 400 {
            return serde_json::from_str(&body).or_else(|_| err(Kind::BadResponse, tf("e_bad", &[name])));
        }
        let low = body.to_lowercase();
        let model = self.model(s);
        if code == 429 || body.contains("RESOURCE_EXHAUSTED") {
            err(Kind::Quota, tf("e_quota", &[name]))
        } else if matches!(code, 401 | 403) || body.contains("API_KEY_INVALID") || low.contains("api key not valid") {
            err(Kind::Auth, tf("e_auth", &[name]))
        } else if matches!(code, 400 | 404) && (low.contains("model") || self == Provider::Gemini && code == 404) {
            err(Kind::ModelMissing, tf("e_model", &[name, ("model", &model)]))
        } else {
            err(Kind::BadResponse, tf("e_http", &[name, ("code", &code.to_string())]))
        }
    }
}

pub fn agent(s: &Settings) -> Agent {
    let tls = TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build();
    Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(s.providers.timeout_seconds)))
        .http_status_as_error(false)
        .max_redirects(0) // anahtar taşıyan istekler başka adrese yönlendirilmez
        .tls_config(tls)
        .build()
        .into()
}

// ---- Google Translate ---------------------------------------------------------

/// Google'ın beklediği dil kodu.
fn google_code(code: &str) -> String {
    match languages::normalize(code).as_str() {
        "he" => "iw".into(),
        c => c.into(),
    }
}

fn google_translate(s: &Settings, text: &str, target: &str, source: &str) -> Res<String> {
    let p = Provider::Google;
    if !p.is_configured(s) {
        return err(Kind::Config, tf("e_config", &[("name", p.label())]));
    }
    let (sl, tl) = (google_code(source), google_code(target));
    let agent = agent(s);
    let bad = || Error { kind: Kind::BadResponse, message: tf("e_bad", &[("name", p.label())]) };
    let call = |chunk: &str| -> Res<String> {
        if s.providers.google.use_cloud_api {
            let mut body = json!({"q": chunk, "target": tl, "format": "text"});
            if sl != "auto" {
                body["source"] = json!(sl);
            }
            let v = p.json(s, agent.post(GOOGLE_CLOUD).header("X-goog-api-key", p.key()).send_json(body))?;
            return v["data"]["translations"][0]["translatedText"].as_str().map(Into::into).ok_or_else(bad);
        }
        let req = agent.post(GOOGLE_FREE).query("client", "gtx").query("sl", &sl).query("tl", &tl).query("dt", "t");
        let v = p.json(s, req.send_form([("q", chunk)]))?;
        let parts = v[0].as_array().ok_or_else(bad)?;
        Ok(parts.iter().filter_map(|x| x[0].as_str()).collect())
    };
    translate_preserving(text, |part| {
        let out: Res<Vec<String>> = chunk_text(part, 4000).iter().map(|c| call(c)).collect();
        Ok(out?.join("\n"))
    })
}

// ---- OpenAI uyumlu ve Gemini ----------------------------------------------------

fn openai_chat(p: Provider, s: &Settings, chat: &Chat) -> Res<String> {
    let body = json!({
        "model": p.model(s),
        "messages": [{"role": "system", "content": (chat.system)(0)}, {"role": "user", "content": chat.user}],
        "temperature": 0,
        "stream": false,
    });
    let mut req = agent(s).post(format!("{}/chat/completions", p.base(s)));
    let key = p.key();
    if !key.is_empty() {
        req = req.header("Authorization", format!("Bearer {key}"));
    }
    let v = p.json(s, req.send_json(body))?;
    let msg = &v["choices"][0];
    if msg["finish_reason"] == "length" {
        return err(Kind::BadResponse, tf("e_truncated", &[("name", p.label())]));
    }
    msg["message"]["content"].as_str().map(Into::into).ok_or_else(|| Error { kind: Kind::BadResponse, message: tf("e_bad", &[("name", p.label())]) })
}

/// `parts`: Gemini içerik parçaları (metin ve/veya görüntü).
pub fn gemini_generate(s: &Settings, system: Option<String>, parts: Value) -> Res<String> {
    let p = Provider::Gemini;
    let name = ("name", p.label());
    let mut body = json!({"contents": [{"role": "user", "parts": parts}], "generationConfig": {"temperature": 0}});
    if let Some(sys) = system {
        body["systemInstruction"] = json!({"parts": [{"text": sys}]});
    }
    let url = format!("{}/models/{}:generateContent", p.base(s), p.model(s));
    let v = p.json(s, agent(s).post(url).header("x-goog-api-key", p.key()).send_json(body))?;
    let cand = &v["candidates"][0];
    let reason = cand["finishReason"].as_str().unwrap_or("");
    if v["promptFeedback"]["blockReason"].is_string() || matches!(reason, "SAFETY" | "PROHIBITED_CONTENT" | "BLOCKLIST") {
        return err(Kind::Blocked, tf("e_blocked", &[name]));
    }
    if reason == "MAX_TOKENS" {
        return err(Kind::BadResponse, tf("e_truncated", &[name]));
    }
    let Some(parts) = cand["content"]["parts"].as_array() else { return err(Kind::BadResponse, tf("e_bad", &[name])) };
    Ok(parts.iter().filter(|x| x["thought"] != true).filter_map(|x| x["text"].as_str()).collect())
}

fn gemini_chat(s: &Settings, chat: &Chat) -> Res<String> {
    gemini_generate(s, Some((chat.system)(0)), json!([{"text": chat.user}]))
}

// ---- Yerel GGUF motoru -------------------------------------------------------------

static ENGINE: Sidecar = Sidecar::new("translateai-llm.exe", &[]);
/// Hızlandırıcı (taslak) motoru çökerttiyse uygulama kapanana kadar kullanılmaz.
static NO_DRAFT: AtomicBool = AtomicBool::new(false);
/// Motorda şu an yüklü olan (model, bağlam, GPU katmanı).
static LOADED: Mutex<Option<(PathBuf, u32, i32)>> = Mutex::new(None);

/// Görüntü (mmproj) ve hızlandırıcı (mtp) dosyaları tek başına model değildir.
fn is_model(name: &str) -> bool {
    name.ends_with(".gguf") && !name.contains("mmproj") && !name.starts_with("mtp-")
}

/// Modeller dizinindeki `.gguf` dosyaları (bir alt dizin dahil), dizine göreli adlarıyla.
pub fn engine_models() -> Vec<String> {
    let root = paths::models_dir();
    let mut out = Vec::new();
    let mut scan = |dir: &std::path::Path, prefix: &str| -> Vec<PathBuf> {
        let mut dirs = Vec::new();
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if e.path().is_dir() {
                dirs.push(e.path());
            } else if is_model(&name.to_lowercase()) {
                out.push(format!("{prefix}{name}"));
            }
        }
        dirs
    };
    for d in scan(&root, "") {
        let prefix = format!("{}/", d.file_name().unwrap_or_default().to_string_lossy());
        scan(&d, &prefix);
    }
    out.sort_unstable();
    out
}

/// Seçili model; seçim boşsa ya da dosya silinmişse bulunan ilk model.
fn engine_model(s: &Settings) -> Option<PathBuf> {
    let root = paths::models_dir();
    let chosen = s.providers.translateai.model.trim();
    if !chosen.is_empty() && root.join(chosen).is_file() {
        return Some(root.join(chosen));
    }
    engine_models().first().map(|m| root.join(m))
}

pub fn stop_engine() {
    *LOADED.lock().unwrap_or_else(|e| e.into_inner()) = None;
    ENGINE.stop();
}

/// Süren yerel üretimi keser (dikte daha yeni bir taslak ürettiğinde).
pub fn abort_engine() {
    ENGINE.abort(|upto| LlmRequest::Abort { upto });
}

fn engine_error(f: Failure) -> Error {
    let name = ("name", Provider::Engine.label());
    let (kind, message) = match f {
        Failure::Missing => (Kind::Config, t("e_engine_missing")),
        Failure::Aborted => (Kind::Aborted, String::new()),
        Failure::Timeout => (Kind::Timeout, tf("e_timeout", &[name])),
        Failure::Crashed => (Kind::Unreachable, tf("e_engine_crash", &[name])),
        Failure::Overflow => (Kind::BadResponse, t("e_ctx_limit")),
        Failure::Engine(detail) => (Kind::BadResponse, tf("e_engine", &[name, ("detail", &detail)])),
    };
    Error { kind, message }
}

/// Çökmeden sonra: taslaksız bir kez daha denenmeli mi?
fn give_up_draft() -> bool {
    let first = !NO_DRAFT.swap(true, Ordering::Relaxed);
    if first {
        warn!("motor çöktü; hızlandırıcı kapatılıp yeniden deneniyor");
    }
    first
}

fn load_engine(path: &PathBuf, n_ctx: u32, gpu_layers: i32) -> Result<(), Failure> {
    let mut loaded = LOADED.lock().unwrap_or_else(|e| e.into_inner());
    let fresh = ENGINE.ensure()?;
    // Daha büyük bir pencere yüklüyse küçültmek için yeniden yüklenmez.
    if !fresh && loaded.as_ref().is_some_and(|(p, n, g)| p == path && *n >= n_ctx && *g == gpu_layers) {
        return Ok(());
    }
    *loaded = None;
    let id = ENGINE.next_id();
    let started = std::time::Instant::now();
    let load = |id, draft| {
        let req = LlmRequest::Load { id, path: path.to_string_lossy().into_owned(), n_ctx, gpu_layers, draft };
        ENGINE.request(id, &req, &[], Duration::from_secs(300))
    };
    let reply = match load(id, !NO_DRAFT.load(Ordering::Relaxed)) {
        Err(Failure::Crashed) if give_up_draft() => {
            ENGINE.ensure()?;
            load(ENGINE.next_id(), false)?
        }
        other => other?,
    };
    if let Reply::Loaded { device, .. } = reply {
        info!("model yüklendi device={device} n_ctx={n_ctx} ms={}", started.elapsed().as_millis());
    }
    *loaded = Some((path.clone(), n_ctx, gpu_layers));
    Ok(())
}

/// Modeli önceden yükler; dikte başlarken ilk cümle beklemez.
pub fn warm_engine(s: &Settings) {
    if let Some(path) = engine_model(s) {
        let _ = load_engine(&path, s.providers.translateai.n_ctx, s.providers.translateai.n_gpu_layers);
    }
}

fn engine_chat(s: &Settings, chat: &Chat) -> Res<String> {
    let cfg = &s.providers.translateai;
    let path = engine_model(s).ok_or_else(|| Error { kind: Kind::Config, message: t("translateai_no_models") })?;
    let mut n_ctx = cfg.n_ctx;
    let mut trim = 0;
    // CJK ve benzeri yazılarda harf başına birden çok belirteç düşebilir.
    let max_tokens = (chat.basis.chars().count() as u32).saturating_mul(3) + 256;
    let timeout = Duration::from_secs(s.providers.timeout_seconds.max(120));
    loop {
        load_engine(&path, n_ctx, cfg.n_gpu_layers).map_err(engine_error)?;
        let id = ENGINE.next_id();
        let req = LlmRequest::Chat { id, system: (chat.system)(trim), user: chat.user.into(), max_tokens, stream: chat.live.is_some() };
        let live = |text: &str| {
            let text = prompts::clean(text, chat.basis);
            if let Some(show) = chat.live.filter(|_| !text.trim().is_empty()) {
                show(&text);
            }
        };
        match ENGINE.request_live(id, &req, &[], timeout, &live) {
            Ok(Reply::Text { truncated: false, text, .. }) => return Ok(text),
            Ok(_) => return err(Kind::BadResponse, tf("e_truncated", &[("name", Provider::Engine.label())])),
            Err(Failure::Overflow) => {
                let bigger = CTX_STEPS.into_iter().map(|c| c.min(cfg.max_n_ctx)).find(|c| *c > n_ctx);
                match bigger {
                    Some(c) if cfg.auto_expand_ctx => n_ctx = c,
                    _ if cfg.dynamic_context_trim && trim < MAX_TRIM => trim += 1,
                    _ => return Err(engine_error(Failure::Overflow)),
                }
                info!("bağlam yetmedi: n_ctx={n_ctx} trim={trim}");
            }
            Err(Failure::Crashed) if give_up_draft() => {}
            Err(f) => return Err(engine_error(f)),
        }
    }
}

/// Görüntüdeki yazıyı okuyabilen kurulu model: önce seçili olan, yoksa görüntü dosyası bulunan ilk model.
pub fn reader_model(s: &Settings) -> Option<(PathBuf, PathBuf)> {
    let root = paths::models_dir();
    let all = engine_model(s).into_iter().chain(engine_models().into_iter().map(|m| root.join(m)));
    ENGINE.available().then(|| all.into_iter().find_map(|m| crate::llm_models::vision_file(&m).map(|v| (m, v)))).flatten()
}

/// Görüntüdeki yazıyı yerel modelle, bilgisayardan çıkarmadan okur.
pub fn engine_read(s: &Settings, image: &Image, prompt: &str) -> Res<String> {
    let (model, mmproj) = reader_model(s).ok_or_else(|| Error { kind: Kind::Config, message: t("ocr_local_missing") })?;
    let cfg = &s.providers.translateai;
    load_engine(&model, cfg.n_ctx, cfg.n_gpu_layers).map_err(engine_error)?;
    let id = ENGINE.next_id();
    let req = LlmRequest::Read {
        id,
        mmproj: mmproj.to_string_lossy().into_owned(),
        width: image.width,
        height: image.height,
        prompt: prompt.into(),
        max_tokens: 3000,
    };
    let rgb: Vec<u8> = image.bgra.chunks_exact(4).flat_map(|p| [p[2], p[1], p[0]]).collect();
    match ENGINE.request(id, &req, &rgb, Duration::from_secs(s.providers.timeout_seconds.max(120))) {
        // Sonu gelmeyen yineleme okuma değildir.
        Ok(Reply::Text { truncated: false, text, .. }) => Ok(prompts::clean(&text, "").trim().to_string()),
        Ok(_) => Ok(String::new()),
        Err(f) => Err(engine_error(f)),
    }
}

/// Büyük dosya indirmeleri: toplam süre sınırı yok, model barındırıcısının yönlendirmeleri izlenir.
pub fn download_agent() -> Agent {
    let tls = TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build();
    Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(20)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .https_only(true)
        .tls_config(tls)
        .build()
        .into()
}
