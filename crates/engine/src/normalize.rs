//! Normalizatsiya: tutuq belgisi variantlari, so'z ajratish (tokenizer),
//! va deterministik konvertatsiya yordamchilari.
//!
//! Barcha kirish matn bir xil ko'rinishga keltiriladi:
//! - apostrof variantlari → U+0027 `'`
//! - katta harflar → kichik harflar
//!
//! `to_new_alphabet` **yungrafik-yo'nalishdagi** qoidani `yangi-klaviyatura-core`
//! dan oladi (o' → ö, g' → ğ) — yadro o'zgartirilmaydi, faqat chaqiriladi.

use std::path::Path;

/// Kirishdagi tutuq belgisining (va tirnoq-unday belgilarning) variantlari.
/// `docs/research/uzbek-corpora.md` dagi 9 variantlik ro'yxat.
pub const APOSTROPHE_VARIANTS: [char; 9] = [
    '\'',      // U+0027 apostrophe
    '\u{02BB}', // U+02BB turned comma ʻ  (standart tutuq belgisi)
    '\u{02BC}', // U+02BC turned comma form ʼ
    '\u{2018}', // U+2018 left single quotation mark ‘
    '\u{2019}', // U+2019 right single quotation mark ’
    '\u{0060}', // U+0060 grave `
    '\u{00B4}', // U+00B4 acute ´
    '\u{201B}', // U+201B single high-reversed-9 quotation ‛
    '\u{2032}', // U+2032 prime ′
];

#[inline]
pub fn is_apostrophe(c: char) -> bool {
    APOSTROPHE_VARIANTS.contains(&c)
}

/// Barcha apostrof variantlarini U+0027 ga keltiradi.
pub fn normalize_apostrophes(s: &str) -> String {
    s.chars()
        .map(|c| if is_apostrophe(c) { '\'' } else { c })
        .collect()
}

/// So'z ichiga kira oladigan belgilar: ASCII harflar, o'zbek lotinining
/// yangi harflari (ö ş ç ğ) va apostrof variantlari. (Kirill harflari
/// qasddan kiritilmagan — kirill matn tokenlarga bo'linib ketadi va
/// tahlilda ishtirok etmaydi.)
#[inline]
pub fn is_word_char(c: char) -> bool {
    c.is_ascii_alphabetic()
        || matches!(c, 'ö' | 'Ö' | 'ş' | 'Ş' | 'ç' | 'Ç' | 'ğ' | 'Ğ')
        || is_apostrophe(c)
}

/// Satrni so'zlarga bo'ladi: kichik harf, apostroflar U+0027 ga
/// normalize qilingan, chetidagi apostroflar olib tashlangan.
/// Kamida `min_letters` ta harfli so'zlar qoldiriladi.
pub fn tokenize_line(line: &str, min_letters: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur: Vec<char> = Vec::new();
    let mut letters = 0usize;
    for ch in line.chars() {
        if is_word_char(ch) {
            if ch.is_alphabetic() {
                letters += 1;
            }
            cur.push(ch);
        } else if !cur.is_empty() {
            flush_token(&mut cur, letters, min_letters, &mut out);
            letters = 0;
        }
    }
    if !cur.is_empty() {
        flush_token(&mut cur, letters, min_letters, &mut out);
    }
    out
}

fn flush_token(cur: &mut Vec<char>, letters: usize, min_letters: usize, out: &mut Vec<String>) {
    if letters >= min_letters {
        let mut s: String = cur.iter().collect();
        s = s.to_lowercase();
        let s = normalize_apostrophes(&s);
        let trimmed = s.trim_matches('\'');
        if !trimmed.is_empty() {
            out.push(trimmed.to_string());
        }
    }
    cur.clear();
}

/// Apostroflarni olib tashlaydi — Task 1 tizim kiritishi ("o'zbek" → "ozbek").
pub fn strip_apostrophes(s: &str) -> String {
    s.chars().filter(|c| !is_apostrophe(*c)).collect()
}

/// Eski yozuvni qoidal bo'yicha yangi alifboga o'tkazadi (o' → ö, g' → ğ).
/// Logika `yangi-klaviyatura-core::process` da; faqat apostrof variantlari
/// avval U+0027 ga normalize qilinadi (core U+2018/U+2019 ni qabul qilmaydi).
pub fn to_new_alphabet(s: &str) -> String {
    yangi_klaviyatura_core::process(&normalize_apostrophes(s))
}

/// sh → ş, ch → ç (chapdan o'ngga, ustma-ust).
/// Task 2 maqsadida: o'zbek so'zlarida bu digraflar yangi harflarga aylanadi.
///
/// Katta harfli variantlar ham qo'llaniladi: so'z boshidagi "Shahar" →
/// "Şahar" (boshqacha yozilsa, lug'at qarori ishlamay qoladi).
pub fn convert_digraphs(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut i = 0usize;
    while i < chars.len() {
        if i + 1 < chars.len() {
            match (chars[i], chars[i + 1]) {
                ('s', 'h') => {
                    out.push('\u{015F}');
                    i += 2;
                    continue;
                }
                ('S', 'h') => {
                    out.push('\u{015E}');
                    i += 2;
                    continue;
                }
                ('c', 'h') => {
                    out.push('\u{00E7}');
                    i += 2;
                    continue;
                }
                ('C', 'h') => {
                    out.push('\u{00C7}');
                    i += 2;
                    continue;
                }
                _ => {}
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

/// `.gz` bo'lsa gzip, aks holda oddiy fayl — BufReader ochadi.
pub fn open_reader(path: &Path) -> std::io::Result<Box<dyn std::io::BufRead>> {
    use std::fs::File;
    use std::io::BufReader;
    let file = File::open(path)?;
    let is_gz = path
        .extension()
        .map(|e| e.eq_ignore_ascii_case("gz"))
        .unwrap_or(false);
    if is_gz {
        let dec = flate2::read::MultiGzDecoder::new(file);
        Ok(Box::new(BufReader::with_capacity(1 << 20, dec)))
    } else {
        Ok(Box::new(BufReader::with_capacity(1 << 20, file)))
    }
}

/// BufReader dan satrlar (UTF-8 bo'lmagan qismlar yo'qotilchan o'qiladi).
pub struct Lines<R: std::io::BufRead> {
    reader: R,
    buf: Vec<u8>,
}

impl<R: std::io::BufRead> Lines<R> {
    pub fn new(reader: R) -> Self {
        Self {
            reader,
            buf: Vec::with_capacity(4096),
        }
    }
}

impl<R: std::io::BufRead> Iterator for Lines<R> {
    type Item = String;
    fn next(&mut self) -> Option<String> {
        self.buf.clear();
        match self.reader.read_until(b'\n', &mut self.buf) {
            Ok(0) => None,
            Ok(_) => {
                let s = String::from_utf8_lossy(&self.buf);
                Some(s.trim_end_matches(['\n', '\r']).to_string())
            }
            Err(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenizes_and_normalizes() {
        assert_eq!(
            tokenize_line("Men o\u{02BB}zbekistonda yashayman!", 2),
            vec!["men", "o'zbekistonda", "yashayman"]
        );
    }

    #[test]
    fn strips_apostrophes() {
        assert_eq!(strip_apostrophes("o'zbek"), "ozbek");
        assert_eq!(strip_apostrophes("g\u{02BC}oya"), "goya");
    }

    #[test]
    fn gold_conversion_uses_core() {
        assert_eq!(to_new_alphabet("o'zbek"), "özbek");
        assert_eq!(to_new_alphabet("g\u{02BB}oya"), "ğoya");
        // Apostrof o/g dan oldin bo'lmasa — o'z joyida qoladi (core qoidasi).
        assert_eq!(to_new_alphabet("a'lo"), "a'lo");
    }

    #[test]
    fn digraphs() {
        assert_eq!(convert_digraphs("shahar"), "şahar");
        assert_eq!(convert_digraphs("chiroq"), "çiroq");
        assert_eq!(convert_digraphs("shell"), "şell");
        assert_eq!(convert_digraphs("abc"), "abc");
    }

    #[test]
    fn min_letter_filter() {
        assert!(tokenize_line("123 45", 2).is_empty());
        // 1 ta harfli tokenlar (o', u) tashlab yuboriladi.
        assert!(tokenize_line("o' - u", 2).is_empty());
        assert_eq!(tokenize_line("bu o'z", 2), vec!["bu", "o'z"]);
    }
}
