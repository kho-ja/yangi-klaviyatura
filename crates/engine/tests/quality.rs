//! T4 (#3): sifat o'lchovi — `98%` bar **test sifatida**.
//!
//! Oltin misollar: `data/eval-quality.tsv` (kirish<TAB>kutilgan).
//! Resurslar (model, lug'at) `target/release/data/` da bo'ladi — ular
//! `data/` kabi git'ga kirmaydi (litsenziya). Agar papka topilmasa test
//! **o'tkazib yuboriladi** (yangi klonda `cargo test` yashil qolishi uchun).
//!
//! Papkani almashtirish: `YANGI_KLAVIYATURA_DATA=<yo'l> cargo test`.
//!
//! Nima uchun test: 98% barni qo'lda emas, CI ham tekshiradi. Har bir yangi
//! xato misoli datasetga qo'shiladi — shunda regressiya darhol ko'rinadi.

use std::path::{Path, PathBuf};

use yangi_klaviyatura_engine::resources::ResourcePaths;
use yangi_klaviyatura_engine::Engine;

/// Resurslar yo'q bo'lsa sinovni o'tkazib yuboramiz, buzilgan bo'lsa xatoni ko'rsatamiz.
fn test_engine() -> Option<(Engine, PathBuf)> {
    let dir = std::env::var_os("YANGI_KLAVIYATURA_DATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/release/data"));
    let paths = ResourcePaths::discover(&dir);
    if !paths.model.is_file() {
        eprintln!("o'tkazib yuborildi: model topilmadi ({})", dir.display());
        return None;
    }
    let engine = paths
        .load()
        .unwrap_or_else(|| panic!("resurslar yuklanmadi: {}", dir.display()));
    Some((engine, dir))
}

#[test]
fn quality_bar_98_percent() {
    let Some((mut engine, _)) = test_engine() else {
        return;
    };
    let cases_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("data")
        .join("eval-quality.tsv");
    let text = std::fs::read_to_string(&cases_path)
        .unwrap_or_else(|e| panic!("{}: {e}", cases_path.display()));

    let mut total = 0usize;
    let mut correct = 0usize;
    let mut failures: Vec<String> = Vec::new();

    for line in text.lines() {
        let line = line.trim_end_matches('\r');
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        let Some((input, expected)) = line.split_once('\t') else {
            panic!("TAB topilmadi: {line:?}");
        };
        if expected.trim() == "?" {
            continue;
        }
        total += 1;

        engine.reset_word();
        let mut screen = String::new();
        for ch in input.chars() {
            for output in engine.push(ch) {
                output.apply_to(&mut screen);
            }
        }
        for output in engine.flush() {
            output.apply_to(&mut screen);
        }

        if screen == expected {
            correct += 1;
        } else {
            failures.push(format!("{input:?} → {screen:?} (kutilgan {expected:?})"));
        }
    }

    assert!(total > 0, "dataset bo'sh");
    let accuracy = correct as f64 / total as f64;
    assert!(
        accuracy >= 0.98,
        "98% bar bajarilmadi: {correct}/{total} ({:.2}%)\n{}",
        accuracy * 100.0,
        failures.join("\n")
    );
}

/// T11: ixtiyoriy rejim yoqilganda ham alohida oltin misollar o'lchanadi.
#[test]
fn auto_capitalize_quality() {
    let Some((mut engine, _)) = test_engine() else {
        return;
    };
    engine.set_auto_capitalize(true);

    let cases = [
        ("ozbek shahar. ozbek ", "Özbek şahar. Özbek "),
        ("o'zbek tili! yaxshi ", "Özbek tili! Yaxşi "),
    ];
    for (input, expected) in cases {
        let mut screen = String::new();
        for ch in input.chars() {
            for output in engine.push(ch) { output.apply_to(&mut screen); }
        }
        for output in engine.flush() { output.apply_to(&mut screen); }
        assert_eq!(screen, expected, "kirish: {input:?}");
        engine.reset_word();
    }
}

/// T12 (ADR-0006): inglizcha so'zlar to'plamida 0 ta noto'g'ri konvertatsiya
/// va apostrofli `o'clock` / `yo'l` xatti-harakati.
#[test]
fn english_revert_quality() {
    let Some((mut engine, dir)) = test_engine() else {
        return;
    };

    // Apostrofli inglizcha va o'zbekcha misollar.
    for (input, expected) in [
        ("tog'riladi ", "töğriladi "),
        ("ozgartirish ", "özgartiriş "),
        ("yaxshilab ", "yaxşilab "),
        ("yaxshiroq ", "yaxşiroq "),
        ("ishlavotti ", "işlavotti "),
        ("5 o'clock ", "5 o'clock "),
        ("O'Brien ", "O'Brien "),
        ("g'day ", "g'day "),
        ("yo'l ", "yöl "),
        ("o'n ", "ön "),
        ("to'p ", "töp "),
        ("o'z ", "öz "),
    ] {
        engine.reset_word();
        let mut screen = String::new();
        for ch in input.chars() {
            for output in engine.push(ch) {
                output.apply_to(&mut screen);
            }
        }
        assert_eq!(screen, expected, "kirish: {input:?}");
    }

    // english_reject.txt dagi barcha inglizcha so'zlar o'zgarishsiz qolishi kerak.
    let reject_text = std::fs::read_to_string(dir.join("english_reject.txt")).unwrap();
    let mut failures = Vec::new();
    for line in reject_text.lines() {
        let word = line.trim();
        if word.is_empty() || word.starts_with('#') {
            continue;
        }
        engine.reset_word();
        let got = engine.preview_word(word);
        if got != word {
            failures.push(format!("{word:?} → {got:?}"));
        }
    }
    assert!(
        failures.is_empty(),
        "inglizcha so'zlar noto'g'ri konvertatsiya qilindi ({}):\n{}",
        failures.len(),
        failures.iter().take(20).cloned().collect::<Vec<_>>().join("\n")
    );
}
