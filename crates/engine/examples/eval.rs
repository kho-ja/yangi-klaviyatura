//! T4 (#3): jo'natiladigan engine ustida sifat o'lchovi.
//!
//! Ishlatish:
//!   cargo run --release -p yangi-klaviyatura-engine --example eval -- \
//!       target/release/data crates/engine/data/eval-quality.tsv
//!
//! Fayl formati: har satrda `kirish<TAB>kutilgan`.
//! Bo'sh satrlar va `#` bilan boshlangan satrlar o'tkazib yuboriladi.
//!
//! Kutilgan maydon `?` bo'lsa — satr **o'lchanmaydi**: dvigatelning haqiqiy
//! natijasi `<cases>.actual.tsv` fayliga yoziladi. Bu yangi misollarni
//! qo'shayotganda "nima chiqadi" ni ko'rish uchun (keyin `?` o'rniga
//! tasdiqlangan kutilgan qiymat yoziladi).
//!
//! Natija: aniqlik = to'g'ri / jami. 98% dan past bo'lsa exit code 1 —
//! shu bilan bar test sifatida ishlatiladi (CI yoki qo'lda).

use std::path::Path;

use yangi_klaviyatura_engine::Engine;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 2 {
        eprintln!("ishlatish: eval <data_dir> <cases.tsv>");
        std::process::exit(2);
    }
    let data_dir = Path::new(&args[0]);
    let cases_path = Path::new(&args[1]);

    // Qo'shimchalar: `suffixes.txt` (korpusdan, litsenziya toza) ustuvor;
    // `uz_UZ.aff` faqat eski ma'lumotlar uchun zaxira.
    let suffix_path = ["suffixes.txt", "uz_UZ.aff"]
        .iter()
        .map(|name| data_dir.join(name))
        .find(|p| p.exists());

    let mut engine = Engine::new();
    let loaded = engine.load_resources(
        &data_dir.join("model.bin"),
        &data_dir.join("lexicon.txt"),
        Some(&data_dir.join("english_reject.txt")),
        suffix_path.as_deref(),
    );
    if !loaded {
        eprintln!("resurslar yuklanmadi: {}", data_dir.display());
        std::process::exit(2);
    }

    let text = match std::fs::read_to_string(cases_path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("fayl o'qilmadi ({}): {e}", cases_path.display());
            std::process::exit(2);
        }
    };

    let mut total = 0usize;
    let mut correct = 0usize;
    let mut shown = 0usize;
    let mut probed: Vec<String> = Vec::new();

    for (index, raw_line) in text.lines().enumerate() {
        let line = raw_line.trim_end_matches('\r');
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        let Some((input, expected)) = line.split_once('\t') else {
            eprintln!("{}: TAB topilmadi", index + 1);
            continue;
        };
        let probe = expected.trim() == "?";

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

        if probe {
            probed.push(format!("{input}\t{screen}"));
            continue;
        }
        total += 1;

        if screen == expected {
            correct += 1;
        } else if shown < 20 {
            shown += 1;
            // Konsol kod sahifasi o'zbek harflarini buzadi — escape ishlatamiz.
            println!(
                "xato {}: kirish={:?} kutilgan={:?} natija={:?}",
                index + 1,
                input.escape_default().to_string(),
                expected.escape_default().to_string(),
                screen.escape_default().to_string()
            );
        }
    }

    if !probed.is_empty() {
        let out_path = cases_path.with_extension("actual.tsv");
        let mut body = String::from("# kirish\tnatija (o'lchov emas — `?` satrlar)\n");
        for line in &probed {
            body.push_str(line);
            body.push('\n');
        }
        match std::fs::write(&out_path, body) {
            Ok(()) => println!(
                "o'lchanmagan satrlar: {} → {}",
                probed.len(),
                out_path.display()
            ),
            Err(e) => eprintln!("actual fayl yozilmadi: {e}"),
        }
    }

    let accuracy = if total == 0 {
        0.0
    } else {
        correct as f64 / total as f64
    };
    println!(
        "jami: {total}, to'g'ri: {correct}, aniqlik: {:.2}%",
        accuracy * 100.0
    );

    if total == 0 {
        // Faqat `?` satrlar — o'lchov yo'q, bar tekshirilmaydi.
        return;
    }
    if accuracy < 0.98 {
        eprintln!("98% bar bajarilmadi");
        std::process::exit(1);
    }
}
