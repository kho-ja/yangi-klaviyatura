//! Mahalliy lug'atdan eng yuqori balli takliflar. Qisqa prefikslarni hook o'rnatilishidan oldin hisoblaymiz.
use std::{collections::HashMap, path::Path};
use yangi_klaviyatura_engine::lexicon::MmapLexicon;
const LIMIT: usize = 20;
type Top = Vec<(u64, String)>;
pub struct Dictionary {
    map: MmapLexicon,
    short: HashMap<String, Top>,
}
fn rank(top: &mut Top, w: &str, n: u64) {
    if n == 0
        || (top.len() == LIMIT && n <= top[LIMIT - 1].0)
        || w.contains("sh")
        || w.contains("ch")
        || !w.chars().all(|c| c.is_alphabetic() || c == '\'')
    {
        return;
    }
    top.push((n, w.to_owned()));
    top.sort_by_key(|v| std::cmp::Reverse(v.0));
    top.truncate(LIMIT);
}
fn legacy(s: &str) -> String {
    s.replace('ö', "o'")
        .replace('ğ', "g'")
        .replace('ş', "sh")
        .replace('ç', "ch")
}
/// Taklif qabul qilinganda butun prefiksni qayta yozmasdan, faqat farqli qismini
/// almashtirish uchun minimal `(o'chiriladigan_belgilar, qo'shiladigan_matn)` juftini hisoblaydi.
///
/// Elektron va veb ilovalarda ortiqcha Backspace miltillashini kamaytirish uchun umumiy
/// prefiks saqlanib qoladi va natija oxiriga bo'sh joy qo'shiladi.
pub fn commit_diff(prefix: &str, word: &str) -> (usize, String) {
    let same = prefix
        .chars()
        .zip(word.chars())
        .take_while(|(a, b)| a == b)
        .count();
    let delete_chars = prefix.chars().count() - same;
    let suffix: String = word.chars().skip(same).collect();
    (delete_chars, format!("{suffix} "))
}

impl Dictionary {
    pub fn load(path: &Path) -> std::io::Result<Self> {
        let normalized = path.with_file_name("suggestions.bin");
        let map = MmapLexicon::load(if path.ends_with("lexicon.bin") && normalized.exists() {
            &normalized
        } else {
            path
        })?;
        let mut short = HashMap::new();
        map.visit_prefix("", |w, n| {
            for (i, _) in w.char_indices().skip(1).take(3) {
                let p = &w[..i];
                if !short.contains_key(p) {
                    short.insert(p.to_owned(), Top::new());
                }
                rank(short.get_mut(p).unwrap(), w, n);
            }
        });
        Ok(Self { map, short })
    }
    pub fn words(&self, raw: &str, old: bool) -> Vec<String> {
        if raw.is_empty() || raw.len() > 80 {
            return vec![];
        }
        let prefix = raw
            .to_lowercase()
            .replace(['’', '‘', 'ʻ', 'ʼ'], "'")
            .replace("o'", "ö")
            .replace("g'", "ğ")
            .replace("sh", "ş")
            .replace("ch", "ç");
        // Faqat yozilmagan belgilarni taxmin qilamiz. Aniq ö va ğ saqlanadi.
        let mut variants = vec![prefix.clone()];
        for (pos, c) in prefix.char_indices().rev() {
            let alt = match c {
                'o' => "ö",
                'g' => "ğ",
                _ => continue,
            };
            if variants.len() >= 16 {
                break;
            }
            for i in 0..variants.len() {
                let mut v = variants[i].clone();
                v.replace_range(pos..pos + 1, alt);
                variants.push(v);
            }
        }
        let mut top = Top::new();
        let mut correction = None;
        for key in &variants {
            if key != &prefix && prefix.chars().count() >= 2 {
                if let Some(n) = self.map.get(key).filter(|n| *n > 1) {
                    if correction.as_ref().is_none_or(|(best, _)| n > *best) {
                        correction = Some((n, key.clone()));
                    }
                }
            }
            if key.chars().count() <= 3 {
                if let Some(rows) = self.short.get(key) {
                    for (n, w) in rows {
                        rank(&mut top, w, *n);
                    }
                }
            } else {
                self.map.visit_prefix(key, |w, n| {
                    if w != key {
                        rank(&mut top, w, n)
                    }
                });
            }
        }
        let has_correction = correction.is_some();
        if let Some((n, w)) = correction {
            if prefix.chars().count() >= 4 && self.map.get(&prefix).unwrap_or(0) < n {
                top.insert(0, (n, w));
                top.truncate(LIMIT);
            } else {
                rank(&mut top, &w, n);
            }
        }
        // Aynan yozilgan prefiks mos kelsa, taxminiy ö/ğ variantini undan oldinga chiqarmaymiz.
        if prefix.chars().count() >= 3 && !has_correction {
            top.sort_by_key(|(_, w)| !w.starts_with(&prefix));
        }
        let mut out = Vec::new();
        for (_, word) in &top {
            let mut w = if old { legacy(word) } else { word.clone() };
            if raw
                .chars()
                .filter(|c| c.is_uppercase() || c.is_lowercase())
                .all(char::is_uppercase)
                && raw
                    .chars()
                    .filter(|c| c.is_uppercase() || c.is_lowercase())
                    .count()
                    > 1
            {
                w = w.to_uppercase();
            } else if raw.starts_with(char::is_uppercase) {
                let Some(c) = w.chars().next() else { continue };
                w.replace_range(..c.len_utf8(), &c.to_uppercase().to_string());
            }
            if !out.contains(&w) {
                out.push(w);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn short_and_long_prefixes() {
        let path = std::env::temp_dir().join(format!("yk-words-{}.bin", std::process::id()));
        let rows = [
            ("şahar", 9),
            ("şaharcha", 2),
            ("şaharlik", 6),
            ("şamol", 8),
            ("şakar", 5),
            ("şart", 4),
            ("şarq", 3),
            ("şirin", 7),
            ("ozarbayjon", 5),
            ("ğişt", 14),
            ("özbek", 11),
            ("özbekça", 10),
        ];
        let entries = rows.into_iter().map(|(w, n)| (w.to_owned(), n)).collect();
        yangi_klaviyatura_engine::lexicon::write_binary_lexicon(&entries, &path).unwrap();
        let d = Dictionary::load(&path).unwrap();
        assert_eq!(
            &d.words("sh", false)[..5],
            ["şahar", "şamol", "şirin", "şaharlik", "şakar"]
        );
        assert_eq!(d.words("ş", false).len(), 7);
        assert_eq!(d.words("sh", true)[6], "sharq");
        assert_eq!(d.words("Shaha", true), ["Shahar", "Shaharlik"]);
        assert_eq!(d.words("o'", true), ["o'zbek", "o'zbekcha"]);
        assert_eq!(d.words("özbek", false), ["özbekça"]);
        assert!(d.words("", false).is_empty());
        assert_eq!(d.words("ozb", false)[0], "özbek");
        assert_eq!(d.words("ozbek", false)[0], "özbek");
        for input in ["O'ZBE", "O‘ZBE", "OʻZBE", "OʼZBE"] {
            assert_eq!(d.words(input, false)[0], "ÖZBEK");
            assert_eq!(d.words(input, true)[0], "O'ZBEK");
        }
        assert_eq!(d.words("Ozbek", true)[0], "O'zbek");
        assert_eq!(d.words("ozar", false), ["ozarbayjon"]);
        assert_eq!(d.words("gish", false), ["ğişt"]);
        assert!(d.words("öz", false).iter().all(|w| w.starts_with("öz")));
        drop(d);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn commit_diff_minimal_replacements() {
        // Aniq mos prefiks: hech narsa o'chirilmaydi, faqat qo'shimcha + bo'sh joy.
        assert_eq!(commit_diff("ozb", "ozbek"), (0, "ek ".to_string()));
        assert_eq!(commit_diff("şahar", "şahar"), (0, " ".to_string()));

        // Katta/kichik harf o'zgarishi va qisman moslik.
        assert_eq!(commit_diff("ozb", "Özbek"), (3, "Özbek ".to_string()));
        assert_eq!(commit_diff("Ozb", "O'zbek"), (2, "'zbek ".to_string()));

        // Bo'sh prefiks.
        assert_eq!(commit_diff("", "özbek"), (0, "özbek ".to_string()));

        // UTF-8 diakritik harflar (ö, ğ, ş, ç) belgi soni bo'yicha hisoblanadi, bayt bo'yicha emas.
        assert_eq!(commit_diff("özb", "özbekiston"), (0, "ekiston ".to_string()));
        assert_eq!(commit_diff("o'z", "özbek"), (3, "özbek ".to_string()));
        assert_eq!(commit_diff("ğo", "ğişt"), (1, "işt ".to_string()));
        assert_eq!(commit_diff("şah", "şahar"), (0, "ar ".to_string()));
        assert_eq!(commit_diff("çiroy", "çiroyli"), (0, "li ".to_string()));
    }
}
