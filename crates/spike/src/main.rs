//! Offline evaluation spike — ikki vazifa, bitta o'lchov zanjiri.
//!
//! ```text
//! spike train --words data/uz-wiki.txt.gz --out data/model.bin [--min-uni N] [--min-bi N]
//! spike complete-lexicon --in data/uzbek_words.txt --out data/uzbek_words_completed.txt \
//!     [--reject data/english_reject.txt] [--stats data/twin-completion-stats.md]
//! spike eval  --model data/model.bin --eval data/news-all.txt \
//!             --lexicon data/uzbek_words.txt --hunspell data/uz_UZ.dic \
//!             [--gold-lexicon data/uzbek_words_completed.txt] \
//!             [--reject data/english_reject.txt] \
//!             [--uncovered-types data/task2-uncovered-types.tsv] \
//!             [--max-tokens N] [--stride N] [--report PATH]
//! ```
//!
//! Vazifalar (qaror qabul qilingan — qayta ko'rilmaydi):
//! - **Task 1 (DECISIVE)**: tutuq belgisiz kiritish → apostrof tiklash
//!   (o'→ö, g'→ğ). Oltin = eval so'zining eski yozuvi qoidal konvertatsiyasi.
//! - **Task 2 (ikkinchi)**: sh→ş / ch→ç qarori. Oltin — lug'at (ikkala tomon
//!   ham lug'atga asoslanadi, bu optimistik tarafkashlik hisobotda tan olinadi;
//!   mustaqil hunspell lug'ati bilan cross-check ham beriladi).
//!
//! Metrikalar: **precision = to'g'ri konvertatsiyalar / barcha konvertatsiyalar**
//! (kema 98% — shipp bar), recall = to'g'ri / oltin talab qilgan konvertatsiyalar
//! (faqat hisobot, bloklamaydi).
//!
//! **Gold-fix qayta o'lchovi** (`--gold-lexicon`): oltin = `complete-lexicon`
//! bilan to'ldirilgan lug'at (sh→ş, ch→ç qoida-twinlari). Tizim §4 dagidek
//! ORIGINAAL lug'at bilan qaror qiladi; natijalar COVERED (konvertatsiya
//! shakli original lug'atda — construction-limited) va UNCOVERED (yo'q —
//! decisive, adjudication shu yerda) bo'yicha ajratiladi. `--reject` gate:
//! bazaviy shakl chet-til reject ro'yxatida bo'lsa konvertatsiya qilinmaydi.

mod metrics;
mod tasks;

// O'lchash vositasi — mantiq `yangi-klaviyatura-engine` da yashaydi
// (mahsulot shu yerdan foydalanadi), spike faqat o'lchaydi.
pub use yangi_klaviyatura_engine::{candidate, lexicon, ngram, normalize};

use metrics::ErrCollector;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::Instant;

const SHIP_BAR: f64 = 0.98;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("train") => cmd_train(&args[2..]),
        Some("complete-lexicon") => cmd_complete_lexicon(&args[2..]),
        Some("eval") => cmd_eval(&args[2..]),
        Some("english-fp") => cmd_english_fp(&args[2..]),
        Some("audit-apostrophe") => cmd_audit_apostrophe(&args[2..]),
        Some("audit-prefix") => cmd_audit_prefix(&args[2..]),
        Some("lex-query") => cmd_lex_query(&args[2..]),
        Some("build-lexicon") => cmd_build_lexicon(&args[2..]),
        Some("build-suffixes") => cmd_build_suffixes(&args[2..]),
        _ => {
            eprintln!(
                "usage:\n  spike train --words <txt|gz> --out <model.bin> [--min-uni N] [--min-bi N] [--max-words N]\n  spike complete-lexicon --in <uzbek_words.txt> --out <completed.txt> [--reject <list.txt>] [--stats <path>]\n  spike build-lexicon --corpus <a.txt.gz,b.txt> --out <lexicon.txt> [--min-count N] [--reject <list.txt>]\n  spike build-suffixes --lexicon <lexicon.txt> --out <suffixes.txt> [--min-stems N] [--min-len N] [--max-len N] [--limit N]\n  spike eval --model <model.bin> --eval <txt|gz> --lexicon <uzbek_words.txt> --hunspell <uz_UZ.dic> [--gold-lexicon <completed.txt>] [--reject <list.txt>] [--uncovered-types <tsv>] [--max-tokens N] [--stride N] [--report <path>]"
            );
            std::process::exit(2);
        }
    }
}

fn opt(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1).cloned())
}

fn req(args: &[String], name: &str) -> String {
    opt(args, name).unwrap_or_else(|| panic!("missing required flag {}", name))
}

fn num<T: std::str::FromStr>(args: &[String], name: &str, default: T) -> T {
    opt(args, name)
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

// ------------------------------------------------------------------ train --

fn cmd_train(args: &[String]) {
    let words_path = PathBuf::from(req(args, "--words"));
    let out_path = PathBuf::from(req(args, "--out"));
    let min_uni = num(args, "--min-uni", 10u64);
    let min_bi = num(args, "--min-bi", 10u32);
    let max_words = num(args, "--max-words", u64::MAX);

    eprintln!(
        "train: reading {} → counting (min_uni={}, min_bi={}, max_words={})",
        words_path.display(),
        min_uni,
        min_bi,
        max_words
    );

    let reader = normalize::open_reader(&words_path).expect("open train corpus");
    let mut counter = ngram::TrainCounter::new();
    let mut conv: Vec<String> = Vec::with_capacity(128);
    let mut next_report = 10_000_000u64;
    let t0 = Instant::now();
    for line in normalize::Lines::new(reader) {
        if counter.total >= max_words {
            break;
        }
        let toks = normalize::tokenize_line(&line, 2);
        if toks.is_empty() {
            continue;
        }
        conv.clear();
        for t in &toks {
            conv.push(normalize::to_new_alphabet(t));
        }
        counter.push_line(&conv);
        if counter.total >= next_report {
            eprintln!("  ... {} words", counter.total);
            next_report += 10_000_000;
        }
    }
    let count_dt = t0.elapsed();

    eprintln!("saving model…");
    let stats = counter
        .save(&out_path, min_uni, min_bi)
        .expect("save model");
    let size = std::fs::metadata(&out_path).map(|m| m.len()).unwrap_or(0);

    println!("## MODEL (train)");
    println!("- file: `{}`", out_path.display());
    println!("- train words counted: {}", counter.total);
    println!("- distinct words (in-memory): {}", counter.words.len());
    println!("- distinct bigrams (in-memory): {}", counter.bi.len());
    println!("- kept unigrams (count ≥ {}): {}", min_uni, stats.vocab_kept);
    println!("- kept bigrams (count ≥ {}): {}", min_bi, stats.bi_kept);
    println!(
        "- **model size: {} bytes ({:.2} MiB)**",
        size,
        size as f64 / (1024.0 * 1024.0)
    );
    println!(
        "- count+save time: {:.1}s ({:.0} words/s)",
        count_dt.as_secs_f64(),
        counter.total as f64 / count_dt.as_secs_f64().max(1e-9)
    );
}

// ------------------------------------------------------- complete-lexicon --

/// Qoida bilan twin-lug'at yasaydi (gold-fix 1-qadam).
///
/// **Aniq qoida (R)**: har bir `uzbek_words.txt` kiruvchisi uchun (kichik
/// harf, apostrof U+0027 ga normallashtirilgan):
/// agar kiruvchi `sh` yoki `ch` digestini O'Z ichida BO'LSA va kiruvchi
/// reject ro'yxatida BO'LMASA → twin = global `sh`→`ş`, `ch`→`ç`
/// (chapdan o'ngga, ustma-ust — `convert_digraphs`); twin ≠ kiruvchi va
/// yangi lug'atda yo'q bo'lsa → qo'shiladi.
/// Eslatma: `s'h`/`c'h` (apostrof bilan ajratilgan) hech qachon digestga
/// mos kelmaydi — `build_dictionaries.py` dagi syllable-protection sharti
/// o'z-o'zidan bajariladi.
fn cmd_complete_lexicon(args: &[String]) {
    let in_path = PathBuf::from(req(args, "--in"));
    let out_path = PathBuf::from(req(args, "--out"));
    let reject_path = opt(args, "--reject").map(PathBuf::from);
    let stats_path = opt(args, "--stats").map(PathBuf::from);

    let lex = lexicon::load_word_list(&in_path).expect("load lexicon");
    let reject: HashSet<String> = match &reject_path {
        Some(p) => lexicon::load_word_list(p).expect("load reject list"),
        None => HashSet::new(),
    };

    let mut entries: Vec<&String> = lex.iter().collect();
    entries.sort(); // deterministik chiqish

    let mut n_sh = 0u64;
    let mut n_ch = 0u64;
    let mut n_both = 0u64;
    let mut n_shch = 0u64; // sh yoki ch ichgan kiruvchilar
    let mut twins_added = 0u64;
    let mut twins_preexisting = 0u64;
    let mut skipped_reject = 0u64;
    let mut added: HashSet<String> = HashSet::new();

    for w in &entries {
        let has_sh = w.contains("sh");
        let has_ch = w.contains("ch");
        if !has_sh && !has_ch {
            continue;
        }
        n_shch += 1;
        if has_sh {
            n_sh += 1;
        }
        if has_ch {
            n_ch += 1;
        }
        if has_sh && has_ch {
            n_both += 1;
        }
        if reject.contains(w.as_str()) {
            skipped_reject += 1;
            continue;
        }
        let t = normalize::convert_digraphs(w);
        if lex.contains(&t) || added.contains(&t) {
            twins_preexisting += 1;
        } else {
            added.insert(t);
            twins_added += 1;
        }
    }

    let mut tw: Vec<&String> = added.iter().collect();
    tw.sort();
    let mut out = String::with_capacity(16 << 20);
    for w in &entries {
        out.push_str(w);
        out.push('\n');
    }
    for t in &tw {
        out.push_str(t);
        out.push('\n');
    }
    std::fs::write(&out_path, &out).expect("write completed lexicon");
    let size = std::fs::metadata(&out_path).map(|m| m.len()).unwrap_or(0);

    let md = format!(
        "## Twin completion (complete-lexicon)\n\n\
         - rule: entry contains `sh`/`ch` AND entry not in reject list → twin = global `sh`→`ş`, `ch`→`ç` (left-to-right; apostrophe-separated `s'h`/`c'h` never match by construction)\n\
         - input file: `{}` — {} distinct entries\n\
         - entries containing sh: {}; containing ch: {}; containing both: {}; containing sh or ch: {}\n\
         - reject list: {} entries ({} sh/ch-entries skipped from twinning)\n\
         - twins added: {}; twins already present in lexicon: {}\n\
         - output file: `{}` — {} entries, {} bytes\n",
        in_path.display(),
        lex.len(),
        n_sh,
        n_ch,
        n_both,
        n_shch,
        reject.len(),
        skipped_reject,
        twins_added,
        twins_preexisting,
        out_path.display(),
        lex.len() + twins_added as usize,
        size
    );
    print!("{}", md);
    if let Some(p) = stats_path {
        std::fs::write(&p, &md).expect("write stats");
    }
}

// -------------------------------------------------------------- english-fp --

/// Ingliz/chet el matnidagi xato konvertatsiya (FP) ulushi.
///
/// Eval korpusi deyarli to'liq o'zbekcha — u chet el so'zlaridagi FP ni
/// umuman o'lchamaydi. Bu buyruq shuni o'lchaydi: ingliz ro'yxatidagi
/// har bir so'zga tizimning qoidasi qo'llaniladi
/// (`base ∈ lug'at || convert(base) ∈ lug'at`) va qaysi biri konvertatsiya
/// qilinishi hisoblanadi.
fn cmd_english_fp(args: &[String]) {
    let lex_path = PathBuf::from(req(args, "--lexicon"));
    let words_path = PathBuf::from(req(args, "--words"));
    let reject_path = opt(args, "--reject").map(PathBuf::from);
    let out_path = opt(args, "--out").map(PathBuf::from);

    let lex = lexicon::load_word_list(&lex_path).expect("load lexicon");
    let reject: HashSet<String> = match &reject_path {
        Some(p) => lexicon::load_word_list(p).expect("load reject list"),
        None => HashSet::new(),
    };

    let reader = normalize::open_reader(&words_path).expect("open words");
    let mut total = 0u64;
    let mut converted: Vec<(String, String)> = Vec::new();
    for line in normalize::Lines::new(reader) {
        for w in line.split_whitespace() {
            let w = w.to_lowercase();
            if w.chars().count() < 2 || !w.chars().all(|c| c.is_ascii_alphabetic()) {
                continue;
            }
            total += 1;
            let conv = normalize::convert_digraphs(&w);
            let pred = lex.contains(&w) || lex.contains(&conv);
            // Gate: bazaviy shakl reject ro'yxatida bo'lsa — konvertatsiya yo'q.
            let gated = pred && !reject.contains(&w);
            if gated {
                converted.push((w.clone(), conv));
            }
        }
    }

    let fp = converted.len() as f64;
    let rate = if total == 0 { 0.0 } else { fp / total as f64 };
    let mut md = String::new();
    md.push_str("## English FP probe\n\n");
    md.push_str(&format!(
        "- words tested: {}\n- would be converted (false positives): {}\n- **FP rate on this word set: {:.4}%**\n- (bar: < 2% — so that a mostly-English text is not mangled)\n\n",
        total,
        converted.len(),
        rate * 100.0
    ));
    md.push_str("### Converted words (all of them)\n\n");
    md.push_str("| input | converted |\n|---|---|\n");
    for (a, b) in &converted {
        md.push_str(&format!("| {} | {} |\n", a, b));
    }
    print!("{}", md);
    if let Some(p) = &out_path {
        std::fs::write(p, &md).expect("write report");
    }
}

// ------------------------------------------------------- audit-apostrophe --

/// `o'`/`g'` → `ö`/`ğ` qoidasining xavfsizligini lug'at orqali tekshiradi.
///
/// Muammo: `o'` belgisi o'zbekchada har doim glottal o' emas — masalan
/// `yo'l` (yo'l) va `yo'q` (yo'q) — ularda apostrof to'liq o' harfi
/// sifatida yozilgan. Nazardagi qoida `yo'l` → `yöl` qilib buzadi.
///
/// Har bir lug'at kiruvchisi uchun (`o'` yoki `g'` bilan):
/// - **CONFLICT**: konvertatsiyalangan shakl ham lug'atda bor → ikkala
///   shakl ham mavjud, qaror lug'at/bigramga bog'liq.
/// - **EXCEPTION**: konvertatsiyalangan shakl lug'atda YO'Q → bu so'z
///   konvertatsiya qilinmasligi kerak (`yo'l`, `yo'q`, `ob'`).
fn cmd_audit_apostrophe(args: &[String]) {
    let lex_path = PathBuf::from(req(args, "--lexicon"));
    let out_path = opt(args, "--out").map(PathBuf::from);
    let lex = lexicon::load_word_list(&lex_path).expect("load lexicon");

    let mut exceptions: Vec<String> = Vec::new();
    let mut conflicts: Vec<String> = Vec::new();
    let mut total_ap = 0usize;

    for w in lex.iter() {
        if !w.contains('\'') {
            continue;
        }
        // Faqat apostrofning oldida o/g turgan holatlar — aynan shular
        // nazardagi qoida bilan tegiladi.
        let chars: Vec<char> = w.chars().collect();
        for i in 0..chars.len().saturating_sub(1) {
            if chars[i + 1] != '\'' {
                continue;
            }
            if !matches!(chars[i], 'o' | 'g') {
                continue;
            }
            total_ap += 1;
            let conv = yangi_klaviyatura_core::process(w);
            if lex.contains(&conv) {
                if !conflicts.contains(w) {
                    conflicts.push(w.clone());
                }
            } else if !exceptions.contains(w) {
                exceptions.push(w.clone());
            }
            break;
        }
    }
    exceptions.sort();
    conflicts.sort();

    let mut md = String::new();
    md.push_str("## Apostrophe-rule safety audit\n\n");
    md.push_str(&format!(
        "- lexicon entries with an apostrophe after o/g: {}\n\
         - **EXCEPTION** (converted form NOT in lexicon → must NOT be converted): {}\n\
         - **CONFLICT** (both forms exist → needs lexicon/LM to decide): {}\n\n",
        total_ap,
        exceptions.len(),
        conflicts.len()
    ));
    md.push_str("### EXCEPTIONS — the immediate rule would corrupt these\n\n");
    md.push_str("| word | would become |\n|---|---|\n");
    for w in &exceptions {
        md.push_str(&format!("| {} | {} |\n", w, yangi_klaviyatura_core::process(w)));
    }
    md.push_str("\n### CONFLICT sample (first 60)\n\n");
    for w in conflicts.iter().take(60) {
        md.push_str(&format!("- {} → {}\n", w, yangi_klaviyatura_core::process(w)));
    }
    print!("{}", md);
    if let Some(p) = &out_path {
        std::fs::write(p, &md).expect("write report");
    }
}

// ------------------------------------------------------------ audit-prefix --

/// Hozirgi so'z prefiksi uchun "darhol konvertatsiya xavfsizmi?" jadvali.
///
/// Muammo: `o'` belgisi har doim glottal o' emas (`yo'l`, `yo'q`, `ob'`).
/// Yechim: agar konvertatsiyalangan prefiks (`yö`) lug'atdagi hech bir
/// so'zni boshlasa, demak konvertatsiya so'zni buzadi — o'sha prefiks uchun
/// darhol konvertatsiya o'chiriladi va so'z chegarasida model hal qiladi.
///
/// Chiqish: `prefix | n_orig | n_conv | verdict`.
fn cmd_audit_prefix(args: &[String]) {
    let lex_path = PathBuf::from(req(args, "--lexicon"));
    let out_path = opt(args, "--out").map(PathBuf::from);
    let lex = lexicon::load_word_list(&lex_path).expect("load lexicon");

    // Lug'atdagi har bir so'zning YANGI alifbo shakli (to'liq konvertatsiya:
    // o'→ö, g'→ğ, sh→ş, ch→ç). Lug'atda eski va yangi shakllar aralash
    // yotadi, shuning uchun prefiks tekshiruvi yangi-shakl fazosida
    // bajariladi.
    //
    // VAQT: konvertatsiya har bir so'z uchun FAQAT BIR MARTA hisoblanadi,
    // keyin prefiks sanagichi to'ldiriladi (O(belgilar)), aks holda
    // prefiks × lug'at = 1.5 mlrd amal bo'lardi.
    let new_form = |w: &str| -> String {
        let d = normalize::convert_digraphs(w);
        yangi_klaviyatura_core::process(&d)
    };

    // Har bir so'z uchun: eski fazodagi prefiks hisoblagichi va yangi
    // fazodagi prefiks hisoblagichi.
    let mut n_orig: HashMap<String, u64> = HashMap::new();
    let mut n_conv: HashMap<String, u64> = HashMap::new();
    let mut prefixes: HashSet<String> = HashSet::new();

    for w in lex.iter() {
        // Eski fazo: so'zning o'z prefikslari (shu prefiks bilan boshlanuvchi
        // so'zlar soni).
        for i in 0..w.len() {
            if !w.is_char_boundary(i) {
                continue;
            }
            *n_orig.entry(w[..i + 1].to_string()).or_insert(0) += 1;
        }
        // Apostrof prefikslarini to'plash (o'/g' dan keyin).
        let chars: Vec<char> = w.chars().collect();
        for i in 0..chars.len().saturating_sub(1) {
            if chars[i + 1] == '\'' && matches!(chars[i], 'o' | 'g') {
                let p: String = chars[..=i + 1].iter().collect();
                prefixes.insert(p);
                break;
            }
        }

        // Yangi fazo: konvertatsiyalangan so'zning prefikslari.
        let nw = new_form(w);
        for i in 0..nw.len() {
            if !nw.is_char_boundary(i) {
                continue;
            }
            *n_conv.entry(nw[..i + 1].to_string()).or_insert(0) += 1;
        }
    }

    let mut rows: Vec<(String, String, u64, u64)> = prefixes
        .iter()
        .map(|p| {
            let conv = new_form(p);
            let o = *n_orig.get(p.as_str()).unwrap_or(&0);
            let c = *n_conv.get(conv.as_str()).unwrap_or(&0);
            (p.clone(), conv, o, c)
        })
        .collect();
    rows.sort();

    let mut md = String::new();
    md.push_str("## Prefix safety table (immediate-conversion guard)\n\n");
    md.push_str("`SAFE` = converted prefix starts ≥1 lexicon word (in new-alphabet space) → immediate conversion plausible.\n");
    md.push_str("`UNSAFE` = converted prefix starts NO lexicon word → immediate conversion would corrupt the word (`yo'` → `yö`).\n\n");
    md.push_str("| prefix | converted | n_orig | n_conv | verdict |\n|---|---|---|---|---|\n");
    let mut n_unsafe = 0usize;
    let mut unsafe_list: Vec<String> = Vec::new();
    for (p, conv, n_orig, n_conv) in &rows {
        let verdict = if *n_conv > 0 {
            "SAFE"
        } else if *n_orig > 0 {
            n_unsafe += 1;
            unsafe_list.push(format!("{} → {}", p, conv));
            "UNSAFE"
        } else {
            "-"
        };
        md.push_str(&format!(
            "| {} | {} | {} | {} | {} |\n",
            p, conv, n_orig, n_conv, verdict
        ));
    }
    md.push_str(&format!("\n- total prefixes: {}\n- UNSAFE prefixes: {}\n", rows.len(), n_unsafe));
    md.push_str("\n### UNSAFE list\n\n");
    for u in &unsafe_list {
        md.push_str(&format!("- {}\n", u));
    }
    print!("{}", md);
    if let Some(p) = &out_path {
        std::fs::write(p, &md).expect("write report");
    }
}

// -------------------------------------------------------------- lex-query --

/// Lug'at bo'yicha tez so'rovlar — yangi alifbo shakllari qanday saqlangan?
fn cmd_lex_query(args: &[String]) {
    let lex_path = PathBuf::from(req(args, "--lexicon"));
    let lex = lexicon::load_word_list(&lex_path).expect("load lexicon");

    // --check bilan aniq so'zlarni tekshirish
    if let Some(list) = opt(args, "--check") {
        let words = std::fs::read_to_string(&list).expect("read check list");
        println!("## So'zlar tekshiruvi ({}):\n", list);
        for w in words.lines().map(|l| l.trim()).filter(|l| !l.is_empty()) {
            let w = w.to_lowercase();
            let in_lex = lex.contains(&w);
            let conv = yangi_klaviyatura_core::process(&w);
            let dig = normalize::convert_digraphs(&w);
            println!(
                "- {:16} lug'atda={:5}  o'->o'={:16} lug'atda={:5}  sh/ch->={:16} lug'atda={:5}",
                w,
                in_lex,
                conv,
                lex.contains(&conv),
                dig,
                lex.contains(&dig)
            );
        }
        println!();
        return;
    }

    let has_new = |w: &str| w.chars().any(|c| matches!(c, 'ö' | 'ğ' | 'ş' | 'ç'));
    let n_new = lex.iter().filter(|w| has_new(w)).count();
    let n_ap = lex.iter().filter(|w| w.contains('\'')).count();

    println!("## Lug'at tarkibi\n");
    println!("- jami kiruvchilar: {}", lex.len());
    println!("- yangi alifbo harfi (ö/ğ/ş/ç) bor kiruvchilar: {}", n_new);
    println!("- apostrofli kiruvchilar: {}", n_ap);
    println!("- ikkalasi ham (apostrof + yangi harf): {}", lex.iter().filter(|w| has_new(w) && w.contains('\'')).count());

    println!("\n## So'z bo'yicha aniq tekshiruv\n");
    for probe in [
        "yo'l", "yoʻl", "yol", "yöl", "yo'q", "yöq", "ob'", "ob", "öb", "ko'z", "köz", "o'zbek",
        "özbek", "özbekiston", "oʻzbek", "g'oya", "ğoya", "gʻoya", "shahar", "şahar", "cho'p",
        "çöp", "cho'p", "so'z", "söz", "to'g'ri", "töğri",
    ] {
        println!("- {:12} → {}", probe, if lex.contains(probe) { "lug'atda" } else { "YO'Q" });
    }

    println!("\n## 'yö' bilan boshlanuvchi kiruvchilar (birinchi 25)\n");    let mut yos: Vec<&String> = lex.iter().filter(|w| w.starts_with("yö")).collect();
    yos.sort();
    for w in yos.iter().take(25) {
        println!("- {}", w);
    }
    println!("jami: {}", yos.len());

    println!("\n## 'yo' bilan boshlanuvchi apostrofli kiruvchilar (birinchi 25)\n");
    let mut yos2: Vec<&String> = lex.iter().filter(|w| w.starts_with("yo'")).collect();
    yos2.sort();
    for w in yos2.iter().take(25) {
        println!("- {}", w);
    }
    println!("jami: {}", yos2.len());
}

// ---------------------------------------------------------- build-lexicon --

/// Korpusdan lug'at quradi — yangi alifbo shaklida.
///
/// Nima uchun o'z lug'atimizni quramiz:
/// - **Tozalik**: tayyor lug'atda iflos kiruvchilar bor (masalan `oziz` —
///   haqiqiy so'z emas, lekin modeldan to'g'ri qarorni bosib qo'yadi).
/// - **Izchillik**: har bir so'z mexanik qoida bilan yangi alifboga
///   o'tkaziladi (o'→ö, g'→ğ, sh→ş, ch→ç) — qisman o'tkazilgan aralash
///   lug'at yo'q.
/// - **Litsenziya**: manba — Vikipediya (CC BY-SA 4.0) va yangiliklar
///   (CC BY 4.0); hosila shu litsenziyalar ostida tarqatiladi.
///
/// Chiqish: har bir satr — bitta so'z (yangi alifbo shakli).
fn cmd_build_lexicon(args: &[String]) {
    let corpora: Vec<String> = args
        .iter()
        .position(|a| a == "--corpus")
        .and_then(|i| args.get(i + 1))
        .map(|s| s.split(',').map(|x| x.trim().to_string()).collect())
        .unwrap_or_else(|| vec!["data/uz-wiki.txt.gz".to_string()]);
    let out_path = PathBuf::from(req(args, "--out"));
    let min_count: u64 = num(args, "--min-count", 5u64);
    let max_words: u64 = num(args, "--max-words", u64::MAX);
    let reject_path = opt(args, "--reject").map(PathBuf::from);
    let digraphs: bool = args.iter().any(|a| a == "--digraphs");

    let reject: HashSet<String> = match &reject_path {
        Some(p) => lexicon::load_word_list(p).expect("load reject list"),
        None => HashSet::new(),
    };

    eprintln!("build-lexicon: {} korpus, min_count={}", corpora.len(), min_count);
    let mut counts: HashMap<String, u64> = HashMap::new();
    let mut total = 0u64;

    for corpus in &corpora {
        let path = PathBuf::from(corpus);
        let reader = normalize::open_reader(&path).expect("open corpus");
        for line in normalize::Lines::new(reader) {
            for tok in normalize::tokenize_line(&line, 2) {
                total += 1;
                if total > max_words {
                    break;
                }
                // Yangi alifbo shakli.
                //
                // **Muhim:** bu yerda faqat `o'→ö`, `g'→ğ` qoidasi
                // qo'llaniladi — `sh`/`ch`→`ş`/`ç` EMAS. Sabab: engine'ning
                // nomzodlar maydoni ham shu fazoda (digraph konvertatsiyasi
                // nomzod tanlangandan keyin qo'llaniladi). Fazolar mos
                // kelmasa lug'at qaror topa olmaydi.
                let new = if digraphs {
                    normalize::convert_digraphs(&tok)
                } else {
                    tok.clone()
                };
                let new = yangi_klaviyatura_core::process(&new);
                *counts.entry(new).or_insert(0) += 1;
            }
        }
        eprintln!("  ... {} so'z ({} ta shakl)", total, counts.len());
    }

    // Ingliz/chet el so'zlari chiqariladi (ular yangi alifboda ham o'zgar
    // bo'lmasligi kerak).
    let mut kept: Vec<(String, u64)> = counts
        .into_iter()
        .filter(|(w, c)| *c >= min_count && !reject.contains(w.as_str()))
        .collect();
    kept.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let mut out = String::with_capacity(kept.len() * 8);
    for (w, _) in &kept {
        out.push_str(w);
        out.push('\n');
    }
    std::fs::write(&out_path, &out).expect("write lexicon");
    let size = std::fs::metadata(&out_path).map(|m| m.len()).unwrap_or(0);
    println!("## Korpusdan lug'at\n");
    println!("- korpuslar: {}", corpora.join(", "));
    println!("- jami so'z (token): {}", total);
    println!("- chiqarilgan shakllar: {}", kept.len());
    println!("- minimal chastota: {}", min_count);
    println!("- fayl: `{}` — {} bayt", out_path.display(), size);
}

// -------------------------------------------------------- build-suffixes --

/// Korpus lug'atidan suffix (qo'shimcha) ro'yxatini hisoblaydi.
///
/// Nima uchun: hosila shakl ("töğrilashining") lug'atda to'liq kam uchraydi,
/// lekin asosi ("töğrilash") bor. Suffixni olib tashlab asosni tekshirish
/// shu klassdagi xatolarni yo'q qiladi. Ilgari bu ro'yxat GPL litsenziyali
/// `uz_UZ.aff` dan olinardi — endi o'z lug'atimizdan hisoblanadi, ya'ni
/// jo'natiladigan fayl litsenziya toza.
///
/// Usul: har bir so'z uchun bo'linish nuqtalari sinaladi; chap qism (asos)
/// lug'atda bo'lsa, o'ng qism suffix deb sanaladi. Turli asoslar soni
/// `--min-stems` dan ko'p bo'lsa — bu haqiqiy qo'shimcha, tasodifiy bo'lak
/// emas.
///
/// Chiqish: har satrda bitta suffix (uzunidan qisqasiga saralanadi).
fn cmd_build_suffixes(args: &[String]) {
    let lexicon_path = PathBuf::from(req(args, "--lexicon"));
    let out_path = PathBuf::from(req(args, "--out"));
    let min_stems: usize = num(args, "--min-stems", 40usize);
    let min_len: usize = num(args, "--min-len", 2usize);
    let max_len: usize = num(args, "--max-len", 8usize);
    let limit: usize = num(args, "--limit", 250usize);

    let words = lexicon::load_word_list(&lexicon_path).expect("load lexicon");
    eprintln!(
        "build-suffixes: {} so'z, uzunlik {min_len}..={max_len}, min_stems={min_stems}",
        words.len()
    );

    // suffix → u bilan qurilgan har xil asoslar soni.
    let mut counts: HashMap<String, usize> = HashMap::new();
    for word in &words {
        let chars: Vec<char> = word.chars().collect();
        let n = chars.len();
        // Asos kamida 4 harf bo'lsin — qisqa bo'laklar tasodifiy mos keladi.
        if n < 4 + min_len {
            continue;
        }
        for len in min_len..=max_len.min(n - 4) {
            let split = n - len;
            let stem: String = chars[..split].iter().collect();
            if !words.contains(&stem) {
                continue;
            }
            let suffix: String = chars[split..].iter().collect();
            *counts.entry(suffix).or_insert(0) += 1;
        }
    }

    let mut kept: Vec<(String, usize)> = counts
        .into_iter()
        .filter(|(_, count)| *count >= min_stems)
        .collect();
    kept.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    kept.truncate(limit);

    let mut out = String::with_capacity(kept.len() * 8);
    for (suffix, _) in &kept {
        out.push_str(suffix);
        out.push('\n');
    }
    std::fs::write(&out_path, &out).expect("write suffixes");

    println!("## Korpusdan suffix ro'yxati\n");
    println!("- lug'at: `{}` ({} so'z)", lexicon_path.display(), words.len());
    println!("- minimal asoslar soni: {min_stems}");
    println!("- suffixlar: {}", kept.len());
    println!("- fayl: `{}` — {} bayt", out_path.display(), out.len());
    println!("\nEng ko'p uchraydigan 20 tasi:\n");
    println!("| suffix | asoslar |");
    println!("|---|---|");
    for (suffix, count) in kept.iter().take(20) {
        println!("| `{suffix}` | {count} |");
    }
}

// ------------------------------------------------------------------- eval --

fn cmd_eval(args: &[String]) {
    let model_path = PathBuf::from(req(args, "--model"));
    let eval_path = PathBuf::from(req(args, "--eval"));
    let lex_path = PathBuf::from(req(args, "--lexicon"));
    let hun_path = PathBuf::from(req(args, "--hunspell"));
    let gold_lex_path = opt(args, "--gold-lexicon").map(PathBuf::from);
    let reject_path = opt(args, "--reject").map(PathBuf::from);
    let unc_types_path = opt(args, "--uncovered-types").map(PathBuf::from);
    let max_tokens: u64 = num(args, "--max-tokens", 3_000_000);
    let stride: u64 = num(args, "--stride", 1);
    let report_path = opt(args, "--report").map(PathBuf::from);

    let model = ngram::NgramModel::load(&model_path).expect("load model");
    let lex = lexicon::load_word_list(&lex_path).expect("load lexicon");
    // Gold A′: tugallangan (qoida-twinli) lug'at; agar berilmagan bo'lsa —
    // originaal (§4 dagi Gold A bilan aynan bir xil o'lchov).
    let gold_lex: HashSet<String> = match &gold_lex_path {
        Some(p) => lexicon::load_word_list(p).expect("load gold lexicon"),
        None => lex.clone(),
    };
    let reject: HashSet<String> = match &reject_path {
        Some(p) => lexicon::load_word_list(p).expect("load reject list"),
        None => HashSet::new(),
    };
    let hun = lexicon::load_hunspell(&hun_path).expect("load hunspell");
    eprintln!(
        "loaded: model vocab {} / bigrams {} (min_uni={}, min_bi={}, total={}), lexicon {}, hunspell {}",
        model.vocab.len(),
        model.bi.len(),
        model.min_uni,
        model.min_bi,
        model.total,
        lex.len(),
        hun.len()
    );

    let model_size = std::fs::metadata(&model_path).map(|m| m.len()).unwrap_or(0);
    let eval_size = std::fs::metadata(&eval_path).map(|m| m.len()).unwrap_or(0);

    let reader = normalize::open_reader(&eval_path).expect("open eval corpus");
    let mut t1 = tasks::Task1Eval::new();
    let mut t2 = tasks::Task2Eval::default();
    let mut prev_id: Option<u32> = None;
    let mut line_idx: u64 = 0;
    let mut next_report = 1_000_000u64;
    let t0 = Instant::now();
    'outer: for line in normalize::Lines::new(reader) {
        if !line_idx.is_multiple_of(stride) {
            line_idx += 1;
            continue;
        }
        line_idx += 1;
        let toks = normalize::tokenize_line(&line, 2);
        if toks.is_empty() {
            continue;
        }
        for i in 0..toks.len() {
            if t1.counts.tokens >= max_tokens {
                break 'outer;
            }
            let out = t1.step(&toks[i], &toks, i, prev_id, &model, &lex);
            prev_id = model.id(&out);
            t2.step(&toks[i], &toks, i, &lex, &gold_lex, &reject, &hun);
        }
        // Jumla (satr) chegarasi — trening bilan bir xil.
        prev_id = None;
        if t1.counts.tokens >= next_report {
            eprintln!("  ... {} tokens", t1.counts.tokens);
            next_report += 1_000_000;
        }
    }
    let wall = t0.elapsed();

    let mut md = String::new();
    emit(
        &mut md,
        &model_path,
        model_size,
        &eval_path,
        eval_size,
        stride,
        &lex,
        &gold_lex,
        &reject,
        &hun,
        &model,
    );
    emit_task1(&mut md, &t1);
    emit_task2(&mut md, &t2);
    emit_timing(&mut md, &t1, t1.counts.tokens, wall);
    if let Some(p) = &unc_types_path {
        write_unc_types(&t2, p);
        eprintln!("uncovered types written to {}", p.display());
    }

    print!("{}", md);
    if let Some(p) = report_path {
        std::fs::write(&p, &md).expect("write report");
        eprintln!("report written to {}", p.display());
    }
}

/// Uncovered konvertatsiya tiplari → TSV (adjudication to'plami).
/// Ustunlar: count, base, converted, has_sh, has_ch, in_reject, context.
fn write_unc_types(t2: &tasks::Task2Eval, path: &Path) {
    let mut v: Vec<(&String, &tasks::UncType)> = t2.unc_types.iter().collect();
    v.sort_by(|a, b| b.1.count.cmp(&a.1.count).then_with(|| a.0.cmp(b.0)));
    let mut s = String::with_capacity(v.len() * 96);
    s.push_str("count\tbase\tconverted\thas_sh\thas_ch\tin_reject\tcontext\n");
    for (base, t) in v {
        s.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            t.count,
            base,
            t.conv,
            t.has_sh as u8,
            t.has_ch as u8,
            t.in_reject as u8,
            t.ctx
        ));
    }
    std::fs::write(path, s).expect("write uncovered types TSV");
}

#[allow(clippy::too_many_arguments)]
fn emit(
    md: &mut String,
    model_path: &Path,
    model_size: u64,
    eval_path: &Path,
    eval_size: u64,
    stride: u64,
    lex: &HashSet<String>,
    gold_lex: &HashSet<String>,
    reject: &HashSet<String>,
    hun: &HashSet<String>,
    model: &ngram::NgramModel,
) {
    md.push_str("## Setup (machine-generated)\n\n");
    md.push_str(&format!("- model file: `{}` — **{} bytes ({:.2} MiB)**\n", model_path.display(), model_size, model_size as f64 / (1024.0 * 1024.0)));
    md.push_str(&format!(
        "- model: vocab {} unigrams, {} bigrams (trained total {} words, min_uni={}, min_bi={})\n",
        model.vocab.len(),
        model.bi.len(),
        model.total,
        model.min_uni,
        model.min_bi
    ));
    md.push_str(&format!(
        "- eval file: `{}` — {} bytes; line stride = {}\n",
        eval_path.display(),
        eval_size,
        stride
    ));
    md.push_str(&format!(
        "- lexicons: yangicha-alifbo (ORIGINAL, system evidence) {} entries; completed gold {} entries; uz-hunspell {} base entries (no affix expansion); reject list {} entries\n",
        lex.len(),
        gold_lex.len(),
        hun.len(),
        reject.len()
    ));
    md.push_str("- decision score = `6.0·[in lexicon] + log P(word | prev)` (6.0 chosen a priori, NOT tuned on eval); ties → fewer apostrophe insertions\n");
    md.push_str("- evaluation is on lowercased tokens, ≥2 letters, Latin script only\n\n");
}

fn emit_task1(md: &mut String, t1: &tasks::Task1Eval) {
    let c = &t1.counts;
    let p = c.precision();
    let r = c.recall();
    let rf = c.recall_fixable();
    md.push_str("## Task 1: apostrophe (tutuq belgisi) restoration\n\n");
    md.push_str("| metric | value |\n|---|---|\n");
    md.push_str(&format!("| tokens evaluated | {} |\n", c.tokens));
    md.push_str(&format!("| conversions required by gold | {} |\n", c.required));
    md.push_str(&format!("| — fixable (gold only has ö/ğ) | {} |\n", c.required_fixable));
    md.push_str(&format!("| — unfixable (gold keeps a'/e'/… apostrophe, outside candidate space) | {} |\n", c.required_unfixable));
    md.push_str(&format!("| conversions made by system | {} |\n", c.made));
    md.push_str(&format!("| correct conversions | {} |\n", c.correct));
    md.push_str(&format!("| correct leave-as-is | {} |\n", c.left_ok));
    md.push_str(&format!("| wrong conversions (FP) | {} |\n", c.fp()));
    md.push_str(&format!("| missed conversions (FN) | {} |\n", c.fn_()));
    md.push_str(&format!("| **precision (bar 98%)** | **{} — {}** |\n", pct(p), verdict(p)));
    md.push_str(&format!("| recall (all required) | {} |\n", pct(r)));
    md.push_str(&format!("| recall (fixable only) | {} |\n", pct(rf)));
    md.push_str(&format!(
        "| distinct error types | {} |\n\n",
        t1.errors.len()
    ));
    // Ikkita jadval: precision uchun (noto'g'ri konvertatsiya) va recall
    // uchun (tashlab qolingan) — ularning sabablari butunlay boshqacha.
    emit_errors(md, "Task 1 top WRONG conversions (precision errors)", &t1.errors_fp, 20);
    emit_errors(md, "Task 1 top MISSED conversions (recall errors)", &t1.errors_fn, 20);
}

fn emit_task2(md: &mut String, t2: &tasks::Task2Eval) {
    md.push_str("## Task 2: sh→ş / ch→ç decisions\n\n");
    md.push_str(&format!(
        "- tokens containing sh/ch (decisions made): {}\n\n",
        t2.tokens_rule
    ));

    // ---- Gold A′: tugallangan twin lug'at (gold-fix qayta o'lchovi) ----
    md.push_str("### Gold A′ — completed twin lexicon as authority; system UNCHANGED (original-lexicon rule, no gate)\n\n");
    md.push_str("CIRCULARITY WARNING: the completed lexicon contains rule-generated twins (sh→ş, ch→ç of every non-reject Uzbek entry), and the system's rule uses the same digraph conversion — agreement on lexicon-covered tokens is BY CONSTRUCTION, not independent evidence. The decisive numbers are the uncovered split below.\n\n");
    emit_conf_block(md, "sh", &t2.conf_a_sh);
    emit_conf_block(md, "ch", &t2.conf_a_ch);
    emit_conf_block(md, "sh+ch combined", &t2.conf_a_all);
    md.push_str(&format!(
        "- **precision sh (bar 98%)**: {} — {}\n",
        pct(t2.conf_a_sh.precision()),
        verdict(t2.conf_a_sh.precision())
    ));
    md.push_str(&format!(
        "- **precision ch (bar 98%)**: {} — {}\n",
        pct(t2.conf_a_ch.precision()),
        verdict(t2.conf_a_ch.precision())
    ));
    md.push_str(&format!(
        "- overall precision: {}; overall recall: {}\n\n",
        pct(t2.conf_a_all.precision()),
        pct(t2.conf_a_all.recall())
    ));

    // ---- COVERED / UNCOVERED ajratmasi ----
    md.push_str("### Split by ORIGINAL-lexicon coverage of the CONVERTED form\n\n");
    md.push_str("- **covered** := `lex_original(convert(base))` — the original authority already contains the converted form; system and Gold A′ agree by construction (construction-limited).\n");
    md.push_str("- **uncovered** := NOT `lex_original(convert(base))` — the original authority lacks the converted form; these were all Gold-A FPs in the original run. Gold A′ approves an uncovered conversion ONLY via its rule-twin → decisive adjudication set.\n\n");
    md.push_str("#### Covered (construction-limited)\n\n");
    emit_conf_block(md, "sh", &t2.conf_cov_sh);
    emit_conf_block(md, "ch", &t2.conf_cov_ch);
    emit_conf_block(md, "sh+ch combined", &t2.conf_cov_all);
    md.push('\n');
    md.push_str("#### Uncovered — DECISIVE (adjudication required; adjudicated numbers are computed in docs/research/spike-results.md)\n\n");
    md.push_str("system without gate:\n\n");
    emit_conf_block(md, "sh", &t2.conf_unc_sh);
    emit_conf_block(md, "ch", &t2.conf_unc_ch);
    emit_conf_block(md, "sh+ch combined", &t2.conf_unc_all);
    md.push_str("\nsystem WITH reject-gate (base in english_reject → keep):\n\n");
    emit_conf_block(md, "sh", &t2.conf_unc_g_sh);
    emit_conf_block(md, "ch", &t2.conf_unc_g_ch);
    emit_conf_block(md, "sh+ch combined", &t2.conf_unc_g_all);
    md.push_str(&format!(
        "- distinct uncovered conversion types: {}; tokens: {} (of them gated: {})\n\n",
        t2.unc_types.len(),
        t2.conf_unc_all.tp + t2.conf_unc_all.fp,
        t2.unc_types
            .values()
            .filter(|t| t.in_reject)
            .map(|t| t.count)
            .sum::<u64>()
    ));

    // ---- Gate'li system — umumiy ----
    md.push_str("### System WITH reject-gate, overall (Gold A′)\n\n");
    emit_conf_block(md, "sh", &t2.conf_g_sh);
    emit_conf_block(md, "ch", &t2.conf_g_ch);
    emit_conf_block(md, "sh+ch combined", &t2.conf_g_all);
    md.push('\n');

    md.push_str("### Task 2 Gold-A′ residual errors (top 20)\n\n");
    emit_errors(md, "Task 2 Gold-A′ top errors", &t2.errors_a, 20);

    md.push_str("### Gold B — independent cross-check: uz-hunspell (GPL) base lexicon as Uzbek-ness authority\n\n");
    md.push_str("Caveat: hunspell is loaded WITHOUT affix expansion, so inflected Uzbek forms are missing from gold B → expected inflated `FP (gold B)` from system converting legitimate inflections. Itemized below.\n\n");
    emit_conf_block(md, "sh", &t2.conf_b_sh);
    emit_conf_block(md, "ch", &t2.conf_b_ch);
    emit_conf_block(md, "sh+ch combined", &t2.conf_b_all);
    md.push_str(&format!(
        "- precision (gold B): {}; recall (gold B): {}\n\n",
        pct(t2.conf_b_all.precision()),
        pct(t2.conf_b_all.recall())
    ));
    emit_errors(md, "Task 2 Gold-B top errors", &t2.errors_b, 20);
}

fn emit_conf_block(md: &mut String, label: &str, c: &metrics::Conf) {
    md.push_str(&format!(
        "- **{}**: TP={} FP={} FN={} TN={} → precision {} | recall {}\n",
        label,
        c.tp,
        c.fp,
        c.fna,
        c.tn,
        pct(c.precision()),
        pct(c.recall())
    ));
}

fn emit_errors(md: &mut String, title: &str, errs: &ErrCollector, n: usize) {
    md.push_str(&format!("### {}\n\n", title));
    if errs.len() == 0 {
        md.push_str("_no errors_\n\n");
        return;
    }
    md.push_str("| # | input | system | gold | count | context |\n|---|---|---|---|---|---|\n");
    for (i, ((input, pred, gold), count, ctx)) in errs.top(n).into_iter().enumerate() {
        md.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} |\n",
            i + 1,
            input,
            pred,
            gold,
            count,
            ctx
        ));
    }
    md.push('\n');
}

fn emit_timing(md: &mut String, t1: &tasks::Task1Eval, tokens: u64, wall: std::time::Duration) {
    md.push_str("## Throughput\n\n");
    let w = wall.as_secs_f64().max(1e-9);
    md.push_str(&format!(
        "- eval wall time: {:.1}s for {} tokens → **{:.0} tokens/s** (both tasks + gold + error bookkeeping)\n",
        w,
        tokens,
        tokens as f64 / w
    ));
    if tokens > 0 {
        let d = t1.decision_ns as f64 / 1e9;
        md.push_str(&format!(
            "- Task 1 decision-only time (candidate generation + lexicon + LM scoring): {:.3}s → **{:.0} decisions/s, {:.2} µs/word**\n",
            d,
            tokens as f64 / d.max(1e-9),
            t1.decision_ns as f64 / tokens as f64 / 1000.0
        ));
    }
    md.push('\n');
}

fn pct(x: Option<f64>) -> String {
    match x {
        None => "n/a (no conversions)".to_string(),
        Some(v) => format!("{:.2}%", v * 100.0),
    }
}

fn verdict(x: Option<f64>) -> &'static str {
    match x {
        Some(v) if v >= SHIP_BAR => "**MET**",
        Some(_) => "**MISSED**",
        None => "n/a",
    }
}
