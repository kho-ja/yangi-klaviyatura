//! O'lchovlar: confusion counts, precision/recall, xato to'plagich.

use std::collections::HashMap;

/// Ikki tomonlama qaror konfuzion matritsasi (Task 2 qarorlari uchun).
#[derive(Default, Clone, Copy)]
pub struct Conf {
    pub tp: u64,
    pub fp: u64,
    pub fna: u64,
    pub tn: u64,
}

impl Conf {
    pub fn record(&mut self, gold: bool, pred: bool) {
        match (gold, pred) {
            (true, true) => self.tp += 1,
            (false, true) => self.fp += 1,
            (true, false) => self.fna += 1,
            (false, false) => self.tn += 1,
        }
    }

    pub fn precision(&self) -> Option<f64> {
        let d = self.tp + self.fp;
        if d == 0 {
            None
        } else {
            Some(self.tp as f64 / d as f64)
        }
    }

    pub fn recall(&self) -> Option<f64> {
        let d = self.tp + self.fna;
        if d == 0 {
            None
        } else {
            Some(self.tp as f64 / d as f64)
        }
    }
}

/// Task 1 uchun qo'lda hisoblanadigan konfuzion (TP = to'g'ri AMAL,
/// chunki "tayyorlash" o'zi uchun ham to'g'ri bo'lishi shart emas —
/// lekin bu yerda TP = made ∧ output == gold, shuning uchun
/// required ∧ wrong-output ham FP ham FN bo'ladi).
#[derive(Default, Clone, Copy)]
pub struct Task1Counts {
    pub tokens: u64,
    /// gold ≠ input — tizim konvertatsiya talab qilgan hollar.
    pub required: u64,
    /// required va gold da apostrof yo'q (tizim chiqarishi mumkin emas).
    pub required_unfixable: u64,
    /// required, lekin gold to'liq yasash mumkin (faqat o/g apostroflari).
    pub required_fixable: u64,
    /// tizim konvertatsiya qilgan (output ≠ input).
    pub made: u64,
    /// made ∧ output == gold.
    pub correct: u64,
    /// hech narsa qilmagan va kerak ham emas edi.
    pub left_ok: u64,
}

impl Task1Counts {
    pub fn precision(&self) -> Option<f64> {
        if self.made == 0 {
            None
        } else {
            Some(self.correct as f64 / self.made as f64)
        }
    }

    pub fn recall(&self) -> Option<f64> {
        if self.required == 0 {
            None
        } else {
            Some(self.correct as f64 / self.required as f64)
        }
    }

    pub fn recall_fixable(&self) -> Option<f64> {
        if self.required_fixable == 0 {
            None
        } else {
            Some(self.correct as f64 / self.required_fixable as f64)
        }
    }

    /// made-da noto'g'ri konvertatsiyalar (FP soni).
    pub fn fp(&self) -> u64 {
        self.made - self.correct
    }

    /// required.lar orasida to'g'ri bo'lmaganlar (FN soni).
    pub fn fn_(&self) -> u64 {
        self.required - self.correct
    }
}

/// Xato misollari: (input, tizim chiqishi, gold) → son + bitta kontekst.
pub struct ErrCollector {
    map: HashMap<(String, String, String), (u64, String)>,
}

impl Default for ErrCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl ErrCollector {
    pub fn new() -> Self {
        Self {
            map: HashMap::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn add(&mut self, input: &str, pred: &str, gold: &str, ctx: &str) {
        let key = (input.to_string(), pred.to_string(), gold.to_string());
        let e = self.map.entry(key).or_insert_with(|| (0, ctx.to_string()));
        e.0 += 1;
    }

    /// Eng ko'p uchraydigan N ta xato (kamayish tartibida, tenglikda — kalit bo'yicha).
    pub fn top(&self, n: usize) -> Vec<((String, String, String), u64, String)> {
        let mut v: Vec<((String, String, String), u64, String)> = self
            .map
            .iter()
            .map(|(k, (c, x))| (k.clone(), *c, x.clone()))
            .collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        v.truncate(n);
        v
    }
}

/// Kontekst qurish: oldingi 3, hozirgi, keyingi 3 token (xato yozilganda).
pub fn context_str(toks: &[String], i: usize) -> String {
    let start = i.saturating_sub(3);
    let end = (i + 4).min(toks.len());
    let mut s = String::new();
    for (j, t) in toks[start..end].iter().enumerate() {
        if j > 0 {
            s.push(' ');
        }
        if start + j == i {
            s.push_str("[");
            s.push_str(t);
            s.push_str("]");
        } else {
            s.push_str(t);
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conf_math() {
        let mut c = Conf::default();
        c.record(true, true);
        c.record(true, false);
        c.record(false, true);
        c.record(false, false);
        assert_eq!((c.tp, c.fp, c.fna, c.tn), (1, 1, 1, 1));
        assert_eq!(c.precision(), Some(0.5));
        assert_eq!(c.recall(), Some(0.5));
    }

    #[test]
    fn task1_counts_math() {
        let t = Task1Counts {
            tokens: 10,
            required: 4,
            required_unfixable: 1,
            required_fixable: 3,
            made: 5,
            correct: 3,
            left_ok: 5,
        };
        assert_eq!(t.precision(), Some(0.6));
        assert_eq!(t.recall(), Some(0.75));
        assert_eq!(t.recall_fixable(), Some(1.0));
        assert_eq!(t.fp(), 2);
        assert_eq!(t.fn_(), 1);
    }
}
