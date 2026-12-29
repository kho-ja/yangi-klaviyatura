//! Yangi o'zbek alifbosi uchun konvertatsiya yadrosi.
//!
//! Ikki qatlam:
//!
//! 1. **Aniq qoidalar** (`yangi-klaviyatura-core`) — darhol, kechikishsiz:
//!    `o'` → `ö`, `g'` → `ğ`. Butunlay deterministik.
//!
//! 2. **Model** — faqat so'z chegarasida:
//!    - **tutuq belgisi qo'shish**: foydalanuvchi belgini tashlab yozsa
//!      (`ozbek`), model to'g'rilaydi (`özbek`). Qaror lug'at + bigram
//!      chastotasiga asoslanadi.
//!    - **`sh`/`ch` → `ş`/`ç`**: inglizcha istisnolar va koddan tashqari.
//!      Chet el so'zlari (`shell`, `search`) tegilmaydi.
//!
//! Model yo'q bo'lsa ham yadro ishlaydi — faqat aniq qoidalar bilan.
//!
//! Platforma qatlami (Windows hook, macOS tap, Linux evdev) faqat
//! [`Output`] buyruqlarini bajaradi: `Insert` — belgi qo'shish,
//! `Replace` — oldingi belgilarni o'chirib almashtirish.

pub mod candidate;
pub mod ffi;
pub mod lexicon;
pub mod ngram;
pub mod normalize;
pub mod resources;

use std::collections::HashSet;

use crate::candidate::task1_candidates;
use crate::normalize::{convert_digraphs, is_word_char, normalize_apostrophes, to_new_alphabet};
use crate::ngram::{NgramModel, RuntimeModel};
use yangi_klaviyatura_core::{Converter, Output};

/// Lug'atda topilgan so'z uchun beriladigan qo'shimcha ball.
///
/// Model balli (log ehtimollik) odatda −5..−15 oralig'ida, shuning uchun
/// 6.0 yetarli: lug'atda topilgan so'z har doim lug'atda yo'q so'zdan
/// ustun bo'ladi. Qiymat eval to'plamida sozlanmagan (a priori).
const LEXICON_BONUS: f64 = 6.0;

/// Apostrofli inglizcha so'zlar (kod bilan birga keladi, ADR-0006).
///
/// Tashqi `english_reject.txt` ro'yxati faqat apostrofsiz so'zlardan
/// tuzilgan — unda `o'clock` kabi so'zlar yo'q. Ular aynan mexanik
/// qoida buzadigan so'zlar (`o'` → `ö`), shuning uchun ro'yxat kodda
/// saqlanadi va har qanday muhitda mavjud bo'ladi.
const BUILTIN_REJECT: &str = include_str!("../data/english_apostrophe.txt");

/// Kod bilan keladigan inglizcha istisnolar to'plami.
pub(crate) fn builtin_reject() -> HashSet<String> {
    BUILTIN_REJECT
        .lines()
        .chain(["shell", "search", "push", "check"])
        .map(|line| normalize_apostrophes(line.trim().to_lowercase().as_str()))
        .filter(|word| !word.is_empty() && !word.starts_with('#'))
        .collect()
}

/// Konvertatsiya natijasi — platforma qatlami bajaradigan buyruq.
pub use yangi_klaviyatura_core::Output as EngineOutput;

/// Yangi alifboga o'tkazish qoidalari: `o'` → `ö`, `g'` → `ğ`.
///
/// Bu qonun bo'yicha **mexanik**: har qanday `o'`/`g'` shakli o'zgaradi
/// (`yo'l` → `yöl`, `bo'ladi` → `böladi`). Shu sababli u darhol va
/// xatosiz ishlaydi — lug'at yoki model talab qilmaydi.
pub type Rules = Converter;

/// Bitta avtomatik tahrir — qaytarish (undo) uchun.
#[derive(Debug, Clone)]
struct Edit {
    /// So'zning tahrirdan oldingi holati.
    original: String,
    /// So'zning yangi holati.
    updated: String,
    /// Tahdirdan keyin ekranga qo'shilgan chegara belgisi (odatda
    /// bo'shliq). Undo hisobga olinadi — aks holda kursor so'zdan keyingi
    /// belgi orqasida turgan holatda o'chirish noto'g'ri miqdorda bo'ladi.
    trailing: String,
    /// Hali hech narsa bosilmaganmi (bosilgan bo'lsa — qaytarib bo'lmaydi).
    fresh: bool,
}

/// Real-time konvertatsiya mashinasi.
///
/// Har bir bosilgan belgi [`Engine::push`] ga beriladi; u biror nechta
/// [`Output`] qaytaradi (odatda bitta).
pub struct Engine {
    /// Aniq qoidalar (darhol ishlaydi).
    rules: Rules,
    /// Bigram model — so'z chegarasida qaror uchun. Yo'q bo'lsa faqat
    /// aniq qidalar ishlaydi.
    model: Option<RuntimeModel>,
    /// Lug'at (yangi alifbo shaklida). So'z tanib olish uchun.
    /// Hosila shakllar ham topiladi (suffixni olib tashlab asosni tekshirish).
    lexicon: Option<lexicon::WordList>,
    /// Chet el so'zlari — konvertatsiya qilinmasin.
    reject: HashSet<String>,
    /// Joriy so'z holati.
    word: WordState,
    // URL yoki identifikator bo‘laklarini bo‘shliqqacha o‘zgartirmaymiz.
    protected_token: bool,
    after_dot: bool,
    /// Oldingi yakunlangan so'z — bigram konteksti uchun.
    prev_word_id: Option<u32>,
    /// Model qatlami yoqilganmi.
    model_enabled: bool,
    /// T11: gap boshini avtomatik katta qilish (standart: o'chiq).
    auto_capitalize: bool,
    /// Keyingi so'z gap boshidami.
    sentence_start: bool,
    /// Oxirgi avtomatik tahrir — `backspace` bilan qaytarish uchun.
    last_edit: Option<Edit>,
}

#[derive(Default)]
struct WordState {
    /// Foydalanuvchi tomonidan kiritilgan xom belgilar.
    raw: String,
    /// Hozir ekranda ko'rinayotgan shakl (aniq qoidalar qo'llanilgan).
    emitted: String,
    /// Har bir ekran belgisi nechta xom belgidan yasalgani (`o'` → `ö` = 2).
    /// Backspace paytida `raw` va `emitted` sinxron qolishi uchun.
    spans: Vec<usize>,
}

impl Engine {
    /// Himoyalangan tokenlar uchun taklif ko'rsatilmaydi.
    pub fn completion_prefix(&self) -> &str {
        if self.protected_token { "" } else { &self.word.emitted }
    }

    /// Faqat aniq qoidalar bilan ishlaydigan yadro.
    pub fn new() -> Self {
        Self {
            rules: Rules::new(),
            model: None,
            lexicon: None,
            reject: builtin_reject(),
            word: WordState::default(),
            protected_token: false,
            after_dot: false,
            prev_word_id: None,
            model_enabled: true,
            auto_capitalize: false,
            sentence_start: true,
            last_edit: None,
        }
    }

    /// Model + lug'at bilan to'liq yadro.
    pub fn with_model(model: NgramModel, lexicon: HashSet<String>) -> Self {
        Self {
            model: Some(RuntimeModel::Heap(model)),
            lexicon: Some(lexicon::WordList::new(lexicon, Vec::new())),
            ..Self::new()
        }
    }

    /// Chet el so'zlari ro'yxati (ingliz va boshqa tillar).
    /// Kod bilan keladigan apostrofli istisnolar saqlanadi (ro'yxat qo'shiladi).
    pub fn with_reject(mut self, reject: HashSet<String>) -> Self {
        self.reject.extend(reject);
        self
    }

    /// Model qatlamini yoqish/o'chirish (tray menyusi uchun).
    pub fn set_model_enabled(&mut self, enabled: bool) {
        self.model_enabled = enabled;
        if !enabled {
            self.word = WordState::default();
        self.protected_token = false;
        self.after_dot = false;
            self.last_edit = None;
        }
    }

    pub fn model_enabled(&self) -> bool {
        self.model_enabled
    }

    /// T11: gap boshidagi so'zni katta harf qilishni yoqadi/o'chiradi.
    /// Standart o'chiq — foydalanuvchining odatiy yozishiga tegilmaydi.
    pub fn set_auto_capitalize(&mut self, enabled: bool) {
        self.auto_capitalize = enabled;
    }

    /// Yuklangan lug'at haqida ma'lumot (diagnostika uchun):
    /// (so'zlar soni, suffix qoidalari soni).
    pub fn resources_info(&self) -> (usize, usize) {
        (
            self.lexicon.as_ref().map(|l| l.len()).unwrap_or(0),
            self.lexicon.as_ref().map(|l| l.suffixes.len()).unwrap_or(0),
        )
    }

    /// Yuklangan lug'at `mmap` binar formatdami (`lexicon.bin`).
    pub fn lexicon_is_mmap(&self) -> bool {
        self.lexicon.as_ref().is_some_and(|l| l.is_mmap())
    }

    /// Model va lug'atni yuklash (yo'qlari bo'lsa `false` — faqat aniq
    /// qoidalar bilan ishlayveradi).
    ///
    /// `lexicon_path` `lexicon.bin` bo'lsa yoki shu katalogda `lexicon.bin`
    /// mavjud bo'lsa, u read-only `mmap` orqali afzal yuklanadi; aks holda
    /// matnli `lexicon.txt` ga orqaga qaytadi.
    ///
    /// `suffix_path` — qo'shimchalar ro'yxati: odatda `suffixes.txt`
    /// (korpusdan hisoblangan). Hunspell .aff e'tiborga olinmaydi.
    /// Ichki qoidalar faylsiz ham hosila shakllarni taniydi
    /// ("töğrilashining" → asos "töğrilash" lug'atda ✓).
    pub fn load_resources(
        &mut self,
        model_path: &std::path::Path,
        lexicon_path: &std::path::Path,
        reject_path: Option<&std::path::Path>,
        suffix_path: Option<&std::path::Path>,
    ) -> bool {
        let Ok(model) = RuntimeModel::load(model_path) else {
            return false;
        };
        if let Some(rp) = reject_path {
            if let Ok(r) = lexicon::load_word_list(rp) {
                self.reject.extend(r);
            }
        }
        let suffixes = match suffix_path {
            Some(sp) if sp.exists() => lexicon::load_suffixes(sp).unwrap_or_default(),
            _ => Vec::new(),
        };

        let sibling_bin = lexicon_path
            .parent()
            .map(|dir| dir.join("lexicon.bin"))
            .filter(|p| p != lexicon_path && p.exists());

        let wordlist = if lexicon::is_binary_lexicon(lexicon_path) {
            match lexicon::WordList::load_binary(lexicon_path, suffixes) {
                Ok(wl) => wl,
                Err(_) => return false,
            }
        } else if let Some(bin_path) = sibling_bin {
            match lexicon::WordList::load_binary(&bin_path, suffixes.clone()) {
                Ok(wl) => wl,
                Err(_) => {
                    let Ok(mut words) = lexicon::load_word_list(lexicon_path) else {
                        return false;
                    };
                    prune_english_artifacts(&mut words, &self.reject);
                    lexicon::WordList::new(words, suffixes)
                }
            }
        } else {
            let Ok(mut words) = lexicon::load_word_list(lexicon_path) else {
                return false;
            };
            prune_english_artifacts(&mut words, &self.reject);
            lexicon::WordList::new(words, suffixes)
        };

        self.model = Some(model);
        self.lexicon = Some(wordlist);
        true
    }

    /// Bir belgini qayta ishlaydi.
    ///
    /// So'z oxirida (bo'shliq, nuqta, ...) model qarori qo'llaniladi va
    /// kerak bo'lsa so'z `Replace` buyrug'i bilan almashtiriladi.
    pub fn push(&mut self, ch: char) -> Vec<Output> {
        let mut out = Vec::with_capacity(2);
        // Nuqtadan keyin harf kelsa, oldingi qism domen nomi bo'lishi mumkin.
        if self.after_dot && ch.is_ascii_alphanumeric() {
            self.protected_token = true;
            if let Some(edit) = self.last_edit.take().filter(|e| e.fresh && e.trailing == ".") {
                out.push(Output::Replace {
                    delete_before: edit.updated.chars().count() + 1,
                    text: edit.original + ".",
                });
            }
        }
        self.after_dot = ch == '.' && !self.word.raw.is_empty();
        if ch.is_ascii_digit() || "_/@#=+&%$*|~^<>\\".contains(ch) {
            self.protected_token = true;
        }
        // Yangi belgi kiritildi — avvalgi tahrir endi qaytarib bo'lmaydi.
        self.mark_stale();
        if is_word_char(ch) {
            self.word.raw.push(ch);
            for o in self.rules.push(ch) {
                self.track(&o);
                out.push(o);
            }
        } else {
            // So'z chegarasi — avval so'zni yakunlaymiz, keyin chegara
            // belgisini chiqaramiz (tartib muhim: avval so'z almashtiriladi).
            if let Some(o) = self.finalize_word() {
                out.push(o);
            }
            if ch.is_whitespace() {
                self.protected_token = false;
            }
            // Chegara belgisi tahdirning keyingi qismi bo'ladi — undo
            // hisobiga olinadi (kursor so'zdan keyingi belgi orqasida).
            if let Some(e) = self.last_edit.as_mut() {
                e.trailing.push(ch);
            }
            for o in self.rules.push(ch) {
                out.push(o);
            }
            // Keyingi so'z faqat gapni tugatadigan belgidan keyin bosh harf
            // rejimiga o'tadi. Probel/vergul gap boshini o'zgartirmaydi.
            if matches!(ch, '.' | '!' | '?' | '\n') {
                self.sentence_start = true;
            }
        }
        out
    }

    /// Kiritish tugagach — joriy so'zni yakunlaydi (matn oxirida).
    pub fn flush(&mut self) -> Vec<Output> {
        let mut out = Vec::new();
        if let Some(o) = self.finalize_word() {
            out.push(o);
        }
        out
    }

    /// **Backspace** — foydalanuvchi belgini o'chirdi.
    ///
    /// Muhim: engine ekranni ko'rmaydi, shuning uchun o'chirilgan belgi
    /// o'z holatidan ham olib tashlanadi — aks holda kelgusi konvertatsiya
    /// noto'g'ri miqdorda o'chiradi (bu "uzun so'zlarda qotib qolish"
    /// belgisining asosiy sababi edi).
    pub fn backspace(&mut self) {
        self.after_dot = false;
        self.mark_stale();
        // Tutuq belgisi o'chirilgan harfga emas, ekranda qolgan oxirgi harfga tegishli.
        self.rules.reset();
        if let Some(span) = self.word.spans.pop() {
            for _ in 0..span {
                self.word.raw.pop();
            }
            self.word.emitted.pop();
            if let Some(last) = self.word.emitted.chars().next_back() {
                let _ = self.rules.push(last);
            }
        }
    }

    /// Kursor yoki ko'rish o'rniga ko'chirildi (chap/o'nnga, Home/End).
    ///
    /// Bundan keyin kiritilgan belgi o'yin emas — joriy so'zni to'xtatamiz.
    pub fn reset_word(&mut self) {
        self.mark_stale();
        self.rules.reset();
        self.word = WordState::default();
        self.protected_token = false;
        self.after_dot = false;
        self.prev_word_id = None;
        self.sentence_start = true;
    }

    /// So'z chegarasidagi natijani holatni o'zgartirmasdan hisoblaydi (TSF preview uchun).
    pub fn preview_word(&self, raw: &str) -> String {
        self.resolve_word(raw, &yangi_klaviyatura_core::process(raw)).0
    }

    fn resolve_word(&self, raw: &str, emitted: &str) -> (String, Option<u32>) {
        let lower = raw.to_lowercase();
        let mixed_case = raw.chars().skip(1).any(|c| c.is_uppercase())
            && raw.chars().any(|c| c.is_lowercase());
        if mixed_case
            || !raw.chars().all(is_word_char)
            || lower.starts_with("http")
            || lower.starts_with("www")
        {
            return (raw.to_owned(), None);
        }
        let id = |word: &str| self.model.as_ref().and_then(|m| m.id(word));
        if self.is_english_word(raw) {
            return (raw.to_owned(), id(&lower));
        }
        let Some(word) = self.decide(&lower) else {
            return (emitted.to_owned(), id(&emitted.to_lowercase()));
        };
        // Model lug'atida sh/ch saqlanadi.
        let context = id(&word);
        (match_capitalization(raw, &convert_digraphs(&word)), context)
    }

    /// So'zni yakunlab, bigram kontekstini (`prev_word_id`) yangilaydi (TSF commit uchun).
    pub fn commit_word(&mut self, raw: &str) -> String {
        let (chosen, id) = self.resolve_word(raw, &yangi_klaviyatura_core::process(raw));
        if !chosen.is_empty() {
            self.prev_word_id = id;
            self.sentence_start = false;
        }
        chosen
    }

    /// Bigram kontekstini tozalaydi (fokus o'zgarganda / gap tugaganda).
    pub fn reset_context(&mut self) {
        self.prev_word_id = None;
        self.sentence_start = true;
    }

    /// Oxirgi avtomatik tahdirni qaytarish (undo).
    ///
    /// Foydalanuvchi avtomatik to'g'rilangan so'zni ko'rib, xato deb hisoblasa
    /// asl holatiga qaytarishi mumkin. Tartib **tabiiy**:
    ///
    /// 1. So'zdan keyin chegara belgisi (probel) turgan bo'lsa — birinchi
    ///    `backspace` faqat shu belgini o'chiradi, so'z tegilmaydi.
    /// 2. Belgilar tugagach — keyingi `backspace` so'zni asl holatiga
    ///    qaytaradi (undo).
    /// 3. Undo bir marta ishlaydi: yangi belgi kiritilsa yoki qaytarilgandan
    ///    keyin yana bosilsa — oddiy o'chirish boshlanadi.
    pub fn try_undo(&mut self) -> Option<Output> {
        let mut edit = self.last_edit.take()?;
        if !edit.fresh {
            return None;
        }
        // 1-qadam: probel (yoki tinish belgisi) hali o'chirilmagan.
        // Faqat bittasini o'chiramiz va tahdirni saqlab qolamiz — keyingi
        // backspace so'zni qaytaradi.
        if !edit.trailing.is_empty() {
            self.after_dot = false;
            edit.trailing.pop();
            self.last_edit = Some(edit);
            return Some(Output::Replace {
                delete_before: 1,
                text: String::new(),
            });
        }
        // 2-qadam: so'zni asl holatiga qaytaramiz.
        Some(Output::Replace {
            delete_before: edit.updated.chars().count(),
            text: edit.original,
        })
    }

    /// Foydalanuvchi yangi belgi kiritdi — avvalgi tahrir endi "eskirgan".
    fn mark_stale(&mut self) {
        if let Some(e) = self.last_edit.as_mut() {
            e.fresh = false;
        }
    }

    /// Chiqarilgan buyruq bo'yicha ekrandagi holatni yangilaydi.
    fn track(&mut self, o: &Output) {
        match o {
            Output::Insert(s) => {
                self.word.emitted.push_str(s);
                for _ in 0..s.chars().count() {
                    self.word.spans.push(1);
                }
            }
            Output::Replace {
                delete_before,
                text,
            } => {
                let mut consumed = 0;
                for _ in 0..*delete_before {
                    self.word.emitted.pop();
                    consumed += self.word.spans.pop().unwrap_or(0);
                }
                let count = text.chars().count();
                self.word.emitted.push_str(text);
                for i in 0..count {
                    self.word
                        .spans
                        .push(if i + 1 == count { consumed + 1 } else { 1 });
                }
            }
        }
    }

    /// Joriy so'zni yakunlaydi va kerak bo'lsa almashtirish buyrug'ini
    /// qaytaradi.
    fn finalize_word(&mut self) -> Option<Output> {
        if self.word.raw.is_empty() {
            return None;
        }
        let raw = std::mem::take(&mut self.word.raw);
        let emitted = std::mem::take(&mut self.word.emitted);
        self.word.spans.clear();

        if self.protected_token {
            self.prev_word_id = None;
            self.sentence_start = false;
            return (raw != emitted).then(|| replace_tail(&emitted, &raw));
        }

        // Inglizcha so'z mexanik qoida bilan buzilgan bo'lsa — asl holiga
        // qaytaramiz (ADR-0006). Bu model qarori emas, mexanik qoidaning
        // istisnosi: shuning uchun model o'chirilgan bo'lsa ham ishlaydi.
        if emitted != raw && self.is_english_word(&raw) {
            self.prev_word_id = self
                .model
                .as_ref()
                .and_then(|m| m.id(&raw.to_lowercase()));
            self.sentence_start = false;
            return Some(replace_tail(&emitted, &raw));
        }

        let (mut chosen, id) = self.resolve_word(&raw, &emitted);
        self.prev_word_id = id;
        if self.auto_capitalize && self.sentence_start {
            chosen = uppercase_first(&chosen);
        }

        // So'z yakunlandi. Agar undan keyin `.`, `!`, `?` yoki newline
        // bo'lsa `push` bu holatni yana true qiladi.
        self.sentence_start = false;

        if chosen == emitted {
            None
        } else {
            // Qaytarish uchun tahdirni saqlaymiz.
            self.last_edit = Some(Edit {
                original: emitted.clone(),
                updated: chosen.clone(),
                trailing: String::new(),
                fresh: true,
            });
            Some(replace_tail(&emitted, &chosen))
        }
    }

    /// So'z inglizcha istisnolar ro'yxatida bormi (ADR-0006).
    ///
    /// Apostrof variantlari (masalan `’`, `` ` ``) U+0027 ga normalize
    /// qilinadi. Apostrof olib tashlanmaydi — aks holda o'zbekcha `o'n`,
    /// `to'p`, `so'n`, `o'z` so'zlari inglizcha `on`, `top`, `son`, `oz`
    /// bilan adashib ketardi.
    fn is_english_word(&self, raw: &str) -> bool {
        if self.reject.is_empty() {
            return false;
        }
        let normalized = normalize_apostrophes(&raw.to_lowercase());
        self.reject.contains(&normalized)
    }

    /// So'z uchun yakuniy shaklni tanlaydi.
    fn decide(&self, raw: &str) -> Option<String> {
        // Model qatlami o'chirilgan bo'lsa — faqat aniq qoidalar ishlaydi
        // (model o'chirilgan holatda chiqamiz).
        if !self.model_enabled {
            return None;
        }
        // Belgilangan ö/ğ o'zgarmaydi, faqat qolgan o/g uchun variantlar tuziladi.
        let candidates = task1_candidates(&to_new_alphabet(raw));

        // Model yoki lug'at yo'q — aniq qoidalardan tashqari hech narsa
        // qilmaymiz.
        if self.model.is_none() && self.lexicon.is_none() {
            return None;
        }

        let mut best: Option<(f64, u64, bool, String)> = None;
        for cand in &candidates {
            let mut score = 0.0;
            let lex_match = self.lexicon.as_ref().and_then(|lex| {
                let raw_hit = lex.form_frequency(cand);
                if cand.contains("sh") || cand.contains("ch") {
                    let dig_hit = lex.form_frequency(&convert_digraphs(cand));
                    match (raw_hit, dig_hit) {
                        (Some((f1, e1)), Some((f2, e2))) => {
                            if (e2 && !e1) || (e1 == e2 && f2 > f1) {
                                Some((f2, e2))
                            } else {
                                Some((f1, e1))
                            }
                        }
                        (a, b) => a.or(b),
                    }
                } else {
                    raw_hit
                }
            });
            let (lex_freq, is_exact) = match lex_match {
                Some((freq, exact)) => {
                    score += LEXICON_BONUS;
                    (freq, exact)
                }
                None => (0, false),
            };
            let model_id = self.model.as_ref().and_then(|m| m.id(cand));
            if let Some(m) = &self.model {
                score += m.log_prob(model_id, self.prev_word_id);
            }
            // Model yo'q yoki nomzod modelda OOV bo'lsa, chastotali lug'at
            // `(o, ö)` / `(g, ğ)` to'qnashuvlarini korpus chastotasi bilan hal qiladi.
            if is_exact && lex_freq > 1 && model_id.is_none() {
                score += (lex_freq as f64).ln();
            }
            let better = match &best {
                Some((bs, b_freq, b_exact, _)) => {
                    score > *bs
                        || (score == *bs
                            && ((is_exact && !*b_exact)
                                || (is_exact == *b_exact && lex_freq > *b_freq)))
                }
                None => true,
            };
            if better {
                best = Some((score, lex_freq, is_exact, cand.clone()));
            }
        }

        let (_, _, _, chosen) = best?;
        Some(chosen)
    }
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

/// Kirishdagi so'zning katta-kichik harflarini natijaga tiklaydi.
///
/// "O'zbek" → "Özbek"; "O'ZBEK" → "ÖZBEK" (butun katta harfli so'z).
fn match_capitalization(raw: &str, result: &str) -> String {
    let letters: Vec<char> = raw.chars().filter(|c| c.is_alphabetic()).collect();
    if letters.is_empty() {
        return result.to_string();
    }
    // Butun so'z katta harf bilan yozilganmi?
    if letters.iter().all(|c| c.is_uppercase()) {
        return result.to_uppercase();
    }
    // Faqat birinchi harf katta bo'lsa.
    if letters[0].is_uppercase() {
        let mut chars = result.chars();
        match chars.next() {
            Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
            None => result.to_string(),
        }
    } else {
        result.to_string()
    }
}

/// Birinchi Unicode belgi uchun katta variantni qaytaradi.
fn uppercase_first(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// Ekrandagi `from` ni `to` ga aylantiradigan **minimal** buyruq: umumiy
/// boshlanish qismi tegilmaydi (`yozish` → `yoziş` uchun faqat `sh`).
fn replace_tail(from: &str, to: &str) -> Output {
    let common = from
        .chars()
        .zip(to.chars())
        .take_while(|(a, b)| a == b)
        .count();
    Output::Replace {
        delete_before: from.chars().count() - common,
        text: to.chars().skip(common).collect(),
    }
}

/// Lug'atdan inglizcha so'zlarning mexanik konvertatsiyasini olib tashlaydi.
///
/// Korpusda inglizcha `o'clock` uchragan bo'lsa, lug'at qurilayotganda u
/// `öclock` bo'lib tushgan bo'lishi mumkin. Bunday yozuvlar lug'atdan o'chiriladi.
fn prune_english_artifacts(words: &mut HashSet<String>, reject: &HashSet<String>) {
    for word in reject {
        let converted = to_new_alphabet(word);
        if converted != *word {
            words.remove(&converted);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_word_wins_a_tie_with_a_derived_form() {
        let mut engine = Engine::new();
        engine.lexicon = Some(lexicon::WordList::new(
            ["qoy", "qöyaver"].map(String::from).into(),
            vec![],
        ));
        assert_eq!(engine.preview_word("qoyaver"), "qöyaver");
    }

    /// Test uchun lug'at — **yangi alifbo shaklida** (qaror fazosi shunday:
    /// nomzodlar hech qachon eski yozuvda bo'lmaydi).
    fn lexicon() -> lexicon::WordList {
        lexicon::WordList::new(
            [
                "özbek",
                "özbekiston",
                "shahar",
                "şahar",
                "söz",
                "bosh",
                "boş",
                "o'zbek",
                "yozish",
                "yoziş",
                "ishlaydi",
                "işlaydi",
            ]
            .iter()
            .map(|s| s.to_string())
            .collect(),
            Vec::new(),
        )
    }

    /// Buyruqlarni bajarib, ekrandagi matnni yig'adi.
    fn apply(text: &str, engine: &mut Engine) -> String {
        let mut screen = String::new();
        for ch in text.chars() {
            for o in engine.push(ch) {
                match o {
                    Output::Insert(s) => screen.push_str(&s),
                    Output::Replace {
                        delete_before,
                        text,
                    } => {
                        for _ in 0..delete_before {
                            screen.pop();
                        }
                        screen.push_str(&text);
                    }
                }
            }
        }
        screen
    }

    #[test]
    fn capitalised_words_are_converted() {
        let mut e = Engine::new();
        e.lexicon = Some(lexicon());
        // So'z boshidagi katta harf qarorni buzmasligi kerak.
        let out = apply("Ozbek Shahar ", &mut e);
        assert_eq!(out, "Özbek Şahar ");
    }

    #[test]
    fn auto_capitalize_is_off_by_default() {
        let mut e = Engine::new();
        e.lexicon = Some(lexicon());
        assert_eq!(apply("ozbek ", &mut e), "özbek ");
    }

    #[test]
    fn auto_capitalize_only_changes_sentence_starts() {
        let mut e = Engine::new();
        e.lexicon = Some(lexicon());
        e.set_auto_capitalize(true);
        // Dastlabki so'z va `.` dan keyingi so'z katta, gap o'rtasi kichik.
        assert_eq!(apply("ozbek shahar. ozbek ", &mut e), "Özbek şahar. Özbek ");
    }

    #[test]
    fn auto_capitalize_works_without_model_for_mechanical_rules() {
        let mut e = Engine::new();
        e.set_auto_capitalize(true);
        assert_eq!(apply("o'zbek ", &mut e), "Özbek ");
    }

    #[test]
    fn model_can_be_switched_off() {
        let mut e = Engine::new();
        e.lexicon = Some(lexicon());
        e.set_model_enabled(false);
        // Model o'chirilgan — apostrof tiklanmaydi (faqat aniq qoidalar).
        let out = apply("ozbek ", &mut e);
        assert_eq!(out, "ozbek ");
    }

    #[test]
    fn backspace_first_removes_space_then_reverts_word() {
        // Foydalanuvchi kutgan tartib: avval probel, keyin so'z.
        // "ozbek " → avtomatik "özbek " bo'ladi.
        let mut e = Engine::new();
        e.lexicon = Some(lexicon());
        let mut screen = apply("ozbek ", &mut e);
        assert_eq!(screen, "özbek ");

        // 1-backspace: faqat probel o'chadi, so'z tegilmaydi.
        let first = e.try_undo().expect("1-backspace probelni o'chirishi kerak");
        first.apply_to(&mut screen);
        assert_eq!(screen, "özbek", "birinchi backspace faqat probelni o'chiradi");

        // 2-backspace: so'z asl holatiga qaytadi.
        let second = e.try_undo().expect("2-backspace so'zni qaytarishi kerak");
        second.apply_to(&mut screen);
        assert_eq!(screen, "ozbek", "ikkinchi backspace so'zni qaytaradi");

        // 3-backspace: undo tugadi.
        assert!(e.try_undo().is_none(), "uchinchi marta undo bo'lmasligi kerak");
    }

    #[test]
    fn backspace_removes_punctuation_before_reverting() {
        // Tinish belgisi ham chegara: avval u o'chadi, keyin so'z qaytadi.
        let mut e = Engine::new();
        e.lexicon = Some(lexicon());
        let mut screen = apply("ozbek,", &mut e);
        assert_eq!(screen, "özbek,");

        let first = e.try_undo().expect("vergul o'chishi kerak");
        first.apply_to(&mut screen);
        assert_eq!(screen, "özbek");

        let second = e.try_undo().expect("so'z qaytishi kerak");
        second.apply_to(&mut screen);
        assert_eq!(screen, "ozbek");
    }

    #[test]
    fn backspace_after_other_key_is_not_undo() {
        let mut e = Engine::new();
        e.lexicon = Some(lexicon());
        let _ = apply("ozbek ", &mut e);
        e.push('x'); // boshqa belgi kiritildi
        assert!(e.try_undo().is_none(), "boshqa belgidan keyin undo bo'lmasligi kerak");
    }

    #[test]
    fn backspace_restores_only_the_remaining_tutuq_host() {
        for (typed, expected) in [
            ("ox", "ö"),
            ("Gx", "Ğ"),
            ("go'", "ğ"),
            ("o'x", "ö'"),
            ("og", "ö"),
            ("g", "'"),
        ] {
            let mut engine = Engine::new();
            let mut screen = apply(typed, &mut engine);
            screen.pop();
            engine.backspace();
            for output in engine.push('\'') {
                output.apply_to(&mut screen);
            }
            assert_eq!(screen, expected, "{typed}");
            assert_eq!(engine.completion_prefix(), expected);
        }
    }

    #[test]
    fn backspace_shortens_word_state() {
        let mut e = Engine::new();
        e.lexicon = Some(lexicon());
        let _ = apply("ozbek", &mut e); // o'z holatida
        e.backspace();
        // Endi so'z "ozbe" — chegara kelganda "ozbe" qarorlanadi.
        let out = e.push(' ');
        // "ozbe" — lug'atda yo'q, "özbe" ham yo'q → o'zgartirilmaydi.
        for o in &out {
            if let Output::Replace { .. } = o {
                // "ozbek" → "özbe" kabi noto'g'ri almashtirish bo'lmasin.
                assert!(matches!(o, Output::Insert(_)));
            }
        }
    }

    #[test]
    fn cursor_move_resets_word() {
        let mut e = Engine::new();
        e.lexicon = Some(lexicon());
        let _ = apply("ozbek", &mut e);
        e.reset_word();
        // Kursor ko'chirilgandan keyin yozilgan belgi yangi so'z boshlaydi.
        let out = e.push(' ');
        assert!(!out
            .iter()
            .any(|o| matches!(o, Output::Replace { .. })));
    }

    #[test]
    fn full_sentence_screen() {
        let mut e = Engine::new();
        e.lexicon = Some(lexicon());
        let out = apply("yozish dasturi ishlaydi ", &mut e);
        assert_eq!(out, "yoziş dasturi işlaydi ");
    }

    #[test]
    fn immediate_rule_works_without_model() {
        let mut e = Engine::new();
        assert_eq!(apply("o'zbek", &mut e), "özbek");
    }

    #[test]
    fn missing_apostrophe_is_fixed_at_word_boundary() {
        let mut e = Engine::new();
        e.lexicon = Some(lexicon());
        // "ozbek " — apostrof yo'q; model so'z oxirida to'g'rilaydi.
        let screen = apply("ozbek", &mut e);
        assert_eq!(screen, "ozbek", "hali so'z oxiriga yetmagan");
        let out = e.push(' ');
        let rep = out
            .iter()
            .find(|o| matches!(o, Output::Replace { .. }))
            .expect("so'z almashtirilishi kerak");
        match rep {
            Output::Replace { delete_before, text } => {
                assert_eq!(*delete_before, 5);
                assert_eq!(text, "özbek");
            }
            _ => unreachable!(),
        }
    }

    #[test]
    fn explicit_apostrophe_is_kept() {
        let mut e = Engine::new();
        e.lexicon = Some(lexicon());
        for c in "o'zbek".chars() {
            e.push(c);
        }
        let out = e.push(' ');
        // Hech narsa o'zgartirilmasligi kerak (oddiy `Insert` bo'lishi mumkin).
        assert!(!out
            .iter()
            .any(|o| matches!(o, Output::Replace { .. })));
    }

    #[test]
    fn unknown_words_and_identifiers() {
        let mut e = Engine::new();
        e.lexicon = Some(lexicon());
        assert_eq!(e.preview_word("ishlavotti"), "işlavotti");
        for token in [
            "shahar.com", "https://shahar.uz", "www.shahar", "shaharId",
            "new_shahar", "shahar2", "shahar+", "httpshell",
        ] {
            assert_eq!(e.preview_word(token), token);
            let input = format!("{token} ");
            assert_eq!(apply(&input, &mut e), input);
        }
        let input = "https://shahar.uz/new_shahar2 ishlavotti. ";
        assert_eq!(apply(input, &mut e), "https://shahar.uz/new_shahar2 işlavotti. ");
    }

    #[test]
    fn partial_marks() {
        let mut e = Engine::new();
        e.lexicon = Some(lexicon::WordList::new(HashSet::from(["töğriladi".into()]), vec![]));
        assert_eq!(e.preview_word("tog'riladi"), "töğriladi");
    }

    #[test]
    fn context_survives_digraphs() {
        let mut counts = ngram::TrainCounter::new();
        counts.push_line(&["shunchaki".into(), "öt".into()]);
        for _ in 0..5 {
            counts.push_line(&["ot".into()]);
        }
        let path = std::env::temp_dir().join(format!("t14-{}.bin", std::process::id()));
        counts.save(&path, 1, 1).unwrap();
        let model = NgramModel::load(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        let mut e = Engine::with_model(model, HashSet::from(["shunchaki".into()]));
        assert_eq!(e.preview_word("ot"), "ot");
        assert_eq!(e.commit_word("Shunchaki"), "Şunçaki");
        assert_eq!(e.preview_word("ot"), "öt");
        e.reset_context();
        assert_eq!(apply("shunchaki ot ", &mut e), "şunçaki öt ");
    }

    #[test]
    fn digraph_replaces_whole_word() {
        let mut e = Engine::new();
        e.lexicon = Some(lexicon());
        for c in "shahar".chars() {
            e.push(c);
        }
        let out = e.push(' ');
        let rep = out
            .iter()
            .find(|o| matches!(o, Output::Replace { .. }))
            .expect("sh → ş kutilgan");
        match rep {
            Output::Replace { delete_before, text } => {
                // Birinchi harf farq qilgani uchun butun so'z almashtiriladi.
                assert_eq!(*delete_before, 6);
                assert_eq!(text, "şahar");
            }
            _ => unreachable!(),
        }
    }

    #[test]
    fn replacement_is_minimal() {
        let mut e = Engine::new();
        e.lexicon = Some(lexicon());
        for c in "yozish".chars() {
            e.push(c);
        }
        let out = e.push(' ');
        let rep = out
            .iter()
            .find(|o| matches!(o, Output::Replace { .. }))
            .expect("yozish → yoziş kutilgan");
        match rep {
            Output::Replace { delete_before, text } => {
                // Faqat "sh" o'chadi, "ş" yoziladi — so'zning bosh qismi tegilmaydi.
                assert_eq!(*delete_before, 2);
                assert_eq!(text, "ş");
            }
            _ => unreachable!(),
        }
    }

    #[test]
    fn foreign_word_untouched() {
        let mut e = Engine::new();
        e.lexicon = Some(lexicon());
        for c in "shell".chars() {
            e.push(c);
        }
        let out = e.push(' ');
        assert!(!out
            .iter()
            .any(|o| matches!(o, Output::Replace { .. })));
    }

    #[test]
    fn capitalization_preserved() {
        let mut e = Engine::new();
        e.lexicon = Some(lexicon());
        let mut screen = String::new();
        for o in e.push('O') {
            if let Output::Insert(s) = o {
                screen.push_str(&s);
            }
        }
        for c in "'zbek".chars() {
            for o in e.push(c) {
                match o {
                    Output::Insert(s) => screen.push_str(&s),
                    Output::Replace {
                        delete_before,
                        text,
                    } => {
                        for _ in 0..delete_before {
                            screen.pop();
                        }
                        screen.push_str(&text);
                    }
                }
            }
        }
        assert_eq!(screen, "Özbek");
    }

    #[test]
    fn english_word_with_apostrophe_is_reverted() {
        let mut e = Engine::new();
        e.lexicon = Some(lexicon());
        // "o'clock" → darhol "öclock", probel bosilganda "o'clock" ga qaytadi.
        assert_eq!(apply("5 o'clock ", &mut e), "5 o'clock ");
        assert_eq!(apply("O'Brien ", &mut e), "O'Brien ");
        assert_eq!(apply("g'day ", &mut e), "g'day ");
        // TSF yo'li (`preview_word` / `commit_word`) ham xuddi shunday qaytaradi.
        assert_eq!(e.preview_word("o'clock"), "o'clock");
        assert_eq!(e.commit_word("O'Clock"), "O'Clock");
    }

    #[test]
    fn uzbek_apostrophe_words_are_not_reverted_even_when_stripped_form_is_english() {
        let reject: HashSet<String> = ["on", "top", "son", "oz"]
            .into_iter()
            .map(String::from)
            .collect();
        let mut e = Engine::new().with_reject(reject);
        e.lexicon = Some(lexicon());
        assert_eq!(apply("yo'l ", &mut e), "yöl ");
        assert_eq!(apply("o'n ", &mut e), "ön ");
        assert_eq!(apply("to'p ", &mut e), "töp ");
        assert_eq!(apply("so'n ", &mut e), "sön ");
        assert_eq!(apply("o'z ", &mut e), "öz ");
        assert_eq!(e.preview_word("yo'l"), "yöl");
        assert_eq!(e.preview_word("o'n"), "ön");
    }

    #[test]
    fn english_word_revert_works_without_model_and_does_not_create_undo() {
        let mut e = Engine::new();
        assert_eq!(apply("o'clock ", &mut e), "o'clock ");
        // Foydalanuvchi yozgan asl shakl tiklandi — T3 undo yozuvi yaratilmaydi.
        assert!(e.try_undo().is_none());
    }

    #[test]
    fn backspace_over_mechanical_char_keeps_raw_and_emitted_synced() {
        let mut e = Engine::new();
        e.lexicon = Some(lexicon());
        let mut screen = apply("o'", &mut e);
        assert_eq!(screen, "ö");
        // Backspace `ö` (2 xom belgi: `o` + `'`) ni to'liq olib tashlaydi.
        e.backspace();
        screen.pop();
        assert_eq!(screen, "");
        assert_eq!(apply("ozbek ", &mut e), "özbek ");
    }

    #[test]
    fn frequency_weighted_binary_lexicon_disambiguates_o_and_oe() {
        let entries = std::collections::BTreeMap::from([
            ("ozbek".to_string(), 10u64),
            ("qoy".to_string(), 5),
            ("qöy".to_string(), 400),
            ("yozib".to_string(), 1434),
            ("yözib".to_string(), 2),
            ("özbek".to_string(), 5000),
            ("özgar".to_string(), 800),
            ("öyla".to_string(), 600),
        ]);
        let path = std::env::temp_dir().join(format!(
            "t16-freq-disambig-{}.bin",
            std::process::id()
        ));
        lexicon::write_binary_lexicon(&entries, &path).unwrap();

        {
            let mut e = Engine::new();
            e.lexicon = Some(lexicon::WordList::load_binary(&path, vec![]).unwrap());
            assert!(e.lexicon_is_mmap());
            assert_eq!(e.preview_word("yozib"), "yozib");
            assert_eq!(e.preview_word("ozbek"), "özbek");
            assert_eq!(e.preview_word("ozgar"), "özgar");
            assert_eq!(e.preview_word("oylamay"), "öylamay");
            assert_eq!(e.preview_word("qoy"), "qöy");
        }

        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn load_resources_prefers_binary_lexicon_without_lexicon_txt() {
        let dir = std::env::temp_dir().join(format!(
            "t16-bin-only-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();

        let mut counts = ngram::TrainCounter::new();
        for _ in 0..50 {
            counts.push_line(&["yozib".into(), "özbek".into(), "özgar".into(), "qöy".into()]);
        }
        let model_path = dir.join("model.bin");
        counts.save(&model_path, 1, 1).unwrap();

        let entries = std::collections::BTreeMap::from([
            ("qöy".to_string(), 400u64),
            ("yozib".to_string(), 1434),
            ("özbek".to_string(), 5000),
            ("özgar".to_string(), 800),
            ("öyla".to_string(), 600),
        ]);
        let bin_path = dir.join("lexicon.bin");
        lexicon::write_binary_lexicon(&entries, &bin_path).unwrap();
        assert!(!dir.join("lexicon.txt").exists());

        {
            let mut e = Engine::new();
            assert!(e.load_resources(&model_path, &bin_path, None, None));
            assert!(e.lexicon_is_mmap());
            assert_eq!(e.resources_info().0, 5);
            assert_eq!(e.preview_word("yozib"), "yozib");
            assert_eq!(e.preview_word("ozbek"), "özbek");
            assert_eq!(e.preview_word("ozgar"), "özgar");
            assert_eq!(e.preview_word("oylamay"), "öylamay");
            assert_eq!(e.preview_word("qoy"), "qöy");

            // `lexicon.txt` yo'q bo'lsa ham, unga ishora qilinganda qo'shni `lexicon.bin` yuklanadi.
            let mut e2 = Engine::new();
            assert!(e2.load_resources(&model_path, &dir.join("lexicon.txt"), None, None));
            assert!(e2.lexicon_is_mmap());
            assert_eq!(e2.preview_word("yozib"), "yozib");
        }

        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn load_resources_falls_back_to_lexicon_txt_when_bin_absent() {
        let dir = std::env::temp_dir().join(format!(
            "t16-txt-fallback-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();

        let mut counts = ngram::TrainCounter::new();
        counts.push_line(&["özbek".into(), "yozib".into()]);
        let model_path = dir.join("model.bin");
        counts.save(&model_path, 1, 1).unwrap();

        let txt_path = dir.join("lexicon.txt");
        std::fs::write(&txt_path, "özbek\nyozib\n").unwrap();
        assert!(!dir.join("lexicon.bin").exists());

        let mut e = Engine::new();
        assert!(e.load_resources(&model_path, &txt_path, None, None));
        assert!(!e.lexicon_is_mmap());
        assert_eq!(e.resources_info().0, 2);
        assert_eq!(e.preview_word("ozbek"), "özbek");
        assert_eq!(e.preview_word("yozib"), "yozib");

        std::fs::remove_dir_all(&dir).unwrap();
    }
}
