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

use yangi_klaviyatura_engine::Engine;

/// Resurs papkasini topadi: env → `target/release/data` (repo ildizidan).
fn data_dir() -> Option<PathBuf> {
    if let Ok(dir) = std::env::var("YANGI_KLAVIYATURA_DATA") {
        let path = PathBuf::from(dir);
        return path.join("model.bin").exists().then_some(path);
    }
    let candidate = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("target")
        .join("release")
        .join("data");
    candidate.join("model.bin").exists().then_some(candidate)
}

#[test]
fn quality_bar_98_percent() {
    let Some(dir) = data_dir() else {
        eprintln!("o'tkazib yuborildi: resurs papkasi topilmadi (target/release/data)");
        return;
    };
    let cases_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("data")
        .join("eval-quality.tsv");
    let text = std::fs::read_to_string(&cases_path)
        .unwrap_or_else(|e| panic!("{}: {e}", cases_path.display()));

    let suffix_path = ["suffixes.txt", "uz_UZ.aff"]
        .iter()
        .map(|name| dir.join(name))
        .find(|p| p.exists());

    let mut engine = Engine::new();
    assert!(
        engine.load_resources(
            &dir.join("model.bin"),
            &dir.join("lexicon.txt"),
            Some(&dir.join("english_reject.txt")),
            suffix_path.as_deref(),
        ),
        "resurslar yuklanmadi: {}",
        dir.display()
    );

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
    let Some(dir) = data_dir() else { return };
    let suffix_path = ["suffixes.txt", "uz_UZ.aff"]
        .iter().map(|name| dir.join(name)).find(|p| p.exists());
    let mut engine = Engine::new();
    assert!(engine.load_resources(
        &dir.join("model.bin"), &dir.join("lexicon.txt"),
        Some(&dir.join("english_reject.txt")), suffix_path.as_deref(),
    ));
    engine.set_auto_capitalize(true);

    let cases = [
        ("ozbek shahar. ozbek ", "Özbek şahar. Özbek "),
        ("o'zbek tili! yaxshi ", "Özbek tili! Yaxshi "),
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
