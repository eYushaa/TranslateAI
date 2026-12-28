//! Metin koruma yardımcıları: satır düzeni, girintiler, kod, URL ve e-posta çeviri sırasında bozulmaz.

use std::sync::OnceLock;

use regex::Regex;

/// Çok satırlı kod blokları; metni böler.
fn fence_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?s)```.*?```").expect("sabit desen"))
}

/// Cümle içinde geçen, çevrilmeyecek parçalar.
fn inline_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r#"(?x)
            `[^`\n]+`                              # satır içi kod
            | \b(?:https?://|www\.)[^\s<>"')]+     # URL
            | [\w.+\-]+@[\w\-]+(?:\.[\w\-]+)+      # e-posta
            | \B@[\w.]{2,}                         # kullanıcı adı
            "#,
        )
        .expect("sabit desen")
    })
}

/// (korunacak mı, parça) sırası.
fn split<'a>(re: &Regex, text: &'a str) -> Vec<(bool, &'a str)> {
    let mut out = Vec::new();
    let mut pos = 0;
    for m in re.find_iter(text) {
        // Cümlenin noktası bağlantıya ya da ada ait değildir.
        let end = m.start() + m.as_str().trim_end_matches(['.', ',', ';', ':', '!', '?']).len();
        out.extend([(false, &text[pos..m.start()]), (true, &text[m.start()..end])]);
        pos = end;
    }
    out.push((false, &text[pos..]));
    out
}

fn has_letters(s: &str) -> bool {
    s.chars().any(char::is_alphabetic)
}

/// Baştaki boşluk, metin, sondaki boşluk.
fn edges(s: &str) -> (&str, &str, &str) {
    let core = s.trim();
    let start = s.len() - s.trim_start().len();
    (&s[..start], core, &s[start + core.len()..])
}

/// Çevrilecek satır. Korunacak parçaların yerinde `[[n]]` işaretleri durur; böylece cümle bölünmez.
struct Job<'a> {
    line: &'a str,
    masked: String,
    first: usize,
    kept: Vec<&'a str>,
}

impl Job<'_> {
    /// İşaretleri özgün parçalarla değiştirir; eksik, fazla ya da yinelenen işaret varsa `None`.
    fn restore(&self, out: &str) -> Option<String> {
        static RE: OnceLock<Regex> = OnceLock::new();
        if self.kept.is_empty() {
            return Some(out.into());
        }
        let mark = RE.get_or_init(|| Regex::new(r"\[\[\s*(\d+)\s*\]\]").expect("sabit desen"));
        let mut seen = vec![0; self.kept.len()];
        let text = mark.replace_all(out, |c: &regex::Captures| {
            let i = c[1].parse::<usize>().ok().and_then(|n| n.checked_sub(self.first)).filter(|i| *i < seen.len());
            i.map_or_else(|| c[0].to_string(), |i| {
                seen[i] += 1;
                self.kept[i].to_string()
            })
        });
        seen.iter().all(|n| *n == 1).then(|| text.into_owned())
    }
}

enum Piece<'a> {
    Keep(&'a str),
    /// Satırlar: (baştaki boşluk, metin, sondaki boşluk, iş sırası)
    Lines(Vec<(&'a str, &'a str, &'a str, Option<usize>)>),
}

/// `translate` çok satırlı bir metni çevirir; kod, bağlantı, e-posta ve kullanıcı adları ona hiç gönderilmez.
/// Satır sayısı tutmazsa satırlar tek tek, işaretler bozulursa o satır parça parça çevrilir.
pub fn translate_preserving<E>(text: &str, mut translate: impl FnMut(&str) -> Result<String, E>) -> Result<String, E> {
    let mut jobs: Vec<Job> = Vec::new();
    let mut pieces = Vec::new();
    let mut marks = 0;

    for (protected, chunk) in split(fence_re(), text) {
        if protected || chunk.trim().is_empty() {
            pieces.push(Piece::Keep(chunk));
            continue;
        }
        let lines = chunk
            .split('\n')
            .map(|line| {
                let (lead, core, trail) = edges(line);
                let mut job = Job { line: core, masked: String::new(), first: marks, kept: Vec::new() };
                let mut letters = false;
                for (protected, part) in split(inline_re(), core) {
                    if protected {
                        job.masked += &format!("[[{}]]", job.first + job.kept.len());
                        job.kept.push(part);
                    } else {
                        letters |= has_letters(part);
                        job.masked += part;
                    }
                }
                // Çevrilecek harf içermeyen satırlar (emoji, sayı, noktalama, yalnız bağlantı) olduğu gibi kalır.
                let index = letters.then(|| {
                    marks += job.kept.len();
                    jobs.push(job);
                    jobs.len() - 1
                });
                (lead, core, trail, index)
            })
            .collect();
        pieces.push(Piece::Lines(lines));
    }
    if jobs.is_empty() {
        return Ok(text.into());
    }

    let whole = translate(&jobs.iter().map(|j| j.masked.as_str()).collect::<Vec<_>>().join("\n"))?;
    let mut out: Vec<String> = whole.split('\n').map(Into::into).collect();
    if out.len() != jobs.len() {
        out = jobs.iter().map(|j| translate(&j.masked)).collect::<Result<_, _>>()?;
    }
    for (job, out) in jobs.iter().zip(&mut out) {
        // Metnin kendisinde `[[` varsa işaretlerle karışabilir.
        *out = match job.restore(out).filter(|_| job.kept.is_empty() || !job.line.contains("[[")) {
            Some(text) => text,
            None => in_parts(job.line, &mut translate)?,
        };
    }

    let mut result = String::with_capacity(text.len());
    for piece in pieces {
        match piece {
            Piece::Keep(s) => result.push_str(s),
            Piece::Lines(lines) => {
                for (i, (lead, core, trail, job)) in lines.into_iter().enumerate() {
                    if i > 0 {
                        result.push('\n');
                    }
                    result.push_str(lead);
                    result.push_str(job.map_or(core, |j| out[j].trim()));
                    result.push_str(trail);
                }
            }
        }
    }
    Ok(result)
}

/// Yedek yol: korunacak parçaların arasındaki metinler ayrı ayrı çevrilir.
fn in_parts<E>(line: &str, translate: &mut impl FnMut(&str) -> Result<String, E>) -> Result<String, E> {
    let mut result = String::new();
    for (protected, part) in split(inline_re(), line) {
        if protected || !has_letters(part) {
            result.push_str(part);
        } else {
            let (lead, core, trail) = edges(part);
            result += &format!("{lead}{}{trail}", translate(core)?.trim());
        }
    }
    Ok(result)
}

/// Metni satır (gerekirse cümle/boşluk) sınırlarında en çok `limit` karakterlik parçalara böler.
/// Parçalar arasındaki satır sonu düşer; çağıran `\n` ile birleştirir.
pub fn chunk_text(text: &str, limit: usize) -> Vec<String> {
    let mut chunks = Vec::new();
    let mut current = String::new();
    let mut started = false;
    for line in text.split('\n') {
        let mut line = line;
        while line.chars().count() > limit {
            let end = line.char_indices().nth(limit).map_or(line.len(), |(i, _)| i);
            let head = &line[..end];
            let cut = head.rfind(". ").or_else(|| head.rfind(' ')).filter(|c| *c > 0).map_or(end, |c| c + 1);
            if started {
                chunks.push(std::mem::take(&mut current));
                started = false;
            }
            chunks.push(line[..cut].to_string());
            line = &line[cut..];
        }
        if started && current.chars().count() + 1 + line.chars().count() > limit {
            chunks.push(std::mem::take(&mut current));
            started = false;
        }
        if started {
            current.push('\n');
        }
        current.push_str(line);
        started = true;
    }
    chunks.push(current);
    chunks
}

#[cfg(test)]
mod tests {
    use super::*;

    fn upper(text: &str) -> String {
        translate_preserving::<()>(text, |s| Ok(s.to_uppercase())).unwrap()
    }

    #[test]
    fn keeps_layout_and_protected_parts() {
        assert_eq!(upper("  abc \n\n12 😀\n\tdef"), "  ABC \n\n12 😀\n\tDEF");
        assert_eq!(upper("bak https://a.b/c?d=e ve x@y.com"), "BAK https://a.b/c?d=e VE x@y.com");
        assert_eq!(upper("merhaba @ahmet_k `kod x` son"), "MERHABA @ahmet_k `kod x` SON");
        assert_eq!(upper("```\nlet a;\n```"), "```\nlet a;\n```");
        assert_eq!(upper("a\r\nb"), "A\r\nB");
    }

    #[test]
    fn sentence_stays_whole_around_protected_parts() {
        let mut sent = Vec::new();
        let out = translate_preserving::<()>("sor @mehmet, bak https://a.b/not.\n@ali\ngit `x y`", |s| {
            sent.push(s.to_string());
            // Söz dizimi değişir: işaret başa geçer.
            Ok("[[1]] adresine bak, [[ 0 ]] sor.\n[[2]] git".into())
        });
        assert_eq!(sent, ["sor [[0]], bak [[1]].\ngit [[2]]"]);
        assert_eq!(out.unwrap(), "https://a.b/not adresine bak, @mehmet sor.\n@ali\n`x y` git");
    }

    #[test]
    fn broken_marks_fall_back_to_parts() {
        for bad in ["a b", "a [[0]] [[0]] b", "a [[7]] b"] {
            let out = translate_preserving::<()>("a x@y.com b", |s| Ok(if s.contains("[[") { bad.into() } else { s.to_uppercase() }));
            assert_eq!(out.unwrap(), "A x@y.com B", "{bad}");
        }
        assert_eq!(upper("dizi[[0]] ve @ali_k"), "DIZI[[0]] VE @ali_k");
    }

    #[test]
    fn falls_back_to_line_by_line() {
        let mut calls = 0;
        let out = translate_preserving::<()>("a\nb", |s| {
            calls += 1;
            Ok(if s.contains('\n') { "tek satır".into() } else { s.to_uppercase() })
        });
        assert_eq!(out.unwrap(), "A\nB");
        assert_eq!(calls, 3);
    }

    #[test]
    fn chunks_respect_limit() {
        let c = chunk_text(&format!("{}\n{}", "a".repeat(5), "b".repeat(5)), 8);
        assert_eq!(c, ["aaaaa", "bbbbb"]);
        let c = chunk_text("bir iki üç dört beş", 8);
        assert!(c.iter().all(|x| x.chars().count() <= 8), "{c:?}");
        assert_eq!(c.concat(), "bir iki üç dört beş");
        assert_eq!(chunk_text("a\nb", 100), ["a\nb"]);
    }
}
