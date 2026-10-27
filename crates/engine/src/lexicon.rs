//! Lug'at va suffix qoidalarini yuklash.
//!
//! Jo'natiladigan fayllar (`target/release/data/`):
//! - `lexicon.txt` — korpusdan qurilgan lug'at (yangi alifbo shaklida);
//! - `suffixes.txt` — korpusdan hisoblangan qo'shimchalar;
//! - `english_reject.txt` — chet el so'zlari rad ro'yxati.
//!
//! `.aff`/`.dic` (hunspell) faqat sinov va cross-check uchun — ular GPL
//! litsenziyali, jo'natilmaydi.

use crate::normalize::normalize_apostrophes;
use std::collections::HashSet;
use std::path::Path;

/// So'z ro'yxatini UTF-8 xavfsiz yuklaydi: har bir satr — bir so'z
/// (`lexicon.txt`, `english_reject.txt` yoki boshqa bir-so'z-satr fayli).
/// Normalizatsiya: apostrof → U+0027, kichik harf.
pub fn load_word_list(path: &Path) -> std::io::Result<HashSet<String>> {
    let mut set = HashSet::with_capacity(1 << 21);
    for line in crate::normalize::Lines::new(std::io::BufReader::new(
        std::fs::File::open(path)?,
    )) {
        let w = normalize_apostrophes(line.trim().to_lowercase().as_str());
        if !w.is_empty() {
            set.insert(w);
        }
    }
    Ok(set)
}

/// uz-hunspell `uz_UZ.dic` — 95k asosiy so'z (autentik U+02BB), flaglar
/// (`word/FLAGS`) olib tashlanadi, birinchi satri (son) o'tkaziladi.
///
/// **Litsenziya**: GPL-3.0.
/// **Cheklov**: affiks qoidalari kengaytirilmaydi (faqat asosiy shakllar) —
/// bu cross-check oltinda ko'rsatiladi.
pub fn load_hunspell(path: &Path) -> std::io::Result<HashSet<String>> {
    let mut set = HashSet::with_capacity(1 << 17);
    for (i, line) in crate::normalize::Lines::new(std::io::BufReader::new(std::fs::File::open(
        path,
    )?))
    .enumerate()
    {
        if i == 0 {
            // Birinchi satri: kiruvchi so'zlar soni.
            continue;
        }
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let word = line.split('/').next().unwrap_or("");
        let w = normalize_apostrophes(word.to_lowercase().as_str());
        if !w.is_empty() {
            set.insert(w);
        }
    }
    Ok(set)
}

/// Suffix (qo'shimcha) ro'yxatini yuklaydi.
///
/// Ikki format qo'llanadi:
///
/// 1. **Oddiy ro'yxat** — `suffixes.txt`: har satrda bitta suffix. Bu bizning
///    korpusdan hisoblangan ro'yxat (`spike build-suffixes`), litsenziya toza
///    va jo'natiladigan variant.
/// 2. **Hunspell `.aff`** — `SFX <flag> <stripping> <suffix>[/<condition>]`.
///    Faqat meros/sinov uchun (GPL litsenziyali), jo'natilmaydi.
///
/// Nima uchun suffix kerak: apostrof so'zning **asosiga** (stem) tegishli,
/// hosilaga emas. "togrilashining" = "to'g'rilash" + "-ining" — asos
/// "töğrilash" lug'atda bor, lekin butun shakl kam uchraydi. Suffixni olib
/// tashlab asosni tekshirish shu klassdagi xatolarni yo'q qiladi.
pub fn load_suffixes(path: &Path) -> std::io::Result<Vec<String>> {
    let text = std::fs::read_to_string(path)?;
    Ok(parse_suffixes(&text))
}

/// Suffix matnini tahlil qiladi — formatni avtomatik aniqlaydi.
fn parse_suffixes(text: &str) -> Vec<String> {
    let is_hunspell = text
        .lines()
        .any(|line| line.trim_start().starts_with("SFX "));

    let mut suffixes: Vec<String> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let suffix = if is_hunspell {
            if !line.starts_with("SFX ") {
                continue;
            }
            let mut parts = line.split_whitespace();
            parts.next(); // "SFX"
            parts.next(); // flag
            parts.next(); // stripping
            let Some(field) = parts.next() else {
                continue;
            };
            // "ning/abc" → "ning"
            field.split('/').next().unwrap_or(field).to_string()
        } else {
            line.to_string()
        };
        if suffix.is_empty() || suffixes.iter().any(|s| s == &suffix) {
            continue;
        }
        suffixes.push(suffix);
    }

    // Uzunidan qisqaga — uzun suffix avval tekshiriladi.
    suffixes.sort_by(|a, b| {
        b.chars()
            .count()
            .cmp(&a.chars().count())
            .then_with(|| a.cmp(b))
    });
    suffixes
}

/// Suffix bilan qisqartirilgan shakllarni ham topadigan lug'at.
pub struct WordList {
    pub words: HashSet<String>,
    /// Korpusdan hisoblangan qo'shimchalar (`suffixes.txt`).
    pub suffixes: Vec<String>,
}

impl WordList {
    pub fn new(words: HashSet<String>, suffixes: Vec<String>) -> Self {
        Self { words, suffixes }
    }

    /// So'z lug'atda bormi — **hosila shakllar ham hisobga olinadi**.
    ///
    /// "töğrilashining" → "töğrilash" + "-ining" → asos lug'atda ✓
    pub fn contains_form(&self, word: &str) -> bool {
        if self.words.contains(word) {
            return true;
        }
        for suffix in &self.suffixes {
            if let Some(stem) = word.strip_suffix(suffix.as_str()) {
                if stem.chars().count() >= 3 && self.words.contains(stem) {
                    return true;
                }
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hunspell_strips_flags() {
        let word = "OʻZBEK/ABC".to_lowercase();
        let word = word.split('/').next().unwrap();
        let w = normalize_apostrophes(word);
        assert_eq!(w, "o'zbek");
    }

    #[test]
    fn plain_suffix_list_is_parsed() {
        // Bizning format: har satrda bitta suffix, izohlar `#` bilan.
        let text = "lar\nning\n# izoh\nlar\n";
        let suffixes = parse_suffixes(text);
        assert_eq!(suffixes, vec!["ning".to_string(), "lar".to_string()]);
    }

    #[test]
    fn hunspell_suffixes_are_parsed() {
        let text = "SFX A 0 ning/ABC\nSFX B 0 lar\n";
        let suffixes = parse_suffixes(text);
        assert_eq!(suffixes, vec!["ning".to_string(), "lar".to_string()]);
    }

    #[test]
    fn contains_form_strips_suffix_to_known_stem() {
        let words: HashSet<String> = ["töğrilash".to_string()].into_iter().collect();
        let list = WordList::new(words, vec!["ining".to_string()]);
        assert!(list.contains_form("töğrilashining"));
        assert!(!list.contains_form("boshqashining"));
    }
}
