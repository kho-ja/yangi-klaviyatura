//! Windows daemon: pastki darajali keyboard hook (`WH_KEYBOARD_LL`) orqali
//! konvertatsiya.
//!
//! Ikki qatlam:
//! - **Aniq qoidalar** — `o'` → `ö`, `g'` → `ğ` (darhol, kechikishsiz).
//! - **Model** — so'z chegarasida: tashlab yozilgan tutuq belgisini
//!   tiklash va `sh`/`ch` → `ş`/`ç`.
//!
//! Dizayn qarorlari: docs/adr/0001-daemon-instead-of-native-os-layout.md
//!
//! Xavfsizlik qatlamlari:
//! - O'zimiz yuborga injected eventlarni filtrlaymiz (recursiya uchun)
//! - Ctrl/Alt bosilgan holatda konvertatsiya qilmaymiz (dastur shortcutlari buzilmasin)
//! - Elevated (admin) oynalarga yuborish saklansa — asl tugma o'tib ketadi

mod guard;
mod hook;
mod inject;
mod layout;

use yangi_klaviyatura_engine::Engine;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let debug = args.iter().any(|a| a == "--debug");

    // Yakka nusxa nazorati: ikki daemon bir vaqtda ishlasa, ular bir-birining
    // yuborgan belgilarini ko'rmaydi (LLKHF_INJECTED filtri) va engine holati
    // ekrandan ajraladi — matn buziladi.
    if !guard::acquire_single_instance() {
        eprintln!("[yangi-klaviyatura] daemon allaqachon ishlayapti (yakka nusxa nazorati).");
        std::process::exit(1);
    }

    // Boshlang'ich katalog: exe yonidagi `data/` — model va lug'at shu yerda.
    let data_dir: std::path::PathBuf = args
        .iter()
        .position(|a| a == "--data")
        .and_then(|i| args.get(i + 1))
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|d| d.join("data")))
        })
        .unwrap_or_else(|| std::path::PathBuf::from("data"));

    let mut engine = Engine::new();
    let model_path = data_dir.join("model.bin");
    // Lug'at nomi bir necha variantda bo'lishi mumkin (sinov va mahsulot
    // nusxalari farq qiladi).
    let lexicon_path = ["lexicon.txt", "uzbek_words.txt", "lexicon-new.txt"]
        .iter()
        .map(|n| data_dir.join(n))
        .find(|p| p.exists())
        .unwrap_or_else(|| data_dir.join("lexicon.txt"));
    let reject_path = data_dir.join("english_reject.txt");
    // Hunspell affix qoidalari — hosila shakllarni tanib olish uchun
    // ("töğrilashining" → asos "töğrilash" lug'atda ✓).
    let affix_path = ["uz_UZ.aff", "affixes.txt"]
        .iter()
        .map(|n| data_dir.join(n))
        .find(|p| p.exists())
        .or_else(|| data_dir.parent().map(|d| d.join("data").join("uz_UZ.aff")));

    let has_model = engine.load_resources(
        &model_path,
        &lexicon_path,
        if reject_path.exists() {
            Some(reject_path.as_path())
        } else {
            None
        },
        affix_path.as_deref(),
    );

    // --- O'z-o'zini tekshirish rejimi (hook'siz) ---
    // Matn fayldan o'qiladi (komanda qatoriga berilsa, konsol kod sahifasi
    // belgilarni buzadi).
    let selftest_text: Option<String> = if let Some(i) = args.iter().position(|a| a == "--selftest-file") {
        args.get(i + 1)
            .and_then(|p| std::fs::read_to_string(p).ok())
    } else {
        args.iter()
            .position(|a| a == "--selftest")
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    if let Some(text) = selftest_text {
        {
            let (words, suffixes) = engine.resources_info();
            println!("model: {}", if has_model { "yuklangan" } else { "YO'Q" });
            println!("lug'at: {} ({} so'z, {} suffix)", lexicon_path.display(), words, suffixes);
            let mut screen = String::new();
            for ch in text.chars() {
                for o in engine.push(ch) {
                    match o {
                        yangi_klaviyatura_core::Output::Insert(s) => screen.push_str(&s),
                        yangi_klaviyatura_core::Output::Replace {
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
            // Oxirgi so'z ham yakunlanadi (foydalanuvchi to'xtaganda).
            for o in engine.flush() {
                match o {
                    yangi_klaviyatura_core::Output::Insert(s) => screen.push_str(&s),
                    yangi_klaviyatura_core::Output::Replace {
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
            println!("kirish : {text}");
            println!("natija : {screen}");
            // Konsol kod sahifasi belgilarni buzishi mumkin — baytlar
            // aniq bo'ladi.
            let hex: String = screen
                .chars()
                .map(|c| format!("{:02X} ", c as u32))
                .collect::<Vec<_>>()
                .join("");
            println!("baytlar: {hex}");
            return;
        }
    }

    println!("Yangi o'zbek klaviaturasi — Windows daemon");
    println!("[yangi-klaviyatura] ma'lumotlar: {}", data_dir.display());
    if has_model {
        let (words, suffixes) = engine.resources_info();
        println!("[yangi-klaviyatura] model yuklandi — so'z chegarasida ham to'g'rilaydi");
        println!("[yangi-klaviyatura] lug'at: {words} ta so'z, {suffixes} ta suffix qoidasi");
    } else {
        println!("[yangi-klaviyatura] model topilmadi — faqat aniq qoidalar ishlaydi");
        println!("  (model: {}, lug'at: {})", model_path.display(), lexicon_path.display());
    }
    println!("[yangi-klaviyatura] yoqib-o'chirish: Alt+Shift");
    println!("[yangi-klaviyatura] sinash: 'o' + apostrof bosing — ö paydo bo'lishi kerak.");
    if debug {
        hook::set_debug(true);
        println!("[yangi-klaviyatura] DEBUG yoqilgan — har bir belgi loglanadi");
    }

    hook::run(engine); // bloklaydi (message loop)
}
