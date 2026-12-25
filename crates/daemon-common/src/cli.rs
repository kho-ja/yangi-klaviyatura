//! Umumiy CLI yordamchilari (`--pasport`, `--data`, `--selftest`, model yuklash).

use std::path::PathBuf;

use yangi_klaviyatura_engine::Engine;

use crate::action::DaemonState;
use crate::settings::Settings;

/// Boshlang'ich CLI argumentlari.
pub struct LaunchConfig {
    pub debug: bool,
    pub data_dir: PathBuf,
    pub model_path: PathBuf,
    pub lexicon_path: PathBuf,
    pub has_model: bool,
    pub engine: Engine,
}

/// `--version` / `--pasport` bo'lsa chop etib `true` qaytaradi.
pub fn maybe_print_passport(args: &[String], version: &str, license: &str) -> bool {
    if args.iter().any(|arg| arg == "--version" || arg == "--pasport") {
        println!("Yangi O'zbek Klaviaturasi");
        println!("versiya: {version}");
        println!("tuzilish: {}-{}", std::env::consts::OS, std::env::consts::ARCH);
        println!("litsenziya: {license}");
        return true;
    }
    false
}

/// `--selftest` yoki `--selftest-file` rejimi so'ralganmi.
pub fn is_selftest(args: &[String]) -> bool {
    args.iter()
        .any(|a| a == "--selftest" || a == "--selftest-file")
}

/// `data/` katalogini topadi va `Engine` ni yuklaydi.
pub fn load_launch_config(args: &[String]) -> LaunchConfig {
    let debug = args.iter().any(|a| a == "--debug");
    let data_dir = resolve_data_dir(args);

    let mut engine = Engine::new();
    let model_path = if cfg!(windows) && !data_dir.join("model.bin").exists() {
        data_dir.join("model.ykmm")
    } else {
        data_dir.join("model.bin")
    };
    let lexicon_path = yangi_klaviyatura_engine::lexicon::find_lexicon_path(&data_dir)
        .unwrap_or_else(|| data_dir.join("lexicon.bin"));
    let reject_path = data_dir.join("english_reject.txt");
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

    LaunchConfig {
        debug,
        data_dir,
        model_path,
        lexicon_path,
        has_model,
        engine,
    }
}

/// `--selftest` yoki `--selftest-file` bo'lsa bajarib `true` qaytaradi.
pub fn maybe_run_selftest(args: &[String], cfg: &mut LaunchConfig) -> bool {
    let selftest_text: Option<String> =
        if let Some(i) = args.iter().position(|a| a == "--selftest-file") {
            args.get(i + 1)
                .and_then(|p| std::fs::read_to_string(p).ok())
        } else {
            args.iter()
                .position(|a| a == "--selftest")
                .and_then(|i| args.get(i + 1))
                .cloned()
        };

    let Some(text) = selftest_text else {
        return false;
    };

    let (words, suffixes) = cfg.engine.resources_info();
    println!(
        "model: {}",
        if cfg.has_model { "yuklangan" } else { "YO'Q" }
    );
    println!(
        "lug'at: {} ({} so'z, {} suffix)",
        cfg.lexicon_path.display(),
        words,
        suffixes
    );
    let mut screen = String::new();
    for ch in text.chars() {
        for o in cfg.engine.push(ch) {
            o.apply_to(&mut screen);
        }
    }
    for o in cfg.engine.flush() {
        o.apply_to(&mut screen);
    }
    println!("kirish : {text}");
    println!("natija : {screen}");
    let hex: String = screen
        .chars()
        .map(|c| format!("{:02X} ", c as u32))
        .collect::<Vec<_>>()
        .join("");
    println!("baytlar: {hex}");
    true
}

/// Sozlamalarni yuklab, tayyor `DaemonState` yasaydi va bannerni chop etadi.
pub fn init_daemon_state(platform_label: &str, toggle_hint: &str, cfg: LaunchConfig) -> DaemonState {
    println!("Yangi o'zbek klaviaturasi — {platform_label}");
    println!("[yangi-klaviyatura] ma'lumotlar: {}", cfg.data_dir.display());
    if cfg.has_model {
        let (words, suffixes) = cfg.engine.resources_info();
        println!("[yangi-klaviyatura] model yuklandi — so'z chegarasida ham to'g'rilaydi");
        println!("[yangi-klaviyatura] lug'at: {words} ta so'z, {suffixes} ta suffix qoidasi");
    } else {
        println!("[yangi-klaviyatura] model topilmadi — faqat aniq qoidalar ishlaydi");
        println!(
            "  (model: {}, lug'at: {})",
            cfg.model_path.display(),
            cfg.lexicon_path.display()
        );
    }
    println!("[yangi-klaviyatura] yoqib-o'chirish: {toggle_hint}");
    println!("[yangi-klaviyatura] sinash: 'o' + apostrof bosing — ö paydo bo'lishi kerak.");

    let settings = Settings::load();
    println!(
        "[yangi-klaviyatura] zaxira Shift-tugmalar: {} (sozlama: {})",
        settings.fallback_keys.len(),
        settings.path.display()
    );
    for warning in &settings.warnings {
        eprintln!("[yangi-klaviyatura] sozlama ogohlantirishi: {warning}");
    }
    let mut state = DaemonState::with_engine(cfg.engine);
    state.engine.set_auto_capitalize(settings.auto_capitalize);
    state.set_fallback_keys(settings.fallback_keys);
    state
}

fn resolve_data_dir(args: &[String]) -> PathBuf {
    if let Some(dir) = args
        .iter()
        .position(|a| a == "--data")
        .and_then(|i| args.get(i + 1))
    {
        return PathBuf::from(dir);
    }
    let candidates = default_data_candidates();
    for dir in &candidates {
        if dir.join("model.bin").exists() || (cfg!(windows) && dir.join("model.ykmm").exists()) {
            return dir.clone();
        }
    }
    candidates
        .into_iter()
        .next()
        .unwrap_or_else(|| PathBuf::from("data"))
}

fn default_data_candidates() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            out.push(parent.join("data"));
            // macOS .app bundle: Contents/MacOS/<bin> -> Contents/Resources/data
            if let Some(contents) = parent.parent() {
                out.push(contents.join("Resources").join("data"));
                // Linux /usr/local/bin -> /usr/local/share/yangi-klaviyatura/data
                out.push(contents.join("share").join("yangi-klaviyatura").join("data"));
            }
        }
    }
    #[cfg(target_os = "macos")]
    if let Some(home) = std::env::var_os("HOME") {
        out.push(
            PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("YangiKlaviyatura")
                .join("data"),
        );
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        if let Some(xdg) = std::env::var_os("XDG_DATA_HOME") {
            out.push(PathBuf::from(xdg).join("yangi-klaviyatura").join("data"));
        } else if let Some(home) = std::env::var_os("HOME") {
            out.push(
                PathBuf::from(home)
                    .join(".local")
                    .join("share")
                    .join("yangi-klaviyatura")
                    .join("data"),
            );
        }
        out.push(PathBuf::from("/usr/share/yangi-klaviyatura/data"));
    }
    out.push(PathBuf::from("data"));
    out
}
