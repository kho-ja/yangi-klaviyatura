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

mod action;
mod guard;
mod hook;
mod inject;
mod layout;
mod settings;
mod tray;

use action::DaemonState;
use yangi_klaviyatura_engine::Engine;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|arg| arg == "--version" || arg == "--pasport") {
        println!("Yangi O'zbek Klaviaturasi");
        println!("versiya: {}", env!("CARGO_PKG_VERSION"));
        println!("tuzilish: {}-{}", std::env::consts::OS, std::env::consts::ARCH);
        println!("litsenziya: {}", env!("CARGO_PKG_LICENSE"));
        return;
    }
    let debug = args.iter().any(|a| a == "--debug");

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
    // Qo'shimchalar: jo'natiladigan `suffixes.txt` (korpusdan hisoblangan,
    // litsenziya toza) ustuvor. `uz_UZ.aff` — faqat eski/dev ma'lumotlari
    // uchun zaxira (GPL, jo'natilmaydi).
    let suffix_path = ["suffixes.txt", "affixes.txt", "uz_UZ.aff"]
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
        suffix_path.as_deref(),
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
                    o.apply_to(&mut screen);
                }
            }
            // Oxirgi so'z ham yakunlanadi (foydalanuvchi to'xtaganda).
            for o in engine.flush() {
                o.apply_to(&mut screen);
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

    // Yakka nusxa nazorati: ikki daemon bir vaqtda ishlasa, ular bir-birining
    // yuborgan belgilarini ko'rmaydi (LLKHF_INJECTED filtri) va engine holati
    // ekrandan ajraladi — matn buziladi.
    //
    // Diqqat: bu **faqat haqiqiy daemon** uchun — o'z-o'zini tekshirish
    // rejimi (`--selftest`) daemon ishga tushmagan holda ishlaydi.
    if !guard::acquire_single_instance() {
        eprintln!("[yangi-klaviyatura] daemon allaqachon ishlayapti (yakka nusxa nazorati).");
        std::process::exit(1);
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
    println!("[yangi-klaviyatura] yoqib-o'chirish: Ctrl+Alt+Y");
    println!("[yangi-klaviyatura] sinash: 'o' + apostrof bosing — ö paydo bo'lishi kerak.");
    if debug {
        hook::set_debug(true);
        println!("[yangi-klaviyatura] DEBUG yoqilgan — har bir belgi loglanadi");
    }

    // Holat platforma qatlamiga beriladi — u qaror qabul qilmaydi, faqat
    // `action::decide` ni chaqiradi.
    let settings = settings::Settings::load();
    println!(
        "[yangi-klaviyatura] zaxira Shift-tugmalar: {} (sozlama: {})",
        settings.fallback_keys.len(),
        settings.path.display()
    );
    for warning in &settings.warnings {
        eprintln!("[yangi-klaviyatura] sozlama ogohlantirishi: {warning}");
    }
    let mut state = DaemonState::with_engine(engine);
    state.engine.set_auto_capitalize(settings.auto_capitalize);
    state.set_fallback_keys(settings.fallback_keys);
    hook::run(state); // bloklaydi (message loop)
}
