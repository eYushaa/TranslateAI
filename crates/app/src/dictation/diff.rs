//! Düzeltilen kelimeleri vurgulamak için kelime düzeyinde karşılaştırma.

use serde::Serialize;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Piece {
    pub text: String,
    pub changed: bool,
}

/// `new` metnini, `old` içinde bulunmayan kelimeler işaretli olacak şekilde parçalara ayırır.
pub fn mark_changes(old: &str, new: &str) -> Vec<Piece> {
    // Boşlukla ayrılmayan yazılarda harf harf karşılaştırılır.
    let by_char = !new.contains(' ') && new.chars().count() > 3;
    let split = |s: &str| -> Vec<String> {
        if by_char { s.chars().map(String::from).collect() } else { s.split_whitespace().map(Into::into).collect() }
    };
    let (a, b) = (split(old), split(new));
    let mut lcs = vec![vec![0u16; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            lcs[i][j] = if a[i] == b[j] { lcs[i + 1][j + 1] + 1 } else { lcs[i + 1][j].max(lcs[i][j + 1]) };
        }
    }
    let mut out: Vec<Piece> = Vec::new();
    let (mut i, mut j) = (0, 0);
    while j < b.len() {
        let same = i < a.len() && a[i] == b[j];
        if !same && i < a.len() && lcs[i + 1][j] >= lcs[i][j + 1] {
            i += 1;
            continue;
        }
        let sep = if by_char || j == 0 { "" } else { " " };
        match out.last_mut() {
            Some(p) if p.changed != same => p.text += &format!("{sep}{}", b[j]),
            last => {
                if let Some(p) = last {
                    p.text += sep;
                }
                out.push(Piece { text: b[j].clone(), changed: !same });
            }
        }
        i += same as usize;
        j += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_only_changed_words() {
        let p = mark_changes("I go to the school yesterday", "I went to school yesterday");
        assert_eq!(p.iter().map(|x| x.text.as_str()).collect::<String>(), "I went to school yesterday");
        assert_eq!(p.iter().filter(|x| x.changed).map(|x| x.text.trim()).collect::<Vec<_>>(), ["went"]);
        assert!(mark_changes("aynı metin", "aynı metin").iter().all(|x| !x.changed));
        assert_eq!(mark_changes("我去学校", "我去了学校").iter().filter(|x| x.changed).count(), 1);
    }
}
