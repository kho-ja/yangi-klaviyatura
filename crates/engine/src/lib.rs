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
//!    - **`sh`/`ch` → `ş`/`ç`**: faqat lug'atda tanilgan o'zbek so'zlarida.
//!      Chet el so'zlari (`shell`, `search`) tegilmaydi.
//!
//! Model yo'q bo'lsa ham yadro ishlaydi — faqat aniq qoidalar bilan.
//!
//! Platforma qatlami (Windows hook, macOS tap, Linux evdev) faqat
//! [`Output`] buyruqlarini bajaradi: `Insert` — belgi qo'shish,
//! `Replace` — oldingi belgilarni o'chirib almashtirish.

pub mod candidate;
pub mod lexicon;
pub mod ngram;
pub mod normalize;

use std::collections::HashSet;

use crate::candidate::task1_candidates;
use crate::normalize::{
    convert_digraphs, is_word_char, normalize_apostrophes, strip_apostrophes, to_new_alphabet,
};
use crate::ngram::NgramModel;
use yangi_klaviyatura_core::{Converter, Output};

/// Lug'atda topilgan so'z uchun beriladigan qo'shimcha ball.
///
/// Model balli (log ehtimollik) odatda −5..−15 oralig'ida, shuning uchun
/// 6.0 yetarli: lug'atda topilgan so'z har doim lug'atda yo'q so'zdan
/// ustun bo'ladi. Qiymat eval to'plamida sozlanmagan (a priori).
const LEXICON_BONUS: f64 = 6.0;

/// Apostrofli inglizcha so'zlar (kod bilan birga keladi).
///
/// Tashqi `english_reject.txt` ro'yxati faqat apostrofsiz so'zlardan
/// tuzilgan — unda `o'clock` kabi so'zlar yo'q. Ular aynan mexanik
/// qoida buzadigan so'zlar (`o'` → `ö`), shuning uchun ro'yxat kodda
/// saqlanadi: u har qanday muhitda mavjud bo'ladi.
///
/// Format: bir satr — bir so'z, kichik harflar, UTF-8.
const BUILTIN_REJECT: &str = include_str!("../data/english_apostrophe.txt");

/// Kod bilan keladigan inglizcha istisnolar to'plami.
fn builtin_reject() -> HashSet<String> {
    BUILTIN_REJECT
        .lines()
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
    model: Option<NgramModel>,
    /// Lug'at (yangi alifbo shaklida). So'z tanib olish uchun.
    /// Hosila shakllar ham topiladi (suffixni olib tashlab asosni tekshirish).
    lexicon: Option<lexicon::WordList>,
    /// Chet el so'zlari — konvertatsiya qilinmasin.
    reject: HashSet<String>,
    /// Joriy so'z holati.
    word: WordState,
    /// Oldingi yakunlangan so'z — bigram konteksti uchun.
    prev_word_id: Option<u32>,
    /// Model qatlami yoqilganmi.
    model_enabled: bool,
    /// Oxirgi avtomatik tahrir — `backspace` bilan qaytarish uchun.
    last_edit: Option<Edit>,
}

#[derive(Default)]
struct WordState {
    /// Foydalanuvchi tomonidan kiritilgan xom belgilar.
    raw: String,
    /// Hozir ekranda ko'rinayotgan shakl (aniq qoidalar qo'llanilgan).
    emitted: String,
    /// Har bir ekran belgisi nechta xom belgidan yasalgani.
    ///
    /// `o'` → `ö`: ekranda bitta belgi, xom holatda ikkita. Backspace
    /// ekrandan bitta belgini o'chiradi — demak xom holatdan ham aynan
    /// shuncha belgi o'chishi kerak. `spans` uzunligi har doim `emitted`
    /// belgilari soniga teng.
    spans: Vec<usize>,
}

impl Engine {
    /// Faqat aniq qoidalar bilan ishlaydigan yadro.
    pub fn new() -> Self {
        Self {
            rules: Rules::new(),
            model: None,
            lexicon: None,
            reject: builtin_reject(),
            word: WordState::default(),
            prev_word_id: None,
            model_enabled: true,
            last_edit: None,
        }
    }

    /// Model + lug'at bilan to'liq yadro.
    pub fn with_model(model: NgramModel, lexicon: HashSet<String>) -> Self {
        Self {
            model: Some(model),
            lexicon: Some(lexicon::WordList::new(lexicon, Vec::new())),
            ..Self::new()
        }
    }

    /// Chet el so'zlari ro'yxati (ingliz va boshqa tillar).
    ///
    /// Kod bilan keladigan apostrofli istisnolar saqlanadi — berilgan
    /// ro'yxat ularga **qo'shiladi**.
    pub fn with_reject(mut self, reject: HashSet<String>) -> Self {
        self.reject.extend(reject);
        self
    }

    /// Model qatlamini yoqish/o'chirish (tray menyusi uchun).
    pub fn set_model_enabled(&mut self, enabled: bool) {
        self.model_enabled = enabled;
        if !enabled {
            self.word = WordState::default();
            // Model o'chirilganda eski tahrirni qaytarishning ma'nosi yo'q.
            self.last_edit = None;
        }
    }

    pub fn model_enabled(&self) -> bool {
        self.model_enabled
    }

    /// Yuklangan lug'at haqida ma'lumot (diagnostika uchun):
    /// (so'zlar soni, suffix qoidalari soni).
    pub fn resources_info(&self) -> (usize, usize) {
        (
            self.lexicon.as_ref().map(|l| l.words.len()).unwrap_or(0),
            self.lexicon.as_ref().map(|l| l.suffixes.len()).unwrap_or(0),
        )
    }

    /// Model va lug'atni yuklash (yo'qlari bo'lsa `false` — faqat aniq
    /// qoidalar bilan ishlayveradi).
    ///
    /// `affix_path` — hunspell `.aff` fayli (suffix qoidalari). Berilsa,
    /// hosila shakllar ham tanib olinadi ("töğrilashining" → asos
    /// "töğrilash" lug'atda ✓).
    pub fn load_resources(
        &mut self,
        model_path: &std::path::Path,
        lexicon_path: &std::path::Path,
        reject_path: Option<&std::path::Path>,
        affix_path: Option<&std::path::Path>,
    ) -> bool {
        let Ok(model) = NgramModel::load(model_path) else {
            return false;
        };
        let Ok(mut words) = lexicon::load_word_list(lexicon_path) else {
            return false;
        };
        if let Some(rp) = reject_path {
            if let Ok(r) = lexicon::load_word_list(rp) {
                self.reject.extend(r);
            }
        }
        // Lug'at qurilayotganda korpusdagi inglizcha so'zlar ham mexanik
        // qoidadan o'tgan bo'lishi mumkin ("o'clock" → "öclock"). Bunday
        // yozuvlar lug'atda turmasligi kerak — aks holda model ularni
        // "to'g'ri o'zbekcha" deb qo'llab-quvvatlaydi.
        prune_english_artifacts(&mut words, &self.reject);
        let suffixes = match affix_path {
            Some(ap) if ap.exists() => lexicon::load_affix_suffixes(ap).unwrap_or_default(),
            _ => Vec::new(),
        };
        self.model = Some(model);
        self.lexicon = Some(lexicon::WordList::new(words, suffixes));
        true
    }

    /// Bir belgini qayta ishlaydi.
    ///
    /// So'z oxirida (bo'shliq, nuqta, ...) model qarori qo'llaniladi va
    /// kerak bo'lsa so'z `Replace` buyrug'i bilan almashtiriladi.
    pub fn push(&mut self, ch: char) -> Vec<Output> {
        let mut out = Vec::with_capacity(2);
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
            // Chegara belgisi tahdirning keyingi qismi bo'ladi — undo
            // hisobiga olinadi (kursor so'zdan keyingi belgi orqasida).
            if let Some(e) = self.last_edit.as_mut() {
                e.trailing.push(ch);
            }
            for o in self.rules.push(ch) {
                out.push(o);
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
        self.mark_stale();
        // Qoidalar holati ham tozalanadi — aks holda o'chirilgan `o`/`g`
        // eslab qoladi va keyingi apostrof noto'g'ri konvertatsiya qiladi.
        self.rules.reset();
        // Ekrandan bitta belgi o'chdi. U bir nechta xom belgidan yasalgan
        // bo'lishi mumkin (`o'` → `ö`) — shuning uchun xom holatdan ham
        // aynan o'shancha belgi olib tashlanadi. Aks holda `o` xom holatda
        // qolib, keyingi so'z noto'g'ri "tuzatiladi".
        if let Some(span) = self.word.spans.pop() {
            for _ in 0..span {
                self.word.raw.pop();
            }
            self.word.emitted.pop();
        }
    }

    /// Kursor yoki ko'rish o'rniga ko'chirildi (chap/o'nnga, Home/End).
    ///
    /// Bundan keyin kiritilgan belgi o'yin emas — joriy so'zni to'xtatamiz.
    pub fn reset_word(&mut self) {
        self.mark_stale();
        self.rules.reset();
        self.word = WordState::default();
        // Kursor ko'chgan — bigram konteksti endi ishonchli emas.
        self.prev_word_id = None;
    }

    /// Oxirgi avtomatik tahdirni qaytarish (undo).
    ///
    /// `backspace` orqali avtomatik to'g'rilgan so'zni foydalanuvchi
    /// xatosini sezib, asl holatga qaytarishi mumkin. Faqat tahirdan keyin
    /// hech narsa bosilmagan bo'lsa ishlaydi.
    pub fn try_undo(&mut self) -> Option<Output> {
        // Eskirgan yozuv ham olinadi (qayta ishlatilmaydi) — har bir
        // backspace ko'pi bilan bir marta qaytaradi.
        let edit = self.last_edit.take()?;
        if !edit.fresh {
            return None;
        }
        // Ekranda so'z va uning keyingi chegara belgisi turibdi — ikkalasini
        // ham o'chirib, asl holatini (shu chegara belgisi bilan) qaytaramiz.
        let mut text = edit.original;
        text.push_str(&edit.trailing);
        Some(Output::Replace {
            delete_before: edit.updated.chars().count() + edit.trailing.chars().count(),
            text,
        })
    }

    /// Foydalanuvchi yangi belgi kiritdi — avvalgi tahrir endi "eskirgan".
    fn mark_stale(&mut self) {
        if let Some(e) = self.last_edit.as_mut() {
            e.fresh = false;
        }
    }

    /// Chiqarilgan buyruq bo'yicha ekrandagi holatni yangilaydi.
    ///
    /// Bu faqat **bir bosishning** qoidalar buyrug'i uchun chaqiriladi:
    /// shu bosishda xom holatga bitta belgi qo'shilgan bo'ladi.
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
                // O'chirilgan ekran belgilarining xom hissasi yig'iladi.
                let mut consumed = 0;
                for _ in 0..*delete_before {
                    self.word.emitted.pop();
                    consumed += self.word.spans.pop().unwrap_or(0);
                }
                let count = text.chars().count();
                self.word.emitted.push_str(text);
                for i in 0..count {
                    // Joriy bosishning xom belgisi oxirgi yangi belgiga
                    // qo'shiladi (`o` + `'` → `ö` = 2 xom belgi).
                    self.word.spans.push(if i + 1 == count { consumed + 1 } else { 1 });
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

        // Inglizcha so'z mexanik qoida bilan buzilgan bo'lsa — asl holiga
        // qaytaramiz (ADR-0006). Bu model qarori emas, mexanik qoidaning
        // istisnosi: shuning uchun model o'chirilgan bo'lsa ham ishlaydi.
        if emitted != raw && self.is_foreign_word(&raw) {
            self.prev_word_id = self
                .model
                .as_ref()
                .and_then(|m| m.id(&raw.to_lowercase()));
            // Foydalanuvchi yozgan shakl tiklanadi — bu "tahrir" emas,
            // shuning uchun undo yozuvi yaratilmaydi.
            return Some(replace_tail(&emitted, &raw));
        }

        let chosen = self.decide(&raw)?;
        // Model qarori faqat kichik harfli shaklni qaytaradi — kirishdagi
        // katta-kichik harflarni tiklaymiz ("O'zbek" → "Özbek").
        let chosen = match_capitalization(&raw, &chosen);

        self.prev_word_id = self
            .model
            .as_ref()
            .and_then(|m| m.id(&chosen.to_lowercase()));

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
            // Minimal tahrir: faqat farq qismini almashtiramiz
            // ("yozish" → "yoziş" uchun faqat "sh" o'chadi, so'zning
            // bosh qismi tegilmaydi — foydalanuvchiga kamroq ko'rinadi).
            Some(replace_tail(&emitted, &chosen))
        }
    }

    /// So'z inglizcha istisnolar ro'yxatida bormi.
    ///
    /// Apostrof variantlari normalize qilinadi; ro'yxatda apostrofsiz
    /// shakl saqlangan bo'lsa ham topiladi (`oclock` uslubi).
    fn is_foreign_word(&self, raw: &str) -> bool {
        let lower = raw.to_lowercase();
        let normalized = normalize_apostrophes(&lower);
        // 1. Apostrofli ro'yxat (o'clock va shunga o'xshash).
        if self.reject.contains(&normalized) || self.reject.contains(&strip_apostrophes(&normalized)) {
            return true;
        }
        // 2. Luǵat tekshiruvi — eski shakl tanilmasa, chet el.
        if let Some(lex) = &self.lexicon {
            if !lex.contains_form(&normalized) && !lex.contains_form(&strip_apostrophes(&normalized)) {
                return true;
            }
        }
        false
    }

    /// So'z uchun yakuniy shaklni tanlaydi.
    fn decide(&self, raw: &str) -> Option<String> {
        // Model qatlami o'chirilgan bo'lsa — faqat aniq qoidalar ishlaydi
        // (model o'chirilgan holatda chiqamiz).
        if !self.model_enabled {
            return None;
        }
        // Model kichik harf bilan ishlaydi — nomzodlar ham shu fazoda
        // yaratiladi, katta harf keyin tiklanadi.
        let lower = raw.to_lowercase();

        // Apostrof bor bo'lsa — qoida mexanik: foydalanuvchi belgini
        // qo'ydi, demak u to'g'ri joyda (o'zbekcha matnda apostrof faqat
        // glottal belgini bildiradi). Model bu yerda faqat sh/ch'ni hal qiladi.
        let has_apostrophe = lower.chars().any(|c| normalize::is_apostrophe(c));

        let candidates: Vec<String> = if has_apostrophe {
            vec![to_new_alphabet(&lower)]
        } else {
            task1_candidates(&lower)
        };

        // Model yoki lug'at yo'q — aniq qoidalardan tashqari hech narsa
        // qilmaymiz.
        if self.model.is_none() && self.lexicon.is_none() {
            return None;
        }

        let mut best: Option<(f64, String)> = None;
        for cand in &candidates {
            let mut score = 0.0;
            if let Some(lex) = &self.lexicon {
                if lex.contains_form(cand) {
                    score += LEXICON_BONUS;
                }
            }
            if let Some(m) = &self.model {
                score += m.log_prob(m.id(cand), self.prev_word_id);
            }
            let better = match &best {
                Some((bs, _)) => score > *bs,
                None => true,
            };
            if better {
                best = Some((score, cand.clone()));
            }
        }

        let (_, chosen) = best?;
        Some(self.apply_digraphs(&chosen))
    }

    /// `sh` → `ş`, `ch` → `ç` — faqat lug'atda tanilgan o'zbek so'zlarida.
    fn apply_digraphs(&self, word: &str) -> String {
        if !word.contains("sh") && !word.contains("ch") {
            return word.to_string();
        }
        // Chet el so'zlarini tegmashlik (ingliz reject ro'yxati).
        if self.reject.contains(word) {
            return word.to_string();
        }
        let converted = convert_digraphs(word);
        let known = self
            .lexicon
            .as_ref()
            .map(|lex| lex.contains_form(word) || lex.contains_form(&converted))
            .unwrap_or(false);
        if known {
            converted
        } else {
            word.to_string()
        }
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
/// `öclock` bo'lib tushgan. Bunday yozuv model uchun "haqiqiy o'zbekcha
/// so'z" bo'lib ko'rinadi va xatoni qo'llab-quvvatlaydi. Ro'yxatdagi har
/// bir so'zning mexanik shaklini hisoblab, lug'atdan o'chiramiz.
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
                "yo'l",
                "yöl",
                "yo'l",
                "yöl",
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
    fn model_can_be_switched_off() {
        let mut e = Engine::new();
        e.lexicon = Some(lexicon());
        e.set_model_enabled(false);
        // Model o'chirilgan — apostrof tiklanmaydi (faqat aniq qoidalar).
        let out = apply("ozbek ", &mut e);
        assert_eq!(out, "ozbek ");
    }

    #[test]
    fn backspace_reverts_automatic_fix() {
        let mut e = Engine::new();
        e.lexicon = Some(lexicon());
        // "ozbek " → avtomatik "özbek " bo'ladi
        let mut screen = apply("ozbek ", &mut e);
        assert_eq!(screen, "özbek ");
        // Endi backspace — avtomatik tahrir qaytarilishi kerak.
        let undo = e.try_undo().expect("undo mavjud bo'lishi kerak");
        match undo {
            Output::Replace {
                delete_before,
                text,
            } => {
                // Buyruqni ekranga qo'llab ko'ramiz — so'z asl holatga
                // qaytishi va bo'shliq saqlanishi kerak.
                for _ in 0..delete_before {
                    screen.pop();
                }
                screen.push_str(&text);
                assert_eq!(screen, "ozbek ", "ekran asl holatga qaytishi kerak");
            }
            _ => unreachable!(),
        }
        // Ikkinchi marta undo yo'q.
        assert!(e.try_undo().is_none());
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
        assert_eq!(apply("o'zbek",
                "yo'l",
                "yöl", &mut e), "özbek");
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
    fn digraph_converted_only_for_known_words() {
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
        // "o'clock" → darhol "öclock" chiqadi, probel bosilganda "o'clock".
        let mut screen = apply("o'clock ", &mut e);
        assert_eq!(screen, "o'clock ");
    }

    #[test]
    fn uzbek_yo_l_is_not_reverted() {
        // "yo'l" → "yöl" bo'lishi kerak; u inglizcha emas.
        let mut e = Engine::new();
        e.lexicon = Some(lexicon());
        let screen = apply("yo'l ", &mut e);
        assert_eq!(screen, "yöl ");
    }

    #[test]
    fn english_word_revert_without_model() {
        // Model yo'q — faqat aniq qoidalar. "o'clock" hali "öclock",
        // probel bosilganda inglizcha ro'yxatdan topilib "o'clock" ga qaytadi.
        let mut e = Engine::new();
        let _ = apply("o'clock ", &mut e);
        assert_eq!(apply("o'clock ", &mut e), "o'clock ");
    }

    #[test]
    fn long_word_does_not_glue() {
        // Eski xatos: "töğrilashining" so'zi keyin gul biriktirilardi.
        // Endi spans to'g'ri ketadi → backspace to'g'ri ishlaydi.
        let mut e = Engine::new();
        e.lexicon = Some(lexicon());
        let mut screen = apply("o'tirish ", &mut e);
        // "o'tirish" — lug'atda yo'q; mexanik "ö'tirish" bo'ladi; inglizcha
        // emas → o'zgartirilmaydi, faqat aniq qilib boriladi.
        assert_eq!(screen, "ö'tirish ");
        // Backspace bitta belgini o'chiradi (ö), so'z "otirish" emas qoladi.
        e.backspace();
        screen.pop();
        for o in e.push(' ') {
            o.apply_to(&mut screen);
        }
        assert!(screen.ends_with("otirish "), "backspace keyin so'z butun bo'lishi kerak");
    }

    #[test]
    fn english_reject_without_apostrophe_still_works() {
        // "shell" lug'at yo'q — model yo'q — hech narsa o'zgartirilmaydi.
        let mut e = Engine::new();
        let out = apply("shell ", &mut e);
        assert_eq!(out, "shell ");
    }
}
