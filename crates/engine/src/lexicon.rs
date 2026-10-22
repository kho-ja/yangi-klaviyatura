//! Lug'at yuklash: yangicha-alifbo uzbek_words.txt va uz-hunspell .dic.

use crate::normalize::normalize_apostrophes;
use std::collections::HashSet;
use std::path::Path;

/// So'z ro'yxatini UTF-8 xavfsiz yuklaydi: har bir satr — bir so'z
/// (yangicha-alifbo `uzbek_words.txt`, `english_reject.txt`, yoki
/// `complete-lexicon` bilan yasalgan tugallangan lug'at).
/// Normalizatsiya: apostrof → U+0027, kichik harf.
///
/// **Litsenziya eslatmasi**: `uzbek_words.txt` MIT (repo), lekin manba
/// `anvarnarz/uzwords` litsenziyasiz → faqat spike uchun, ship-ga verbatim
/// chiqarmaslik kerak.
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

/// Hunspell `.aff` faylidan qo'shimcha (suffix) ro'yxatini oladi.
///
/// Nima uchun: apostrof so'zning **asosiga** (stem) tegishli, hosilaga emas.
/// "togrilashining" = "to'g'rilash" + "-ining" — asos "töğrilash" lug'atda
/// bor, lekin butun shakl "töğrilashining" ko'p kam uchraydi va lug'atda
/// yo'q. Suffixni olib tashlab asosni tekshirish bu klassdagi xatolarni
/// yo'q qiladi.
///
/// Format (hunspell standarti):
/// `SFX <flag> <stripping> <suffix>[/<condition>...]`
/// Biz faqat `<suffix>` qismini olamiz (shartlarni tekshirmaymiz).
pub fn load_affix_suffixes(path: &Path) -> std::io::Result<Vec<String>> {
    let mut suffixes: Vec<String> = Vec::new();
    for line in crate::normalize::Lines::new(std::io::BufReader::new(
        std::fs::File::open(path)?,
    )) {
        let line = line.trim();
        if !line.starts_with("SFX ") {
            continue;
        }
        let mut parts = line.split_whitespace();
        parts.next(); // "SFX"
        parts.next(); // flag
        parts.next(); // stripping
        let Some(suffix_field) = parts.next() else {
            continue;
        };
        // "ning/abc" → "ning" (shartsiz holda ham o'zi yetarli)
        let suffix = suffix_field.split('/').next().unwrap_or(suffix_field);
        if suffix.is_empty() {
            continue;
        }
        if !suffixes.iter().any(|s| s == suffix) {
            suffixes.push(suffix.to_string());
        }
    }
    // Uzunidan qisqaga — uzun suffiks avval tekshiriladi.
    suffixes.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
    Ok(suffixes)
}

/// Suffix bilan qisqartirilgan shakllarni ham topadigan lug'at.
pub struct WordList {
    pub words: HashSet<String>,
    /// Hunspell affix qoidalaridan olingan qo'shimchilar.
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
}
