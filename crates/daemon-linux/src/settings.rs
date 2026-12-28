//! Linux ish stoli sozlamalari (`settings.txt` dagi `desktop.*` kalitlari va XDG autostart).
//!
//! `daemon_common::settings::parse` `desktop.*` kalitlarini xavfsiz chetlab o'tadi,
//! shuning uchun barcha sozlamalar bitta `settings.txt` faylida saqlanadi. Eski
//! `desktop-linux.conf` fayli mavjud bo'lsa, birinchi o'qishda orqaga mos ravishda o'qiladi.

#![allow(dead_code)]

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use yangi_klaviyatura_daemon_common::settings::settings_path;

/// Linux desktop qatlamining saqlanadigan afzalliklari.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesktopPrefs {
    pub enabled: bool,
    pub old: bool,
    pub suggest: bool,
    pub model: bool,
    pub indicator: bool,
    pub sound: bool,
    pub still: bool,
    pub autostart: bool,
    pub seen: bool,
    pub exceptions: Vec<String>,
}

impl Default for DesktopPrefs {
    fn default() -> Self {
        Self {
            enabled: true,
            old: false,
            suggest: true,
            model: true,
            indicator: true,
            sound: true,
            still: false,
            autostart: false,
            seen: false,
            exceptions: Vec::new(),
        }
    }
}

/// Joriy foydalanuvchi uchun `desktop.*` sozlamalarini yuklaydi.
pub fn load_prefs() -> DesktopPrefs {
    let settings_file = settings_path();
    let legacy_conf = settings_file.with_file_name("desktop-linux.conf");
    load_prefs_from(&settings_file, &legacy_conf, &autostart_path())
}

/// Joriy foydalanuvchi uchun `desktop.*` sozlamalarini atomik tarzda `settings.txt` ga saqlaydi.
pub fn save_prefs(prefs: &DesktopPrefs) -> io::Result<()> {
    save_prefs_to(&settings_path(), prefs)
}

/// Berilgan yo'llardan sozlamalarni yuklaydi (testlar uchun platformadan mustaqil).
pub fn load_prefs_from(
    settings_file: &Path,
    legacy_conf: &Path,
    autostart_file: &Path,
) -> DesktopPrefs {
    let mut prefs = match fs::read_to_string(settings_file) {
        Ok(text) if has_desktop_keys(&text) => parse_desktop_keys(&text),
        _ => match fs::read_to_string(legacy_conf) {
            Ok(legacy) => parse_legacy_conf(&legacy),
            Err(_) => DesktopPrefs::default(),
        },
    };
    if autostart_file.is_file() {
        prefs.autostart = true;
    }
    prefs
}

/// `settings.txt` ichidagi `desktop.*` kalitlarini mavjud izoh va Shift-qoidalarni
/// saqlagan holda atomik tarzda yangilaydi.
pub fn save_prefs_to(settings_file: &Path, prefs: &DesktopPrefs) -> io::Result<()> {
    if let Some(parent) = settings_file.parent() {
        fs::create_dir_all(parent)?;
    }
    let existing = match fs::read_to_string(settings_file) {
        Ok(s) => s,
        Err(err) if err.kind() == io::ErrorKind::NotFound => String::new(),
        Err(err) => return Err(err),
    };
    let updated = update_settings_text(&existing, prefs);
    let tmp = settings_file.with_extension(format!("txt.tmp.{}", std::process::id()));
    let mut file = fs::File::create(&tmp)?;
    file.write_all(updated.as_bytes())?;
    file.sync_all()?;
    drop(file);
    fs::rename(&tmp, settings_file)
}

/// `settings.txt` matnida `desktop.*` kalitlari borligini tekshiradi.
pub fn has_desktop_keys(text: &str) -> bool {
    text.lines().any(|raw| {
        let line = raw.trim();
        !line.starts_with('#') && line.starts_with("desktop.") && line.contains('=')
    })
}

/// `settings.txt` matnidan `desktop.*` sozlamalarini ajratib oladi.
pub fn parse_desktop_keys(text: &str) -> DesktopPrefs {
    let mut prefs = DesktopPrefs::default();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        let parse_bool = |v: &str| match v {
            "true" | "1" => Some(true),
            "false" | "0" => Some(false),
            _ => None,
        };
        match key {
            "desktop.enabled" => {
                if let Some(b) = parse_bool(value) {
                    prefs.enabled = b;
                }
            }
            "desktop.old" => {
                if let Some(b) = parse_bool(value) {
                    prefs.old = b;
                }
            }
            "desktop.suggest" => {
                if let Some(b) = parse_bool(value) {
                    prefs.suggest = b;
                }
            }
            "desktop.model" => {
                if let Some(b) = parse_bool(value) {
                    prefs.model = b;
                }
            }
            "desktop.indicator" => {
                if let Some(b) = parse_bool(value) {
                    prefs.indicator = b;
                }
            }
            "desktop.sound" => {
                if let Some(b) = parse_bool(value) {
                    prefs.sound = b;
                }
            }
            "desktop.still" => {
                if let Some(b) = parse_bool(value) {
                    prefs.still = b;
                }
            }
            "desktop.autostart" => {
                if let Some(b) = parse_bool(value) {
                    prefs.autostart = b;
                }
            }
            "desktop.seen" => {
                if let Some(b) = parse_bool(value) {
                    prefs.seen = b;
                }
            }
            "desktop.exceptions" => {
                prefs.exceptions.clear();
                for item in value.split(',') {
                    let norm = item.trim().to_lowercase();
                    if !norm.is_empty() && !prefs.exceptions.contains(&norm) {
                        prefs.exceptions.push(norm);
                    }
                }
            }
            _ => {}
        }
    }
    prefs
}

/// Eski `desktop-linux.conf` formatini orqaga mos ravishda o'qiydi.
pub fn parse_legacy_conf(text: &str) -> DesktopPrefs {
    let mut prefs = DesktopPrefs::default();
    for line in text.lines().map(str::trim) {
        match line {
            "off" => prefs.enabled = false,
            "old" => prefs.old = true,
            "no-suggestions" => prefs.suggest = false,
            "no-model" => prefs.model = false,
            "seen" => prefs.seen = true,
            _ => {}
        }
    }
    prefs
}

/// Mavjud `settings.txt` matnidagi `desktop.*` qatorlarini yangilab qaytaradi.
pub fn update_settings_text(existing: &str, prefs: &DesktopPrefs) -> String {
    let mut out = String::with_capacity(existing.len() + 256);
    for line in existing.lines() {
        let trimmed = line.trim();
        if let Some((key, _)) = trimmed.split_once('=') {
            if key.trim().starts_with("desktop.") {
                continue;
            }
        }
        out.push_str(line);
        out.push('\n');
    }
    out.push_str(&format!("desktop.enabled={}\n", prefs.enabled));
    out.push_str(&format!("desktop.old={}\n", prefs.old));
    out.push_str(&format!("desktop.suggest={}\n", prefs.suggest));
    out.push_str(&format!("desktop.model={}\n", prefs.model));
    out.push_str(&format!("desktop.indicator={}\n", prefs.indicator));
    out.push_str(&format!("desktop.sound={}\n", prefs.sound));
    out.push_str(&format!("desktop.still={}\n", prefs.still));
    out.push_str(&format!("desktop.autostart={}\n", prefs.autostart));
    out.push_str(&format!("desktop.seen={}\n", prefs.seen));
    out.push_str(&format!("desktop.exceptions={}\n", prefs.exceptions.join(",")));
    out
}

/// XDG autostart `.desktop` fayli manzili (`~/.config/autostart/yangi-klaviyatura.desktop`).
pub fn autostart_path() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("autostart")
        .join("yangi-klaviyatura.desktop")
}

/// XDG autostart `.desktop` fayli mazmunini hosil qiladi.
pub fn format_autostart_desktop(exec_path: &Path) -> String {
    let raw = exec_path.to_string_lossy();
    let exec = if raw.contains(' ') {
        format!("\"{raw}\"")
    } else {
        raw.into_owned()
    };
    format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=Yangi O'zbek Klaviaturasi\n\
         Comment=Yangi o'zbek alifbosiga avtomatik konvertatsiya\n\
         Exec={exec}\n\
         Icon=yangi-klaviyatura\n\
         Terminal=false\n\
         X-GNOME-Autostart-enabled=true\n"
    )
}

/// Joriy binar uchun XDG autostart faylini yaratadi yoki o'chiradi.
pub fn sync_autostart(enabled: bool) -> io::Result<()> {
    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("yangi-klaviyatura-linux"));
    sync_autostart_at(&autostart_path(), &exe, enabled)
}

/// Berilgan manzilda XDG autostart `.desktop` faylini yaratadi yoki o'chiradi.
pub fn sync_autostart_at(path: &Path, exec_path: &Path, enabled: bool) -> io::Result<()> {
    if enabled {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let body = format_autostart_desktop(exec_path);
        let tmp = path.with_extension(format!("desktop.tmp.{}", std::process::id()));
        let mut file = fs::File::create(&tmp)?;
        file.write_all(body.as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, path)
    } else {
        match fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(err) => Err(err),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use yangi_klaviyatura_daemon_common::settings::parse as parse_common_settings;

    #[test]
    fn settings_roundtrip_preserves_common_keys_and_comments() {
        let dir = std::env::temp_dir().join(format!("yk-linux-settings-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let settings_file = dir.join("settings.txt");
        let legacy_file = dir.join("desktop-linux.conf");
        let autostart_file = dir.join("yangi-klaviyatura.desktop");

        fs::write(
            &settings_file,
            "# Izoh\nauto_capitalize=true\nShift+X=ş\nShift+V=ç\n",
        )
        .unwrap();

        let prefs = DesktopPrefs {
            enabled: false,
            old: true,
            suggest: false,
            model: false,
            indicator: false,
            sound: false,
            still: true,
            autostart: true,
            seen: true,
            exceptions: vec!["org.gnome.terminal".into(), "code".into()],
        };
        save_prefs_to(&settings_file, &prefs).unwrap();

        let raw = fs::read_to_string(&settings_file).unwrap();
        assert!(raw.contains("# Izoh"));
        // Umumiy parser `desktop.*` kalitlaridan ogohlantirish chiqarmasligi shart.
        let (keys, auto_cap, warnings) = parse_common_settings(&raw);
        assert!(warnings.is_empty(), "ogohlantirishlar: {warnings:?}");
        assert!(auto_cap);
        assert_eq!(keys.len(), 2);

        let loaded = load_prefs_from(&settings_file, &legacy_file, &autostart_file);
        assert_eq!(loaded, prefs);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn legacy_desktop_linux_conf_is_migrated_on_read() {
        let dir = std::env::temp_dir().join(format!("yk-linux-legacy-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let settings_file = dir.join("settings.txt");
        let legacy_file = dir.join("desktop-linux.conf");
        let autostart_file = dir.join("yangi-klaviyatura.desktop");

        fs::write(&legacy_file, "off\nold\nno-suggestions\nno-model\nseen\n").unwrap();
        let loaded = load_prefs_from(&settings_file, &legacy_file, &autostart_file);
        assert!(!loaded.enabled);
        assert!(loaded.old);
        assert!(!loaded.suggest);
        assert!(!loaded.model);
        assert!(loaded.seen);
        assert!(loaded.indicator);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn xdg_autostart_create_and_remove() {
        let dir = std::env::temp_dir().join(format!("yk-linux-autostart-{}", std::process::id()));
        let path = dir.join("autostart").join("yangi-klaviyatura.desktop");
        let exe = Path::new("/usr/local/bin/yangi-klaviyatura-linux");

        sync_autostart_at(&path, exe, true).unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("[Desktop Entry]"));
        assert!(text.contains("Exec=/usr/local/bin/yangi-klaviyatura-linux"));
        assert!(text.contains("X-GNOME-Autostart-enabled=true"));

        sync_autostart_at(&path, exe, false).unwrap();
        assert!(!path.exists());
        // Yo'q faylni qayta o'chirish xato bermaydi.
        sync_autostart_at(&path, exe, false).unwrap();

        let _ = fs::remove_dir_all(&dir);
    }
}
