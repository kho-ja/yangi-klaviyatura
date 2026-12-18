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
    let file = std::fs::File::open(path)?;
    // Korpusda satr uzunligi o'rtacha 15 bayt. Qisqaroq satrlar uchun zaxira.
    let mut set = HashSet::with_capacity((file.metadata()?.len() / 12) as usize);
    for line in crate::normalize::Lines::new(std::io::BufReader::new(file)) {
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
    for (i, line) in
        crate::normalize::Lines::new(std::io::BufReader::new(std::fs::File::open(path)?))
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

/// Oddiy suffix ro'yxatini yuklaydi. Hunspell flaglarini shartsiz qo'llamaymiz.
pub fn load_suffixes(path: &Path) -> std::io::Result<Vec<String>> {
    let text = std::fs::read_to_string(path)?;
    Ok(parse_suffixes(&text))
}

/// Suffix matnini tahlil qiladi — formatni avtomatik aniqlaydi.
fn parse_suffixes(text: &str) -> Vec<String> {
    if text
        .lines()
        .any(|line| line.split_whitespace().next() == Some("SFX"))
    {
        return Vec::new();
    }
    let mut suffixes: Vec<_> = text
        .lines()
        .map(str::trim)
        .filter(|s| s.chars().count() >= 2 && s.chars().all(char::is_alphabetic))
        .map(str::to_owned)
        .collect();
    // Uzunidan qisqaga — uzun suffix avval tekshiriladi.
    suffixes.sort_by(|a, b| {
        b.chars()
            .count()
            .cmp(&a.chars().count())
            .then_with(|| a.cmp(b))
    });
    suffixes.dedup();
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

        // Tashqi qatlamdan asosga qarab, har qatlamdan ko'pi bilan bir marta.
        const NOUN: &[&[&str]] = &[
            &["ining", "ning", "dan", "ga", "ka", "qa", "ni", "da"],
            &["imiz", "ingiz", "im", "ing", "si", "shi", "şi"],
            &["lar"],
        ];
        const VERB: &[&[&str]] = &[
            &["man", "san", "miz", "siz", "lar"],
            &[
                "votti", "yapti", "may", "gan", "di", "ib", "ish", "iş", "moq",
            ],
            &["aver", "vor", "tir"],
            &["la"],
        ];
        self.matches_layers(word, NOUN)
            || self.matches_layers(word, VERB)
            || self.matches_layers(word, &[&["lab", "roq"]])
            || self.suffixes.iter().any(|suffix| {
                word.strip_suffix(suffix.as_str())
                    .is_some_and(|stem| stem.chars().count() >= 3 && self.words.contains(stem))
            })
    }

    fn matches_layers(&self, word: &str, layers: &[&[&str]]) -> bool {
        for (index, layer) in layers.iter().enumerate() {
            for suffix in *layer {
                if let Some(stem) = word.strip_suffix(suffix) {
                    if stem.chars().count() >= 2
                        && (self.words.contains(stem)
                            || self.matches_layers(stem, &layers[index + 1..]))
                    {
                        return true;
                    }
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
    fn rejects_spurious_suffixes() {
        let words = HashSet::from(["ozga".to_owned()]);
        for data in [
            "SFX A Y 41\nSFX B Y 10\nSFX A 0 r .\nSFX B 0 gan [a]",
            "a\nb\ni\nr\n10\n41",
        ] {
            let list = WordList::new(words.clone(), parse_suffixes(data));
            for word in ["ozgar", "ozgaa", "ozgab", "ozgai", "ozga10", "ozga41"] {
                assert!(!list.contains_form(word), "{word}");
            }
        }
    }

    #[test]
    fn recognizes_layered_uzbek_forms() {
        let words = ["özgar", "öyla", "qöy", "yaxşi", "iş", "kitob"].map(String::from);
        let list = WordList::new(words.into(), vec![]);
        for word in [
            "özgar",
            "öylamay",
            "öyla",
            "qöy",
            "yaxşilab",
            "yaxşiroq",
            "işlavotti",
            "işlayapti",
            "qöyaver",
            "qöyvor",
            "kitoblarimizdan",
        ] {
            assert!(list.contains_form(word), "{word}");
        }
    }

    #[test]
    fn contains_form_strips_suffix_to_known_stem() {
        let words: HashSet<String> = ["töğrilash".to_string()].into_iter().collect();
        let list = WordList::new(words, vec!["ining".to_string()]);
        assert!(list.contains_form("töğrilashining"));
        assert!(!list.contains_form("boshqashining"));
    }
}
