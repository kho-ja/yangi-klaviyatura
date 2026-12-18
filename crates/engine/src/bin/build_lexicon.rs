//! `lexicon.txt` + `model.bin` + `english_reject.txt` fayllaridan
//! chastotali, korpus-shovqinidan tozalangan `mmap` binar lug'at (`lexicon.bin`)
//! quruvchi CLI utilita.
//!
//! Ishlatish:
//!   cargo run --release -p yangi-klaviyatura-engine --bin build_lexicon -- \
//!     --lexicon data/lexicon.txt \
//!     --model data/model.bin \
//!     --reject data/english_reject.txt \
//!     --out data/lexicon.bin
//!
//! Yoki bitta katalog berilsa:
//!   cargo run --release -p yangi-klaviyatura-engine --bin build_lexicon -- \
//!     --data target/release/data [--out /tmp/lexicon.bin]

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

use yangi_klaviyatura_engine::lexicon::{build_binary_lexicon_from_files, MmapLexicon};

fn usage() -> &'static str {
    "Ishlatish:\n\
     \x20 build_lexicon --lexicon <lexicon.txt> [--model <model.bin>] [--reject <english_reject.txt>] --out <lexicon.bin>\n\
     \x20 build_lexicon --data <data_dir> [--out <lexicon.bin>]"
}

fn next_arg(args: &[String], i: &mut usize, flag: &str) -> Result<PathBuf, String> {
    *i += 1;
    args.get(*i)
        .map(PathBuf::from)
        .ok_or_else(|| format!("{flag} uchun qiymat kerak"))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args.iter().any(|a| a == "-h" || a == "--help") {
        println!("{}", usage());
        return ExitCode::SUCCESS;
    }

    let mut data_dir: Option<PathBuf> = None;
    let mut lexicon_path: Option<PathBuf> = None;
    let mut model_path: Option<PathBuf> = None;
    let mut reject_path: Option<PathBuf> = None;
    let mut out_path: Option<PathBuf> = None;

    let mut i = 0usize;
    while i < args.len() {
        let res = match args[i].as_str() {
            "--data" => next_arg(&args, &mut i, "--data").map(|p| data_dir = Some(p)),
            "--lexicon" => next_arg(&args, &mut i, "--lexicon").map(|p| lexicon_path = Some(p)),
            "--model" => next_arg(&args, &mut i, "--model").map(|p| model_path = Some(p)),
            "--reject" => next_arg(&args, &mut i, "--reject").map(|p| reject_path = Some(p)),
            "--out" => next_arg(&args, &mut i, "--out").map(|p| out_path = Some(p)),
            other => Err(format!("noma'lum argument: {other}")),
        };
        if let Err(err) = res {
            eprintln!("xato: {err}\n{}", usage());
            return ExitCode::FAILURE;
        }
        i += 1;
    }

    if let Some(dir) = data_dir {
        lexicon_path.get_or_insert_with(|| dir.join("lexicon.txt"));
        if model_path.is_none() {
            let candidate = dir.join("model.bin");
            if candidate.exists() {
                model_path = Some(candidate);
            }
        }
        if reject_path.is_none() {
            let candidate = dir.join("english_reject.txt");
            if candidate.exists() {
                reject_path = Some(candidate);
            }
        }
        out_path.get_or_insert_with(|| dir.join("lexicon.bin"));
    }

    let Some(lexicon_path) = lexicon_path else {
        eprintln!("xato: --lexicon yoki --data kerak\n{}", usage());
        return ExitCode::FAILURE;
    };
    let Some(out_path) = out_path else {
        eprintln!("xato: --out yoki --data kerak\n{}", usage());
        return ExitCode::FAILURE;
    };

    let t0 = Instant::now();
    let stats = match build_binary_lexicon_from_files(
        &lexicon_path,
        model_path.as_deref(),
        reject_path.as_deref(),
        &out_path,
    ) {
        Ok(stats) => stats,
        Err(err) => {
            eprintln!("lexicon.bin qurishda xato: {err}");
            return ExitCode::FAILURE;
        }
    };
    let build_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let t_load = Instant::now();
    let loaded = match MmapLexicon::load(&out_path) {
        Ok(lex) => lex,
        Err(err) => {
            eprintln!("qurilgan lexicon.bin ni tekshirishda xato: {err}");
            return ExitCode::FAILURE;
        }
    };
    let load_ms = t_load.elapsed().as_secs_f64() * 1000.0;

    println!("lexicon.bin tayyor: {}", out_path.display());
    println!(
        "  kirish: {} so'z | modeldan qo'shildi: {} | inglizcha tozalangan: {} | shovqin to'qnashuvlari olib tashlandi: {}",
        stats.input_words,
        stats.model_words_added,
        stats.english_artifacts_pruned,
        stats.noise_collisions_pruned
    );
    println!(
        "  chiqish: {} so'z, {} bayt ({:.2} MB)",
        loaded.len(),
        stats.output_bytes,
        stats.output_bytes as f64 / (1024.0 * 1024.0)
    );
    println!("  qurish vaqti: {build_ms:.1} ms | mmap yuklash vaqti: {load_ms:.3} ms");

    ExitCode::SUCCESS
}
