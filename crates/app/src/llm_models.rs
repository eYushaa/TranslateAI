//! Çeviri (GGUF) modelleri: önerilen katalog, indirme, LM Studio'daki dosyaları kullanma ve hızlandırıcılar.

use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::download::{exclusive, failed, fetch, Remote};
use crate::i18n::t;
use crate::paths::models_dir;
use crate::providers::{engine_models, stop_engine};
use crate::info;

struct Known {
    /// `models/` içindeki klasör; hızlandırıcı dosyası modelin yanında durur.
    dir: &'static str,
    name: &'static str,
    /// Açıklama metninin anahtarı.
    note: &'static str,
    model: Remote,
    booster: Option<&'static Remote>,
}

const E2B: Remote = Remote {
    path: "unsloth/gemma-4-E2B-it-qat-GGUF/resolve/66a399f68ddd113b06dff02fca9523e55465d11d/mtp-gemma-4-E2B-it.gguf",
    bytes: 59_235_648,
    sha256: "586f2460b909008640981ec34060aa864e03c144fbabfb3173c4335087e4aae0",
};
const E4B: Remote = Remote {
    path: "unsloth/gemma-4-E4B-it-qat-GGUF/resolve/8c5a9e4fd5482e2be20fe0bf013b4c262a8f4265/mtp-gemma-4-E4B-it.gguf",
    bytes: 59_678_016,
    sha256: "423074e537504b4f9ec5eafed5c639fac82c96631626efccacdd3c4039b20605",
};

/// Görüntü okuma dosyaları (mmproj). Index-Translate 2B'ninki Arapça ve İbranicede uydurduğu için kullanılmaz.
const EYES_E2B: Remote = Remote {
    path: "unsloth/gemma-4-E2B-it-qat-GGUF/resolve/66a399f68ddd113b06dff02fca9523e55465d11d/mmproj-F16.gguf",
    bytes: 985_654_080,
    sha256: "13c8966d1635d02e6727f27402880614906fa291850c07feda18dbcddf2291b6",
};
const EYES_E4B: Remote = Remote {
    path: "unsloth/gemma-4-E4B-it-qat-GGUF/resolve/8c5a9e4fd5482e2be20fe0bf013b4c262a8f4265/mmproj-F16.gguf",
    bytes: 990_372_672,
    sha256: "6a255159ee4b01b304f633a57f017dd7d5a69d30fff52abb2614bf0813cef034",
};

/// İlk sıradaki önerilir.
const CATALOG: [Known; 6] = [
    Known {
        dir: "index-translate-2b",
        name: "Index-Translate 2B",
        note: "m_index",
        model: Remote {
            path: "IndexTeam/Index-Translate-2B-GGUF/resolve/3a0eca6ce931d88d00614d427ab3ed8ff0743902/Index-Translate-2B.Q4_K_M.gguf",
            bytes: 1_312_164_352,
            sha256: "044b313d29342bd3b2c77cbb64023ca0d209bd9b3247763f9d162767ef2d746a",
        },
        booster: None, // hızlandırıcı katman dosyanın içinde
    },
    Known {
        dir: "gemma-4-e2b",
        name: "Gemma 4 E2B",
        note: "m_e2b",
        model: Remote {
            path: "unsloth/gemma-4-E2B-it-qat-GGUF/resolve/66a399f68ddd113b06dff02fca9523e55465d11d/gemma-4-E2B-it-qat-UD-Q4_K_XL.gguf",
            bytes: 2_620_370_976,
            sha256: "e531007218dfab990486a5de7676a6932d6ea8dea233d1f698d7c21cf8a16889",
        },
        booster: Some(&E2B),
    },
    Known {
        dir: "gemma-4-e4b",
        name: "Gemma 4 E4B",
        note: "m_e4b",
        model: Remote {
            path: "unsloth/gemma-4-E4B-it-qat-GGUF/resolve/8c5a9e4fd5482e2be20fe0bf013b4c262a8f4265/gemma-4-E4B-it-qat-UD-Q4_K_XL.gguf",
            bytes: 4_215_695_776,
            sha256: "df0fd4ee07072c607c29a0a1cb4f98918426cca12f45a2776bdd6ee6d09a4de3",
        },
        booster: Some(&E4B),
    },
    Known {
        dir: "translate-gemma-4-sub-e2b",
        name: "Translate Gemma 4 sub-E2B",
        note: "m_sub",
        model: Remote {
            path: "17slever17/translate-gemma-4-sub-e2b-GGUF/resolve/dc7285667d34af7679d4d6b824d6565e7b69ec84/translate_gemma4_sub-E2B-Q4_K_XL.gguf",
            bytes: 3_184_494_816,
            sha256: "ade14eaefcd3f70051f87a359b48e284b456d757b3d63ce7c8b397991b5b9d8d",
        },
        booster: Some(&Remote {
            path: "17slever17/translate-gemma-4-sub-e2b-GGUF/resolve/dc7285667d34af7679d4d6b824d6565e7b69ec84/mtp-gemma-4-E2B-it.gguf",
            bytes: 77_919_328,
            sha256: "a83e3318c0ed6cf7db9f856b7fd2d8cca8b2101efe6bf71160dce28afb7f1d46",
        }),
    },
    Known {
        dir: "hy-mt3-1.8b",
        name: "Hy-MT3 1.8B",
        note: "m_hymt",
        model: Remote {
            path: "tencent/Hy-MT3-1.8B-GGUF/resolve/02969629feae5b30a9c084179517a5de188f8862/Hy-MT3-1.8B-Q4_K_M.gguf",
            bytes: 1_348_432_160,
            sha256: "bae6e591103654ff43ef0de7d1492f6e6df1f955505f6bb2cc52e86fc399a942",
        },
        booster: None,
    },
    Known {
        dir: "qwen3.5-0.8b",
        name: "Qwen3.5 0.8B",
        note: "m_qwen",
        model: Remote {
            path: "prithivMLmods/Qwen3.5-0.8B-MTP-GGUF/resolve/e84039e503be9c81c5bfe3f0b0d00a7636894d9d/Qwen3.5-0.8B.Q4_K_M.gguf",
            bytes: 541_903_680,
            sha256: "5299ead9d218984b28aba772079104c3a2d422f579fc02d7b54a5029db515e00",
        },
        booster: None,
    },
];

impl Known {
    fn id(&self) -> String {
        format!("{}/{}", self.dir, self.model.file())
    }
}

#[derive(Serialize)]
pub struct Entry {
    /// `models/` dizinine göreli ad (ayarlarda saklanan değer).
    file: String,
    name: String,
    note: Option<&'static str>,
    bytes: u64,
    installed: bool,
    recommended: bool,
    /// Dosya LM Studio'da hazır; indirmeden eklenebilir.
    local: bool,
    /// Henüz eklenmemiş hızlandırıcının boyutu.
    booster: Option<u64>,
}

fn is_booster(name: &str) -> bool {
    name.to_lowercase().starts_with("mtp-")
}

#[derive(Clone, Copy, PartialEq)]
enum Gemma {
    E2B,
    E4B,
}

/// Dosya adından Gemma 4 E2B/E4B mi? Katalogdaki küçültülmüş "sub" modelin yapısı farklıdır.
fn gemma(file: &str) -> Option<Gemma> {
    let n = file.rsplit('/').next()?.to_lowercase().replace(['_', ' '], "-");
    if n.contains("sub-e") || !(n.contains("gemma-4") || n.contains("gemma4")) {
        None
    } else if n.contains("e4b") {
        Some(Gemma::E4B)
    } else if n.contains("e2b") {
        Some(Gemma::E2B)
    } else {
        None
    }
}

/// Modele uyan hızlandırıcı. Kullanıcının kendi Gemma 4 dosyaları adından tanınır; motor uyumu ayrıca denetler.
fn booster_for(file: &str) -> Option<&'static Remote> {
    if let Some(k) = CATALOG.iter().find(|k| k.id() == file) {
        return k.booster;
    }
    gemma(file).map(|g| if g == Gemma::E4B { &E4B } else { &E2B })
}

/// Modelin yanına konan görüntü dosyasının adı; aynı klasörde birden çok model durabilir.
fn eyes_path(model: &Path) -> PathBuf {
    model.with_file_name(format!("mmproj-{}.gguf", model.file_stem().unwrap_or_default().to_string_lossy()))
}

/// Modelin görüntü okuma dosyası kuruluysa yolu.
pub fn vision_file(model: &Path) -> Option<PathBuf> {
    Some(eyes_path(model)).filter(|p| p.is_file())
}

/// LM Studio'da aynı modelin yanında duran görüntü dosyası.
fn studio_eyes(bytes: u64, studio: &[(PathBuf, u64)]) -> Option<PathBuf> {
    let dir = studio.iter().find(|(p, n)| *n == bytes && gemma(&file_name(p)).is_some())?.0.parent()?;
    let found = std::fs::read_dir(dir).ok()?.flatten().map(|e| e.path());
    found.into_iter().find(|p| file_name(p).to_lowercase().starts_with("mmproj") && p.extension().is_some_and(|x| x == "gguf"))
}

#[derive(Serialize)]
pub struct Eyes {
    /// Okumaya hazır model.
    ready: Option<String>,
    /// Okuma eklenebilecek kurulu model.
    file: Option<String>,
    bytes: u64,
    /// LM Studio'da hazır; indirme gerekmez.
    local: bool,
}

/// Ekrandan okuma için yerel modelin durumu. `current`: seçili model.
pub fn eyes(ready: Option<PathBuf>, current: &str) -> Eyes {
    let root = models_dir();
    let mut models = engine_models();
    models.sort_by_key(|m| m != current);
    let studio = lm_studio();
    let offer = models.iter().find_map(|m| {
        let own = studio_eyes(length(&root.join(m)), &studio).map(|p| (length(&p), true));
        own.or_else(|| gemma(m).map(|g| (if g == Gemma::E4B { EYES_E4B.bytes } else { EYES_E2B.bytes }, false))).map(|(n, l)| (m.clone(), n, l))
    });
    let (bytes, local) = offer.as_ref().map_or((0, false), |o| (o.1, o.2));
    Eyes { ready: ready.map(|p| p.file_stem().unwrap_or_default().to_string_lossy().into_owned()), file: offer.map(|o| o.0), bytes, local }
}

/// Kurulu modele görüntü okuma dosyasını ekler.
pub fn add_eyes(file: &str, progress: impl Fn(u64, u64)) -> Result<(), String> {
    exclusive(|| {
        if !engine_models().iter().any(|m| m == file) {
            return Err(t("e_download"));
        }
        let model = models_dir().join(file);
        let dest = eyes_path(&model);
        if dest.is_file() {
            return Ok(());
        }
        if let Some(src) = studio_eyes(length(&model), &lm_studio()) {
            return link(&src, &dest);
        }
        let remote = match gemma(file).ok_or_else(|| t("e_download"))? {
            Gemma::E4B => &EYES_E4B,
            Gemma::E2B => &EYES_E2B,
        };
        fetch(remote, &dest, &|done| progress(done, remote.bytes))
    })
}

/// Eklenmemiş hızlandırıcı ve konacağı yer.
fn missing_booster(root: &Path, file: &str) -> Option<(&'static Remote, PathBuf)> {
    let remote = booster_for(file)?;
    let dest = root.join(file).parent()?.join(remote.file());
    (!dest.is_file()).then_some((remote, dest))
}

fn length(path: &Path) -> u64 {
    std::fs::metadata(path).map_or(0, |m| m.len())
}

/// LM Studio'nun model klasöründeki GGUF dosyaları: `sahip/depo/dosya`.
fn lm_studio() -> Vec<(PathBuf, u64)> {
    fn walk(dir: &Path, depth: u8, out: &mut Vec<(PathBuf, u64)>) {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let (path, name) = (e.path(), e.file_name().to_string_lossy().to_lowercase());
            if path.is_dir() {
                if depth > 0 {
                    walk(&path, depth - 1, out);
                }
            } else if name.ends_with(".gguf") && !is_booster(&name) && !["mmproj", "embed", "-of-0"].iter().any(|x| name.contains(x)) {
                out.push((path.clone(), length(&path)));
            }
        }
    }
    let mut out = Vec::new();
    if let Some(home) = std::env::var_os("USERPROFILE") {
        walk(&Path::new(&home).join(".lmstudio").join("models"), 2, &mut out);
    }
    out.sort();
    out
}

fn file_name(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

pub fn list() -> Vec<Entry> {
    let root = models_dir();
    let have: Vec<(String, u64)> = engine_models().into_iter().map(|f| { let n = length(&root.join(&f)); (f, n) }).collect();
    let studio = lm_studio();
    entries(&root, &have, &studio)
}

/// Bir dosya bayt boyutundan tanınır: adı değişmiş ya da bağlanmış kopyalar iki kez listelenmez.
fn entries(root: &Path, have: &[(String, u64)], studio: &[(PathBuf, u64)]) -> Vec<Entry> {
    let known = |bytes: u64| CATALOG.iter().find(|k| k.model.bytes == bytes);
    let mut out: Vec<Entry> = have
        .iter()
        .map(|(file, bytes)| {
            let k = known(*bytes);
            Entry {
                name: k.map_or_else(|| file.trim_end_matches(".gguf").rsplit('/').next().unwrap_or(file).into(), |k| k.name.into()),
                note: k.map(|k| k.note),
                bytes: *bytes,
                installed: true,
                recommended: k.is_some_and(|k| k.dir == CATALOG[0].dir),
                local: false,
                booster: missing_booster(root, file).map(|(r, _)| r.bytes),
                file: file.clone(),
            }
        })
        .collect();
    let installed = |bytes: u64| have.iter().any(|(_, n)| *n == bytes);
    out.extend(CATALOG.iter().filter(|k| !installed(k.model.bytes)).map(|k| Entry {
        file: k.id(),
        name: k.name.into(),
        note: Some(k.note),
        bytes: k.model.bytes,
        installed: false,
        recommended: k.dir == CATALOG[0].dir,
        local: studio.iter().any(|(_, n)| *n == k.model.bytes),
        booster: None,
    }));
    out.extend(studio.iter().filter(|(_, n)| !installed(*n) && known(*n).is_none()).map(|(path, bytes)| Entry {
        file: file_name(path),
        name: file_name(path).trim_end_matches(".gguf").into(),
        note: None,
        bytes: *bytes,
        installed: false,
        recommended: false,
        local: true,
        booster: None,
    }));
    out
}

/// LM Studio'daki dosyayı yer kaplamadan bağlar; başka diskteyse kopyalar. LM Studio'nun dosyasına dokunulmaz.
fn link(src: &Path, dest: &Path) -> Result<(), String> {
    if let Some(dir) = dest.parent() {
        std::fs::create_dir_all(dir).map_err(failed)?;
    }
    if std::fs::hard_link(src, dest).is_err() {
        let part = dest.with_extension("part");
        let copied = std::fs::copy(src, &part).and_then(|_| std::fs::rename(&part, dest));
        if let Err(e) = copied {
            let _ = std::fs::remove_file(&part);
            return Err(failed(e));
        }
    }
    info!("LM Studio modeli eklendi {}", file_name(dest));
    Ok(())
}

/// Listedeki modeli ekler: LM Studio'da varsa bağlar, yoksa (varsa hızlandırıcısıyla) indirir.
pub fn add(file: &str, progress: impl Fn(u64, u64)) -> Result<(), String> {
    exclusive(|| {
        let root = models_dir();
        let studio = lm_studio();
        let Some(k) = CATALOG.iter().find(|k| k.id() == file) else {
            let (src, _) = studio.iter().find(|(p, _)| file_name(p) == file).ok_or_else(|| t("e_download"))?;
            let dest = root.join(file);
            return if dest.exists() { Ok(()) } else { link(src, &dest) };
        };
        let dest = root.join(k.dir).join(k.model.file());
        if let Some((src, _)) = studio.iter().find(|(_, n)| *n == k.model.bytes) {
            return link(src, &dest);
        }
        let total = k.model.bytes + k.booster.map_or(0, |b| b.bytes);
        fetch(&k.model, &dest, &|done| progress(done, total))?;
        if let Some((b, dest)) = missing_booster(&root, file) {
            // Model tek başına da çalışır; hızlandırıcı sonradan da eklenebilir.
            let _ = fetch(b, &dest, &|done| progress(k.model.bytes + done, total));
        }
        Ok(())
    })
}

/// Kurulu modele hızlandırıcısını ekler.
pub fn boost(file: &str, progress: impl Fn(u64, u64)) -> Result<(), String> {
    exclusive(|| {
        let known = engine_models().iter().any(|m| m == file);
        let (remote, dest) = missing_booster(&models_dir(), file).filter(|_| known).ok_or_else(|| t("e_download"))?;
        fetch(remote, &dest, &|done| progress(done, remote.bytes))?;
        stop_engine(); // sonraki çeviride hızlandırıcıyla açılır
        Ok(())
    })
}

pub fn delete(file: &str) -> Result<(), String> {
    // Yalnızca listedeki adlar kabul edilir, yol değil.
    if !engine_models().iter().any(|m| m == file) {
        return Err(t("e_download"));
    }
    stop_engine();
    let path = models_dir().join(file);
    std::fs::remove_file(&path).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(eyes_path(&path)); // LM Studio'daki asıl dosya kalır
    // Katalog klasöründe yalnızca bizim indirdiğimiz hızlandırıcı kalır; o da silinir.
    if let Some(k) = CATALOG.iter().find(|k| k.id() == file) {
        if let (Some(b), Some(dir)) = (k.booster, path.parent()) {
            let _ = std::fs::remove_file(dir.join(b.file()));
            let _ = std::fs::remove_dir(dir); // boş değilse silinmez
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_is_consistent() {
        let all = CATALOG.iter().map(|k| &k.model).chain(CATALOG.iter().filter_map(|k| k.booster)).chain([&E4B, &E2B, &EYES_E4B, &EYES_E2B]);
        for r in all {
            assert_eq!(r.sha256.len(), 64, "{}", r.path);
            assert_eq!(r.path.split('/').count(), 5, "{}", r.path);
            assert_eq!(r.path.split('/').nth(3).unwrap().len(), 40, "{}", r.path);
        }
        assert!(CATALOG.iter().all(|k| k.booster.is_none_or(|b| is_booster(b.file()))));
        assert!(CATALOG.iter().all(|k| !is_booster(k.model.file()) && !t(k.note).is_empty()));
    }

    #[test]
    fn booster_is_offered_for_own_gemma_files() {
        assert_eq!(booster_for("gemma-4-e4b.gguf").unwrap().bytes, E4B.bytes);
        assert_eq!(booster_for("x/Gemma_4_E2B-it-Q8_0.gguf").unwrap().bytes, E2B.bytes);
        assert!(booster_for("Gemma4-12B-QAT-Q4_K_M.gguf").is_none());
        assert!(booster_for("gemma-3n-e4b.gguf").is_none());
        assert_eq!(booster_for(&CATALOG[3].id()).unwrap().bytes, CATALOG[3].booster.unwrap().bytes);
    }

    #[test]
    fn reading_file_belongs_to_one_model() {
        let dir = tempfile::tempdir().unwrap();
        let model = dir.path().join("gemma-4-e4b.gguf");
        assert!(vision_file(&model).is_none());
        std::fs::write(dir.path().join("mmproj-gemma-4-e4b.gguf"), b"x").unwrap();
        assert!(vision_file(&model).is_some() && vision_file(&dir.path().join("index.gguf")).is_none());
        // LM Studio: aynı boydaki modelin klasöründen alınır, Gemma olmayanlarınki kullanılmaz.
        let studio = [(model.clone(), 5u64), (dir.path().join("Index-Translate-2B.gguf"), 6)];
        assert!(studio_eyes(5, &studio).is_some() && studio_eyes(6, &studio).is_none() && studio_eyes(7, &studio).is_none());
    }

    #[test]
    fn lists_installed_catalog_and_lm_studio_once() {
        let root = tempfile::tempdir().unwrap();
        let index = CATALOG[0].model.bytes;
        let have = [("benim.gguf".to_owned(), 7u64), (CATALOG[0].id(), index)];
        let studio = [(PathBuf::from("C:/lm/a/b/i.gguf"), index), ("C:/lm/a/b/baska.gguf".into(), 9), ("C:/lm/a/b/s.gguf".into(), CATALOG[3].model.bytes)];
        let e = entries(root.path(), &have, &studio);
        assert_eq!(e.len(), 1 + CATALOG.len() + 1);
        assert!(e[1].installed && e[1].recommended && e[1].name == CATALOG[0].name);
        assert!(e.iter().any(|x| x.name == CATALOG[3].name && x.local && !x.installed));
        assert_eq!(e.last().unwrap().file, "baska.gguf");
    }

    #[test]
    fn linking_keeps_the_original() {
        let dir = tempfile::tempdir().unwrap();
        let (src, dest) = (dir.path().join("a.gguf"), dir.path().join("m/x/b.gguf"));
        std::fs::write(&src, b"abc").unwrap();
        link(&src, &dest).unwrap();
        std::fs::remove_file(&dest).unwrap();
        assert_eq!(std::fs::read(&src).unwrap(), b"abc");
    }
}
