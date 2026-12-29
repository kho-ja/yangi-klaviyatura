//! Mahalliy lug'atdan eng yuqori balli takliflar. Qisqa prefikslarni hook o'rnatilishidan oldin hisoblaymiz.
use std::{collections::HashMap, path::Path};
use yangi_klaviyatura_core::Output;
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

/// Tik oynada beshta qator bor. Gorizontal oynada sig'imni platforma hisoblaydi.
pub const PAGE_SIZE: usize = 5;

/// Strelka bosilguncha birinchi taklifni faqat Tab qabul qiladi.
/// Birinchi qatorga qaytganda esa Enter ham ishlashi uchun bu ikki holatni ajratamiz.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Selection(Option<usize>);

#[derive(Clone, Copy, Debug)]
pub enum SuggestionKey {
    Up,
    Down,
    Tab,
    Enter,
    Escape,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SuggestionAction {
    PassThrough,
    Navigate(Selection),
    Dismiss,
    Accept(Output),
}

impl Selection {
    pub fn index(self) -> usize {
        self.0.unwrap_or(0)
    }

    /// Tanlangan qator oxirga yetganda oynani bittadan siljitamiz.
    pub fn visible(self, len: usize, capacity: usize) -> std::ops::Range<usize> {
        let count = capacity.min(len);
        let start = (self.index() + 1).min(len).saturating_sub(count);
        start..start + count
    }

    pub fn page(self, words: &[String], capacity: usize) -> (&[String], Option<usize>) {
        let range = self.visible(words.len(), capacity);
        let relative = self
            .0
            .filter(|i| range.contains(i))
            .map(|i| i - range.start);
        (&words[range], relative)
    }

    pub fn accept_visible(
        self,
        words: &[String],
        capacity: usize,
        row: usize,
        prefix: &str,
    ) -> Option<Output> {
        let word = self.page(words, capacity).0.get(row)?;
        Some(replacement(prefix, word))
    }

    pub fn key(self, key: SuggestionKey, words: &[String], prefix: &str) -> SuggestionAction {
        use SuggestionAction::*;
        use SuggestionKey::*;
        let n = words.len();
        if n == 0 {
            return PassThrough;
        }
        let index = self.index().min(n - 1);
        match key {
            Up => Navigate(Self(Some((index + n - 1) % n))),
            Down => Navigate(Self(Some((index + 1) % n))),
            Escape => Dismiss,
            Enter if self.0.is_none() => PassThrough,
            Tab | Enter => Accept(replacement(prefix, &words[index])),
        }
    }
}

fn replacement(prefix: &str, word: &str) -> Output {
    let (delete_before, text) = commit_diff(prefix, word);
    Output::Replace {
        delete_before,
        text,
    }
}

impl Dictionary {
    pub fn load(path: &Path) -> std::io::Result<Self> {
        let normalized = path.with_file_name("suggestions.bin");
        let map = if path.ends_with("lexicon.bin") && normalized.is_file() {
            MmapLexicon::load(&normalized).or_else(|err| {
                eprintln!("Taklif indeksi yuklanmadi, asosiy lug'at ishlatiladi: {err}");
                MmapLexicon::load(path)
            })?
        } else {
            MmapLexicon::load(path)?
        };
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
    fn keyboard_acceptance_requires_explicit_navigation_for_enter() {
        use SuggestionAction::*;
        use SuggestionKey::*;
        let initial = Selection::default();
        for key in [Tab, Enter, Escape, Up, Down] {
            assert_eq!(initial.key(key, &[], "ö"), PassThrough);
        }
        let words = ["özbek".into(), "ölka".into()];
        let first = Accept(Output::Replace {
            delete_before: 0,
            text: "zbek ".into(),
        });
        assert_eq!(initial.key(Enter, &words, "ö"), PassThrough);
        assert_eq!(initial.key(Tab, &words, "ö"), first);
        assert_eq!(initial.key(Escape, &words, "ö"), Dismiss);
        let Navigate(last) = initial.key(Up, &words, "ö") else {
            panic!()
        };
        assert_eq!(last.page(&words, PAGE_SIZE), (&words[..], Some(1)));
        assert_eq!(
            last.key(Enter, &words, "ö"),
            Accept(Output::Replace {
                delete_before: 0,
                text: "lka ".into()
            })
        );
        assert_eq!(last.key(Tab, &words, "ö"), last.key(Enter, &words, "ö"));
        let Navigate(back) = last.key(Down, &words, "ö") else {
            panic!()
        };
        assert_eq!(back.page(&words, PAGE_SIZE), (&words[..], Some(0)));
        assert_eq!(back.key(Enter, &words, "ö"), first);
    }

    #[test]
    fn clicks_are_relative_to_the_rendered_page() {
        let words: Vec<_> = (0..12).map(|i| format!("s{i}")).collect();
        let SuggestionAction::Navigate(last) =
            Selection::default().key(SuggestionKey::Up, &words, "s")
        else {
            panic!()
        };
        for capacity in [1, 3, PAGE_SIZE] {
            let start = words.len() - capacity;
            assert_eq!(
                last.page(&words, capacity),
                (&words[start..], Some(capacity - 1))
            );
            assert_eq!(
                last.accept_visible(&words, capacity, 0, "s"),
                Some(Output::Replace {
                    delete_before: 0,
                    text: format!("{start} ")
                })
            );
            assert_eq!(last.accept_visible(&words, capacity, capacity, "s"), None);
        }
        assert_eq!(last.page(&words, 0), (&[][..], None));
        assert_eq!(last.accept_visible(&words, 0, 0, "s"), None);
    }

    #[test]
    fn unreadable_suggestions_fall_back_to_binary_lexicon() {
        let dir = std::env::temp_dir().join(format!("yk-fallback-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("lexicon.bin");
        let entries = [("salom".to_owned(), 9)].into();
        yangi_klaviyatura_engine::lexicon::write_binary_lexicon(&entries, &path).unwrap();
        std::fs::write(dir.join("suggestions.bin"), b"invalid").unwrap();
        let loaded = Dictionary::load(&path);
        let words = loaded.map(|dictionary| dictionary.words("sal", false));
        std::fs::remove_dir_all(dir).unwrap();
        assert_eq!(words.unwrap(), ["salom"]);
    }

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
