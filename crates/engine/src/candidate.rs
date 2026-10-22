//! Task 1 uchun nomzod generatsiyasi: tutuq belgisiz kiritishdan
//! (masalan "ozbek") bir nechta yangi-alifbo nomzodi yasash.
//!
//! Qoida: apostrof faqat `o`/`g` dan keyin qo'shilishi mumkin (yadrodagi
//! aniq qoida shunday). Har bir `o`/`g` pozitsiyasiga apostrof qo'shilsa-
//! qilinmasligining kombinatsiyasi (kamida 4 ta pozitsiya bo'lsa 2^k,
//! ko'p bo'lsa faqat +0 yoki +1 qo'shish). Nomzodlar AP POSTROFSIZ
//! kiritishdan yasalanadi va `yangi-klaviyatura-core` orqali yangi
//! alifboga o'tkaziladi — hech qachon oraliq "o'zbek" ko'rinishi saqlanmaydi.

use crate::normalize::to_new_alphabet;

/// 4 dan ko'p o/g bo'lsa — kombinatsiyalar oshib ketmasligi uchun cheklov.
const MAX_FULL_POS: usize = 4;

/// `input` — apostroflari olib tashlangan so'z ("ozbek").
/// Qaytarilgan nomzodlar: kamidan ko'pgina apostrofga (tartiblangan:
/// avval hech qo'shilmagan, keyin bittadan, keyin ikkitadan...).
/// Har bir nomzod — yangi alifboda.
pub fn task1_candidates(input: &str) -> Vec<String> {
    let chars: Vec<char> = input.chars().collect();
    let positions: Vec<usize> = chars
        .iter()
        .enumerate()
        .filter(|(_, c)| **c == 'o' || **c == 'g')
        .map(|(i, _)| i)
        .collect();
    let k = positions.len();

    let mut masks: Vec<u32> = Vec::new();
    if k <= MAX_FULL_POS {
        for m in 0u32..(1u32 << k) {
            masks.push(m);
        }
    } else {
        masks.push(0);
        for i in 0..k {
            masks.push(1u32 << i);
        }
    }
    // Kam apostrofli avval — berkitilgan (tie) holatda "o'zgartirmaslik"
    // ustunlik qiladi.
    masks.sort_by_key(|m| m.count_ones());

    let mut out = Vec::with_capacity(masks.len());
    for m in masks {
        let mut insert = vec![false; chars.len()];
        for (pi, &pos) in positions.iter().enumerate() {
            if m & (1u32 << pi) != 0 {
                insert[pos] = true;
            }
        }
        let mut built = String::with_capacity(chars.len() + m.count_ones() as usize);
        for (i, c) in chars.iter().enumerate() {
            built.push(*c);
            if insert[i] {
                built.push('\'');
            }
        }
        out.push(to_new_alphabet(&built));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_word() {
        let c = task1_candidates("ozbek");
        assert_eq!(c, vec!["ozbek", "özbek"]);
    }

    #[test]
    fn two_positions() {
        // "goz": g@0, o@1 → 4 nomzod (kam → ko'p apostrof).
        let c = task1_candidates("goz");
        assert_eq!(c, vec!["goz", "ğoz", "göz", "ğöz"]);
    }

    #[test]
    fn both_o_and_g() {
        let c = task1_candidates("ogil");
        // 4 nomzod: hech, o', g', o'g'
        assert_eq!(c, vec!["ogil", "ögil", "oğil", "öğil"]);
    }

    #[test]
    fn no_positions_only_identity() {
        // o/g umuman yo'q — bitta nomzod.
        assert_eq!(task1_candidates("qalam"), vec!["qalam"]);
    }
}
