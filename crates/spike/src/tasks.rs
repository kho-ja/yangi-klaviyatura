//! Ikki vazifaning baholash sikllari (eval paytida bir o'tishda).

use crate::candidate::task1_candidates;
use crate::metrics::{context_str, Conf, ErrCollector, Task1Counts};
use crate::ngram::NgramModel;
use crate::normalize::{convert_digraphs, strip_apostrophes, to_new_alphabet};
use std::collections::{HashMap, HashSet};
use std::time::Instant;

/// Lug'at bonusi (nats). **Eval'dan oldin** tanlangan: tipik LM farqidan
/// (~0–5 nats) katta, lekin juda katta emas — lug'at boshqaruvi LM
/// bahosini butunlay bosmaydi. Eval ma'lumotida tune qilinmagan.
const LEX_BONUS: f64 = 6.0;

// ---------------------------------------------------------------- Task 1 --

pub struct Task1Eval {
    pub counts: Task1Counts,
    /// barcha xatolar (out != gold): FP ∪ FN.
    pub errors: ErrCollector,
    /// faqat noto'g'ri konvertatsiyalar (precision uchun).
    pub errors_fp: ErrCollector,
    /// faqat tashlab qolingan konvertatsiyalar (recall uchun).
    pub errors_fn: ErrCollector,
    /// faqat qaror vaqti (nomzod generatsiyasi + lug'at + LM ball):
    /// model "inferensi" xarajati.
    pub decision_ns: u128,
}

impl Default for Task1Eval {
    fn default() -> Self {
        Self::new()
    }
}

impl Task1Eval {
    pub fn new() -> Self {
        Self {
            counts: Task1Counts::default(),
            errors: ErrCollector::new(),
            errors_fp: ErrCollector::new(),
            errors_fn: ErrCollector::new(),
            decision_ns: 0,
        }
    }

    /// Bir tokenni baholaydi. Qaytarilgan qiymat — tizim chiqishi
    /// (keyingi token uchun kontekst shu; daemon ketma-ket ishlashga o'xshaydi).
    pub fn step(
        &mut self,
        tok: &str,
        toks: &[String],
        i: usize,
        prev: Option<u32>,
        model: &NgramModel,
        lex: &HashSet<String>,
    ) -> String {
        let input = strip_apostrophes(tok);
        let gold = to_new_alphabet(tok);

        let t0 = Instant::now();
        let out = decide_task1(&input, prev, model, lex);
        self.decision_ns += t0.elapsed().as_nanos();

        self.counts.tokens += 1;
        let required = gold != input;
        if required {
            self.counts.required += 1;
            if gold.contains('\'') {
                // gold da boshqa maqsadli apostrof qolgan (a'lo, san'at ...) —
                // tizim nomzodlari apostrof chiqara olmaydi (faqat ö/ğ).
                self.counts.required_unfixable += 1;
            } else {
                self.counts.required_fixable += 1;
            }
        }
        let made = out != input;
        if made {
            self.counts.made += 1;
        }
        let correct = made && out == gold;
        if correct {
            self.counts.correct += 1;
        }
        if !made && !required {
            self.counts.left_ok += 1;
        }
        if out != gold {
            let ctx = context_str(toks, i);
            if made {
                // noto'g'ri konvertatsiya — precision xatosi.
                self.errors_fp.add(&input, &out, &gold, &ctx);
            } else {
                // tashlab qolingan — recall xatosi.
                self.errors_fn.add(&input, &out, &gold, &ctx);
            }
            self.errors.add(&input, &out, &gold, &ctx);
        }
        out
    }
}

/// Ball = lex_bonus·[nomzod lug'atda] + log P(nomzod | oldingi so'z).
/// Bog'lanish (tie) holatida kam apostrofli nomzod yutadi (tartib).
pub fn decide_task1(
    input: &str,
    prev: Option<u32>,
    model: &NgramModel,
    lex: &HashSet<String>,
) -> String {
    let cands = task1_candidates(input);
    let mut best = input.to_string();
    let mut best_score = f64::NEG_INFINITY;
    for c in &cands {
        let id = model.id(c);
        let mut s = model.log_prob(id, prev);
        if lex.contains(c) {
            s += LEX_BONUS;
        }
        if s > best_score {
            best_score = s;
            best = c.clone();
        }
    }
    best
}

// ---------------------------------------------------------------- Task 2 --

/// Gold-fix qayta o'lchovi uchun uncovered-conversion tipi:
/// system konvertatsiya qilgan, lekin konvertatsiya shakli ORIGINAL
/// lug'atda yo'q (demak, oltinning roziligi faqat qoida-twin orqali).
#[derive(Default)]
pub struct UncType {
    pub count: u64,
    pub conv: String,
    pub has_sh: bool,
    pub has_ch: bool,
    /// reject gate bu bazaviy shaklni chetlab o'tsa (to'g'ri xulosa).
    pub in_reject: bool,
    pub ctx: String,
}

#[derive(Default)]
pub struct Task2Eval {
    /// sh yoki ch ichgan tokenlar (qaror kerak bo'lganlar).
    pub tokens_rule: u64,
    /// Gold A′ (tugallangan twin lug'at) vs system (gate'siz — §4 dagi tizim).
    pub conf_a_all: Conf,
    pub conf_a_sh: Conf,
    pub conf_a_ch: Conf,
    /// Gold A′ vs gate'li system.
    pub conf_g_all: Conf,
    pub conf_g_sh: Conf,
    pub conf_g_ch: Conf,
    /// COVERED: konvertatsiya shakli ORIGINAL lug'atda bor
    /// (oltin va tizim qoidal bahoda kelishadi — construction-limited).
    pub conf_cov_all: Conf,
    pub conf_cov_sh: Conf,
    pub conf_cov_ch: Conf,
    /// UNCOVERED: konvertatsiya shakli ORIGINAL lug'atda yo'q
    /// (decisive — adjudication shu yerda).
    pub conf_unc_all: Conf,
    pub conf_unc_sh: Conf,
    pub conf_unc_ch: Conf,
    /// UNCOVERED, gate'li system.
    pub conf_unc_g_all: Conf,
    pub conf_unc_g_sh: Conf,
    pub conf_unc_g_ch: Conf,
    /// uncovered konvertatsiya tiplari (adjudication to'plami).
    pub unc_types: HashMap<String, UncType>,
    /// Gold B: uz-hunspell (mustaqil, GPL) — cross-check (§4 bilan solishtirish uchun).
    pub conf_b_all: Conf,
    pub conf_b_sh: Conf,
    pub conf_b_ch: Conf,
    pub errors_a: ErrCollector,
    pub errors_b: ErrCollector,
}

impl Task2Eval {
    /// `lex` — ORIGINAAL lug'at (tizim dalili + covered/uncovered kaliti),
    /// `lex_completed` — qoida bilan to'ldirilgan oltin lug'at,
    /// `reject` — inglish/chet til reject ro'yxati (gate; bo'sh bo'lishi mumkin).
    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        tok: &str,
        toks: &[String],
        i: usize,
        lex: &HashSet<String>,
        lex_completed: &HashSet<String>,
        reject: &HashSet<String>,
        hun: &HashSet<String>,
    ) {
        let has_sh = tok.contains("sh");
        let has_ch = tok.contains("ch");
        if !has_sh && !has_ch {
            return;
        }
        self.tokens_rule += 1;

        // Barqaror oldingi qadam: tutuq belgisi qoidal konvertatsiyasi.
        let base = to_new_alphabet(tok);
        let conv = convert_digraphs(&base);
        // Tizim qarori (§4 bilan aynan bir xil): konvertatsiya =
        // "asosiy shakl YOKI konvertatsiya shakli ORIGINAAL lug'atda".
        let covered = lex.contains(&conv);
        let pred = lex.contains(&base) || covered;
        // Gate: bazaviy shakl reject ro'yxatida bo'lsa — konvertatsiya yo'q.
        let gated = pred && !reject.contains(&base);
        // Gold A′: tugallangan lug'at vakolatli.
        let gold_a = lex_completed.contains(&conv);
        // Cross-check gold: o'zbek so'zimi? (hunspell asosiy shakllari)
        let gold_b = hun.contains(tok);

        self.conf_a_all.record(gold_a, pred);
        self.conf_g_all.record(gold_a, gated);
        if covered {
            self.conf_cov_all.record(gold_a, pred);
        } else {
            self.conf_unc_all.record(gold_a, pred);
            self.conf_unc_g_all.record(gold_a, gated);
        }
        if has_sh {
            self.conf_a_sh.record(gold_a, pred);
            self.conf_g_sh.record(gold_a, gated);
            if covered {
                self.conf_cov_sh.record(gold_a, pred);
            } else {
                self.conf_unc_sh.record(gold_a, pred);
                self.conf_unc_g_sh.record(gold_a, gated);
            }
        }
        if has_ch {
            self.conf_a_ch.record(gold_a, pred);
            self.conf_g_ch.record(gold_a, gated);
            if covered {
                self.conf_cov_ch.record(gold_a, pred);
            } else {
                self.conf_unc_ch.record(gold_a, pred);
                self.conf_unc_g_ch.record(gold_a, gated);
            }
        }
        self.conf_b_all.record(gold_b, pred);
        if has_sh {
            self.conf_b_sh.record(gold_b, pred);
        }
        if has_ch {
            self.conf_b_ch.record(gold_b, pred);
        }

        if pred && !covered {
            let e = self.unc_types.entry(base.clone()).or_insert_with(|| UncType {
                conv: conv.clone(),
                has_sh,
                has_ch,
                in_reject: reject.contains(&base),
                ..Default::default()
            });
            e.count += 1;
            if e.ctx.is_empty() {
                e.ctx = context_str(toks, i);
            }
        }
        if pred != gold_a {
            let ctx = context_str(toks, i);
            self.errors_a.add(
                tok,
                if pred { "CONVERT" } else { "keep" },
                if gold_a { "CONVERT" } else { "keep" },
                &ctx,
            );
        }
        if pred != gold_b {
            let ctx = context_str(toks, i);
            self.errors_b.add(
                tok,
                if pred { "CONVERT" } else { "keep" },
                if gold_b { "CONVERT" } else { "keep" },
                &ctx,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ngram::TrainCounter;

    fn tiny_setup() -> (NgramModel, HashSet<String>, HashSet<String>) {
        let mut c = TrainCounter::new();
        c.push_line(&[
            "özbekiston".to_string(),
            "bosh".to_string(),
            "bösh".to_string(),
            "men".to_string(),
        ]);
        let dir = std::env::temp_dir();
        // Unikal nom — testlar parallel ishlaydi (race oldini oladi).
        static SEQ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let p = dir.join(format!(
            "yk_spike_tasks_test_{}.bin",
            SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst)
        ));
        c.save(&p, 1, 1).unwrap();
        let m = NgramModel::load(&p).unwrap();
        let _ = std::fs::remove_file(&p);
        let mut lex = HashSet::new();
        lex.insert("özbekiston".to_string());
        lex.insert("özbek".to_string());
        (m, lex, HashSet::new())
    }

    #[test]
    fn task1_prefers_lexicon_member() {
        let (model, lex, _hun) = tiny_setup();
        // "ozbek" → nomzodlar {ozbek, özbek}; özbek lug'atda + LM da bor.
        let out = decide_task1("ozbek", None, &model, &lex);
        assert_eq!(out, "özbek");
        // "bosh" → nomzodlar {bosh, bösh}; ikkalasi ham lug'atda emas,
        // lekin LM: bosh kontekstda bor, bösh ham bor → lekin lug'atda
        // "bösh" yo'q, "bosh" ham yo'q → faqat LM. bg yonitish uchun
        // hech bo'lmasa nomzod teng bo'lmaydi deb kutamiz emas — shunchaki
        // ishlashini tekshiramiz.
        let out2 = decide_task1("bosh", None, &model, &lex);
        assert!(out2 == "bosh" || out2 == "bösh");
    }

    #[test]
    fn task2_lexicon_rule() {
        let (_model, lex, mut hun) = tiny_setup();
        let mut t2 = Task2Eval::default();
        let toks = vec!["shahar".to_string()];
        hun.insert("shahar".to_string());
        // shahar ne lex ne completed-lug'atda → keep/keep
        t2.step("shahar", &toks, 0, &lex, &lex, &HashSet::new(), &hun);
        assert_eq!(t2.tokens_rule, 1);
        assert_eq!(t2.conf_a_all.tp, 0);
        assert_eq!(t2.conf_a_all.tn, 1);
    }

    #[test]
    fn task2_uncovered_needs_twin() {
        let (_model, _lex0, _hun0) = tiny_setup();
        let mut lex = HashSet::new();
        lex.insert("kengashi".to_string()); // eski shakl lug'atda, twin yo'q
        let hun = HashSet::new();
        let toks = vec!["kengashi".to_string()];

        // Twin YO'Q: uncovered, system CONVERT, gold A′ keep → FP.
        let mut t2 = Task2Eval::default();
        t2.step("kengashi", &toks, 0, &lex, &lex, &HashSet::new(), &hun);
        assert_eq!(t2.conf_unc_all.fp, 1);
        assert_eq!(t2.conf_cov_all.tp, 0);
        assert_eq!(t2.unc_types["kengashi"].count, 1);
        assert_eq!(t2.unc_types["kengashi"].conv, "kengaşi");
        assert!(t2.unc_types["kengashi"].has_sh);

        // Twin QO'SHILGAN (completed lug'at): uncovered, lekin gold A′ CONVERT → TP.
        let mut completed = lex.clone();
        completed.insert("kengaşi".to_string());
        let mut t3 = Task2Eval::default();
        t3.step("kengashi", &toks, 0, &lex, &completed, &HashSet::new(), &hun);
        assert_eq!(t3.conf_unc_all.tp, 1);
        assert_eq!(t3.conf_unc_all.fp, 0);
    }

    #[test]
    fn task2_covered_and_gate() {
        let (_model, _lex0, _hun0) = tiny_setup();
        let mut lex = HashSet::new();
        lex.insert("chill".to_string()); // chet til so'zi (lug'atda)
        lex.insert("shahar".to_string());
        lex.insert("şahar".to_string()); // twin allaqachon bor → COVERED
        let hun = HashSet::new();

        // COVERED: conv shakli original lug'atda → construction-agreement TP.
        let mut t2 = Task2Eval::default();
        let toks = vec!["shahar".to_string()];
        t2.step("shahar", &toks, 0, &lex, &lex, &HashSet::new(), &hun);
        assert_eq!(t2.conf_cov_all.tp, 1);
        assert_eq!(t2.unc_types.len(), 0);

        // UNCOVERED + reject gate: chill → gate tizimni to'xtatadi.
        let mut reject = HashSet::new();
        reject.insert("chill".to_string());
        let mut t3 = Task2Eval::default();
        let toks = vec!["chill".to_string()];
        t3.step("chill", &toks, 0, &lex, &lex, &reject, &hun);
        assert_eq!(t3.conf_unc_all.fp, 1); // gate'siz: noto'g'ri konvertatsiya
        assert_eq!(t3.conf_unc_g_all.tn, 1); // gate'li: to'g'ri "qoldirish"
        assert!(t3.unc_types["chill"].in_reject);
    }
}
