//! Lug'at va suffix qoidalarini yuklash.
//!
//! Jo'natiladigan fayllar (`target/release/data/`):
//! - `lexicon.bin` — chastotali, shovqindan tozalangan `mmap` binar FST lug'at (afzal);
//! - `lexicon.txt` — korpusdan qurilgan matnli lug'at (zaxira / qurish manbasi);
//! - `suffixes.txt` — korpusdan hisoblangan qo'shimchalar;
//! - `english_reject.txt` — chet el so'zlari rad ro'yxati.
//!
//! `.aff`/`.dic` (hunspell) faqat sinov va cross-check uchun — ular GPL
//! litsenziyali, jo'natilmaydi.

use crate::ngram::NgramModel;
use crate::normalize::{normalize_apostrophes, to_new_alphabet};
use fst::{Map, MapBuilder};
use memmap2::Mmap;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::File;
use std::io::{self, BufWriter, Read, Write};
use std::path::Path;

const BINARY_MAGIC: [u8; 4] = *b"YKLX";
const BINARY_VERSION: u8 = 1;
const BINARY_HEADER_LEN: usize = 16;

/// `(o, ö)` / `(g, ğ)` to'qnashuv juftliklarida dominant shakl kamida shuncha
/// marta uchragan bo'lsa, undan 20 baravar kam (<5%) uchragan korpus shovqini
/// kesib tashlanadi.
const NOISE_MIN_DOMINANT_FREQ: u64 = 20;
const NOISE_RATIO_DENOM: u64 = 20;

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

/// `lexicon.bin` baytlari: afzal holatda read-only `mmap`, sandbox ruxsat bermasa `Vec<u8>`.
enum LexiconBytes {
    Mmap(Mmap),
    Owned(Vec<u8>),
}

impl AsRef<[u8]> for LexiconBytes {
    #[inline]
    fn as_ref(&self) -> &[u8] {
        match self {
            Self::Mmap(m) => m.as_ref(),
            Self::Owned(v) => v.as_slice(),
        }
    }
}

/// Read-only `mmap` (yoki zaxira bufer) ichidagi FST qismi uchun `AsRef<[u8]>` o'ramasi.
struct MmapSlice {
    bytes: LexiconBytes,
    offset: usize,
}

impl AsRef<[u8]> for MmapSlice {
    #[inline]
    fn as_ref(&self) -> &[u8] {
        &self.bytes.as_ref()[self.offset..]
    }
}

/// Xotiraga xaritaga tushirilgan (`mmap`) ixcham, chastotali FST lug'at (`lexicon.bin`).
///
/// Read-only `mmap` Windows AppContainer, macOS va Linux da xavfsiz ishlaydi
/// va barcha jarayonlar orasida OS page cache orqali yagona fizik RAM nusxasini
/// ulashadi.
pub struct MmapLexicon {
    map: Map<MmapSlice>,
}

impl MmapLexicon {
    /// Prefiksga mos yozuvlarni chastotasi bilan tartibda uzatadi.
    pub fn visit_prefix(&self, prefix: &str, mut visit: impl FnMut(&str, u64)) {
        use fst::{Automaton, IntoStreamer, Streamer};
        let mut stream = self.map.search(fst::automaton::Str::new(prefix).starts_with()).into_stream();
        while let Some((key, frequency)) = stream.next() {
            if let Ok(word) = std::str::from_utf8(key) { visit(word, frequency); }
        }
    }

    /// `lexicon.bin` faylini read-only `mmap` orqali ochadi (ruxsat bo'lmasa xotiraga o'qiydi).
    pub fn load(path: &Path) -> io::Result<Self> {
        let file = File::open(path)?;
        // SAFETY: `lexicon.bin` — read-only statik lug'at fayli; atomik rename bilan
        // yangilanadi va FST tuzilmasi ichki tekshiruvdan o'tadi.
        let bytes = match unsafe { Mmap::map(&file) } {
            Ok(mmap) => LexiconBytes::Mmap(mmap),
            Err(_) => LexiconBytes::Owned(std::fs::read(path)?),
        };
        let raw = bytes.as_ref();
        if raw.len() < BINARY_HEADER_LEN {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "lexicon.bin juda qisqa",
            ));
        }
        if raw[0..4] != BINARY_MAGIC {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "lexicon.bin sarlavhasi (magic) noto'g'ri",
            ));
        }
        if raw[4] != BINARY_VERSION {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("lexicon.bin versiyasi qo'llab-quvvatlanmaydi: {}", raw[4]),
            ));
        }
        let slice = MmapSlice {
            bytes,
            offset: BINARY_HEADER_LEN,
        };
        let map = Map::new(slice).map_err(|e| {
            io::Error::new(io::ErrorKind::InvalidData, format!("lexicon.bin FST xatosi: {e}"))
        })?;
        Ok(Self { map })
    }

    #[inline]
    pub fn get(&self, word: &str) -> Option<u64> {
        self.map.get(word)
    }

    #[inline]
    pub fn contains(&self, word: &str) -> bool {
        self.map.contains_key(word)
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.map.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
}

/// Fayl `YKLX` binar lug'at sarlavhasiga egami.
pub fn is_binary_lexicon(path: &Path) -> bool {
    let Ok(mut file) = File::open(path) else {
        return false;
    };
    let mut magic = [0u8; 4];
    file.read_exact(&mut magic).is_ok() && magic == BINARY_MAGIC
}

/// Binar lug'at qurish statistikasi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildStats {
    pub input_words: usize,
    pub model_words_added: usize,
    pub english_artifacts_pruned: usize,
    pub noise_collisions_pruned: usize,
    pub output_words: usize,
    pub output_bytes: u64,
}

fn diacritic_skeleton(word: &str) -> String {
    word.chars()
        .map(|c| match c {
            'ö' => 'o',
            'ğ' => 'g',
            other => other,
        })
        .collect()
}

fn revert_digraphs(word: &str) -> String {
    let mut out = String::with_capacity(word.len() + 4);
    for ch in word.chars() {
        match ch {
            'ş' => out.push_str("sh"),
            'ç' => out.push_str("ch"),
            other => out.push(other),
        }
    }
    out
}

/// Matnli lug'at, korpus unigram chastotalari va rad ro'yxatidan
/// chastotali va korpus-shovqinidan tozalangan tartiblangan lug'at yasaydi.
pub fn build_lexicon_entries<'a>(
    lexicon_words: impl IntoIterator<Item = String>,
    model_counts: impl IntoIterator<Item = (&'a str, u64)>,
    reject_words: &HashSet<String>,
) -> (BTreeMap<String, u64>, BuildStats) {
    let mut entries: BTreeMap<String, u64> = BTreeMap::new();
    let mut input_words = 0usize;

    for raw in lexicon_words {
        let w = normalize_apostrophes(raw.trim().to_lowercase().as_str());
        if !w.is_empty() {
            input_words += 1;
            entries.entry(w).or_insert(1);
        }
    }

    // Inglizcha rad so'zlarining mexanik konvertatsiyasini olib tashlaymiz.
    let mut english_artifacts_pruned = 0usize;
    for word in reject_words {
        let converted = to_new_alphabet(word);
        if converted != *word && entries.remove(&converted).is_some() {
            english_artifacts_pruned += 1;
        }
    }

    // `model.bin` unigram chastotalarini biriktiramiz.
    let mut model_map: HashMap<String, u64> = HashMap::new();
    for (word, count) in model_counts {
        let w = normalize_apostrophes(word.trim().to_lowercase().as_str());
        if w.is_empty() || count == 0 || reject_words.contains(&w) {
            continue;
        }
        let slot = model_map.entry(w).or_insert(0);
        *slot = (*slot).max(count);
    }

    let mut model_words_added = 0usize;
    for (word, &count) in &model_map {
        if let Some(existing) = entries.get_mut(word) {
            *existing = (*existing).max(count);
        } else {
            entries.insert(word.clone(), count);
            model_words_added += 1;
        }
    }

    // `ş`/`ç` shaklida lug'atda bor, lekin `model.bin` da `sh`/`ch` shaklida
    // turgan so'zlarga ham korpus chastotasini ko'chiramiz.
    let digraph_updates: Vec<(String, u64)> = entries
        .iter()
        .filter(|(w, &f)| f == 1 && (w.contains('ş') || w.contains('ç')))
        .filter_map(|(w, _)| {
            let reverted = revert_digraphs(w);
            model_map.get(&reverted).copied().map(|c| (w.clone(), c))
        })
        .collect();
    for (w, c) in digraph_updates {
        if let Some(slot) = entries.get_mut(&w) {
            *slot = (*slot).max(c);
        }
    }

    // Korpus shovqini bo'lgan `(o, ö)` va `(g, ğ)` to'qnashuv juftliklarini
    // nisbat bo'yicha kesib tashlaymiz (<5% dominant shaklga nisbatan).
    let mut groups: HashMap<String, Vec<(String, u64)>> = HashMap::new();
    for (word, &freq) in &entries {
        if word.contains('o') || word.contains('ö') || word.contains('g') || word.contains('ğ') {
            groups
                .entry(diacritic_skeleton(word))
                .or_default()
                .push((word.clone(), freq));
        }
    }

    let mut to_remove: Vec<String> = Vec::new();
    for variants in groups.into_values() {
        if variants.len() < 2 {
            continue;
        }
        let max_freq = variants.iter().map(|(_, f)| *f).max().unwrap_or(0);
        if max_freq < NOISE_MIN_DOMINANT_FREQ {
            continue;
        }
        for (word, freq) in variants {
            if freq.saturating_mul(NOISE_RATIO_DENOM) < max_freq {
                to_remove.push(word);
            }
        }
    }

    let noise_collisions_pruned = to_remove.len();
    for word in to_remove {
        entries.remove(&word);
    }

    let output_words = entries.len();
    let stats = BuildStats {
        input_words,
        model_words_added,
        english_artifacts_pruned,
        noise_collisions_pruned,
        output_words,
        output_bytes: 0,
    };
    (entries, stats)
}

/// Katalogdan ustuvor tartibda lug'at faylini topadi (`lexicon.bin` ustuvor).
pub fn find_lexicon_path(data_dir: &Path) -> Option<std::path::PathBuf> {
    [
        "lexicon.bin",
        "lexicon.txt",
        "uzbek_words.txt",
        "lexicon-new.txt",
    ]
    .iter()
    .map(|name| data_dir.join(name))
    .find(|path| path.is_file())
}

/// Tartiblangan `(so'z -> chastota)` xaritasini `lexicon.bin` (`YKLX` + `fst::Map`)
/// formatida diskka atomik tarzda (vaqtinchalik fayl → `rename`) yozadi.
pub fn write_binary_lexicon(entries: &BTreeMap<String, u64>, out_path: &Path) -> io::Result<u64> {
    if let Some(parent) = out_path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let tmp_name = format!(
        "{}.tmp.{}",
        out_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("lexicon.bin"),
        std::process::id()
    );
    let tmp_path = out_path.with_file_name(tmp_name);
    let file = File::create(&tmp_path)?;
    let mut writer = BufWriter::with_capacity(1 << 20, file);
    writer.write_all(&BINARY_MAGIC)?;
    writer.write_all(&[BINARY_VERSION, 0, 0, 0])?;
    writer.write_all(&(entries.len() as u64).to_le_bytes())?;

    let mut builder = MapBuilder::new(writer).map_err(io::Error::other)?;
    for (word, &freq) in entries {
        builder
            .insert(word.as_bytes(), freq.max(1))
            .map_err(io::Error::other)?;
    }
    let mut writer = builder.into_inner().map_err(io::Error::other)?;
    writer.flush()?;
    let file = writer.into_inner().map_err(|e| e.into_error())?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(&tmp_path, out_path)?;
    Ok(std::fs::metadata(out_path)?.len())
}

/// `lexicon.txt` + `model.bin` + `english_reject.txt` fayllaridan `lexicon.bin` quradi.
pub fn build_binary_lexicon_from_files(
    lexicon_path: &Path,
    model_path: Option<&Path>,
    reject_path: Option<&Path>,
    out_path: &Path,
) -> io::Result<BuildStats> {
    let words = load_word_list(lexicon_path)?;
    let mut reject = crate::builtin_reject();
    if let Some(rp) = reject_path {
        if rp.exists() {
            reject.extend(load_word_list(rp)?);
        }
    }
    let model = match model_path {
        Some(mp) if mp.exists() => Some(NgramModel::load(mp)?),
        _ => None,
    };
    let model_counts: Vec<(&str, u64)> = match &model {
        Some(m) => m
            .vocab
            .iter()
            .zip(m.uni.iter())
            .map(|(w, &c)| (w.as_str(), c))
            .collect(),
        None => Vec::new(),
    };
    let (entries, mut stats) = build_lexicon_entries(words, model_counts, &reject);
    stats.output_bytes = write_binary_lexicon(&entries, out_path)?;
    Ok(stats)
}

enum LexiconStore {
    InMemory(HashSet<String>),
    Mmap(MmapLexicon),
}

/// Suffix bilan qisqartirilgan shakllarni ham topadigan lug'at.
pub struct WordList {
    store: LexiconStore,
    /// Korpusdan hisoblangan qo'shimchalar (`suffixes.txt`).
    pub suffixes: Vec<String>,
}

impl WordList {
    pub fn new(words: HashSet<String>, suffixes: Vec<String>) -> Self {
        Self {
            store: LexiconStore::InMemory(words),
            suffixes,
        }
    }

    pub fn from_mmap(mmap: MmapLexicon, suffixes: Vec<String>) -> Self {
        Self {
            store: LexiconStore::Mmap(mmap),
            suffixes,
        }
    }

    pub fn load_binary(path: &Path, suffixes: Vec<String>) -> io::Result<Self> {
        Ok(Self::from_mmap(MmapLexicon::load(path)?, suffixes))
    }

    #[inline]
    pub fn len(&self) -> usize {
        match &self.store {
            LexiconStore::InMemory(set) => set.len(),
            LexiconStore::Mmap(map) => map.len(),
        }
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline]
    pub fn is_mmap(&self) -> bool {
        matches!(self.store, LexiconStore::Mmap(_))
    }

    /// So'z aynan (suffixsiz) lug'atda bormi.
    #[inline]
    pub fn contains_exact(&self, word: &str) -> bool {
        match &self.store {
            LexiconStore::InMemory(set) => set.contains(word),
            LexiconStore::Mmap(map) => map.contains(word),
        }
    }

    /// So'zning aniq lug'atdagi chastotasini qaytaradi (`InMemory` uchun `Some(1)`).
    #[inline]
    pub fn frequency(&self, word: &str) -> Option<u64> {
        match &self.store {
            LexiconStore::InMemory(set) => set.contains(word).then_some(1),
            LexiconStore::Mmap(map) => map.get(word),
        }
    }

    /// So'z lug'atda bormi — **hosila shakllar ham hisobga olinadi**.
    ///
    /// "töğrilashining" → "töğrilash" + "-ining" → asos lug'atda ✓
    pub fn contains_form(&self, word: &str) -> bool {
        self.form_frequency(word).is_some()
    }

    /// So'z yoki uning qatlamli asosining chastotasini va aniq moslik bayrog'ini
    /// qaytaradi: `Some((chastota, aniq_moslik))`.
    pub fn form_frequency(&self, word: &str) -> Option<(u64, bool)> {
        if let Some(freq) = self.frequency(word) {
            return Some((freq, true));
        }

        // O'zbek agglyutinatsiya qatlamlari (tashqaridan ildizga qarab, har qatlam ko'pi bilan 1 marta):
        // 1. Yuklamalar (particles)
        // 2. Kelishik va shaxs-son (case / person)
        // 3. Egalik va ko'plik (possessive / plural)
        // 4. Zamon, sifatdosh, ravishdosh (tense / participle)
        // 5. Bo'lishsizlik va ko'makchi (negation / aspect)
        // 6. Nisbat va so'z yasovchi (voice / derivational)
        const LAYERS: &[&[&str]] = &[
            &[
                "midingiz", "miding", "midim", "midik", "mikan", "midi", "dir", "kan", "chi", "çi",
                "ku", "mi", "ya",
            ],
            &[
                "ining", "ning", "dagi", "dan", "man", "san", "miz", "siz", "ga", "ka", "qa", "ni",
                "da",
            ],
            &["imiz", "ingiz", "im", "ing", "si", "shi", "şi"],
            &["lar"],
            &[
                "votti", "yapti", "ipti", "ibdi", "may", "gan", "kan", "qan", "ydi", "adi", "ish",
                "iş", "moq", "lab", "roq", "pti", "bdi", "di", "ib", "ar",
            ],
            &["aver", "vor", "ma"],
            &["lashtir", "laştir", "lash", "laş", "lan", "tir", "dir", "la", "il", "in"],
        ];
        let mut best: Option<u64> = self.matches_layers_freq(word, LAYERS);
        for suffix in &self.suffixes {
            if let Some(stem) = word.strip_suffix(suffix.as_str()) {
                if stem.chars().count() >= 3 {
                    if let Some(freq) = self.frequency(stem) {
                        best = Some(best.map_or(freq, |b| b.max(freq)));
                    }
                }
            }
        }
        best.map(|freq| (freq, false))
    }

    fn matches_layers_freq(&self, word: &str, layers: &[&[&str]]) -> Option<u64> {
        let mut best: Option<u64> = None;
        for (index, layer) in layers.iter().enumerate() {
            for suffix in *layer {
                if let Some(stem) = word.strip_suffix(suffix) {
                    if stem.chars().count() >= 2 {
                        if let Some(freq) = self.frequency(stem) {
                            best = Some(best.map_or(freq, |b| b.max(freq)));
                        }
                        if let Some(freq) = self.matches_layers_freq(stem, &layers[index + 1..]) {
                            best = Some(best.map_or(freq, |b| b.max(freq)));
                        }
                    }
                }
            }
        }
        best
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

    #[test]
    fn binary_lexicon_roundtrip_and_layered_lookup() {
        let entries = BTreeMap::from([
            ("iş".to_string(), 900u64),
            ("kitob".to_string(), 1200),
            ("qöy".to_string(), 400),
            ("yaxşi".to_string(), 2500),
            ("yozib".to_string(), 1434),
            ("özbek".to_string(), 5000),
            ("özgar".to_string(), 800),
            ("öyla".to_string(), 600),
        ]);
        let path = std::env::temp_dir().join(format!(
            "yklx-roundtrip-{}.bin",
            std::process::id()
        ));
        let bytes = write_binary_lexicon(&entries, &path).unwrap();
        assert!(bytes > BINARY_HEADER_LEN as u64);
        assert!(is_binary_lexicon(&path));

        {
            let list = WordList::load_binary(&path, vec![]).unwrap();
            assert!(list.is_mmap());
            assert_eq!(list.len(), entries.len());
            assert_eq!(list.frequency("yozib"), Some(1434));
            assert_eq!(list.frequency("özbek"), Some(5000));
            assert_eq!(list.frequency("yözib"), None);
            assert_eq!(list.form_frequency("yozib"), Some((1434, true)));
            assert_eq!(list.form_frequency("öylamay"), Some((600, false)));
            assert!(list.contains_form("kitoblarimizdan"));
            assert!(list.contains_form("yaxşilab"));
            assert!(list.contains_form("işlavotti"));
        }

        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn binary_lexicon_prunes_noise_collisions_and_english_artifacts() {
        let lexicon_words = [
            "yozib", "yözib", "ozbek", "özbek", "ot", "öt", "örgani", "öclock",
        ]
        .map(String::from);
        let model_counts = [
            ("yozib", 1434u64),
            ("yözib", 2),
            ("özbek", 5000),
            ("ozbek", 10),
            ("ot", 500),
            ("öt", 400),
            ("organi", 972),
        ];
        let reject = HashSet::from(["o'clock".to_string()]);
        let (entries, stats) = build_lexicon_entries(lexicon_words, model_counts, &reject);

        assert_eq!(entries.get("yozib"), Some(&1434));
        assert!(!entries.contains_key("yözib"), "shovqinli yözib o'chirilishi kerak");
        assert_eq!(entries.get("özbek"), Some(&5000));
        assert!(!entries.contains_key("ozbek"), "shovqinli ozbek o'chirilishi kerak");
        assert_eq!(entries.get("ot"), Some(&500));
        assert_eq!(entries.get("öt"), Some(&400));
        assert_eq!(entries.get("organi"), Some(&972));
        assert!(!entries.contains_key("örgani"), "shovqinli örgani o'chirilishi kerak");
        assert!(!entries.contains_key("öclock"), "inglizcha öclock o'chirilishi kerak");
        assert_eq!(stats.english_artifacts_pruned, 1);
        assert_eq!(stats.noise_collisions_pruned, 3);
    }

    #[test]
    fn binary_lexicon_rejects_corrupt_header() {
        let path = std::env::temp_dir().join(format!(
            "yklx-corrupt-{}.bin",
            std::process::id()
        ));
        std::fs::write(&path, b"NOPE1234567890123456").unwrap();
        assert!(!is_binary_lexicon(&path));
        let err = MmapLexicon::load(&path).err().expect("xato kutilgan");
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        std::fs::remove_file(&path).unwrap();
    }
}
