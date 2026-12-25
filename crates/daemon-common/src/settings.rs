//! T6 (#7): zaxira tugmalar va umumiy daemon sozlamalari.
//!
//! Fayl platformaga mos konfiguratsiya katalogida saqlanadi:
//! - Windows: `%APPDATA%\YangiKlaviyatura\settings.txt`
//! - macOS: `~/Library/Application Support/YangiKlaviyatura/settings.txt`
//! - Linux: `$XDG_CONFIG_HOME/yangi-klaviyatura/settings.txt` (yoki `~/.config/yangi-klaviyatura/settings.txt`)

use std::path::PathBuf;

use crate::action::{FallbackKey, vk};

const DEFAULT: &str = "# Yangi O'zbek Klaviaturasi sozlamalari\n# Avtomatik gap boshi katta harfi (T11); standart o'chiq.\nauto_capitalize=false\n\n# Zaxira tugmalar (T6). Format: Shift+<harf>=<belgi>\n# Qo'llab-quvvatlanadigan belgilar: ö, ğ, ş, ç.\n# Ctrl yoki Alt bilan birga bu qoida ishlamaydi.\n# Standartlar katta harf yozishni buzmasligi uchun kam ishlatiladigan tugmalarda.\nShift+X=ş\nShift+V=ç\n";

/// Diskdan o'qiladigan zaxira tugma sozlamalari.
#[derive(Debug, Clone)]
pub struct Settings {
    pub fallback_keys: Vec<FallbackKey>,
    pub auto_capitalize: bool,
    pub path: PathBuf,
    /// Fayl noto'g'ri bo'lsa foydalanuvchiga ko'rsatish uchun ogohlantirishlar.
    pub warnings: Vec<String>,
}

impl Settings {
    pub fn load() -> Self {
        let path = settings_path();
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                if let Some(parent) = path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                use std::io::Write;
                if let Ok(mut file) = std::fs::File::create_new(&path) {
                    let _ = file.write_all(DEFAULT.as_bytes());
                }
                DEFAULT.to_string()
            }
            Err(err) => {
                return Self {
                    fallback_keys: vec![],
                    auto_capitalize: false,
                    path,
                    warnings: vec![err.to_string()],
                };
            }
        };
        let (fallback_keys, auto_capitalize, warnings) = parse(&text);
        Self {
            fallback_keys,
            auto_capitalize,
            path,
            warnings,
        }
    }
}

pub fn settings_path() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
            .join("YangiKlaviyatura")
            .join("settings.txt")
    }
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Library")
            .join("Application Support")
            .join("YangiKlaviyatura")
            .join("settings.txt")
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .unwrap_or_else(|| PathBuf::from("."))
            .join("yangi-klaviyatura")
            .join("settings.txt")
    }
}

pub fn parse(text: &str) -> (Vec<FallbackKey>, bool, Vec<String>) {
    let mut keys = Vec::new();
    let mut auto_capitalize = false;
    let mut warnings = Vec::new();
    for (number, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((combo, value)) = line.split_once('=') else {
            warnings.push(format!("{}-qator: '=' topilmadi", number + 1));
            continue;
        };
        let combo = combo.trim();
        let value = value.trim();
        if combo.starts_with("desktop.") {
            continue;
        }
        if combo == "auto_capitalize" {
            match value {
                "true" => auto_capitalize = true,
                "false" => auto_capitalize = false,
                _ => warnings.push(format!(
                    "{}-qator: auto_capitalize true yoki false",
                    number + 1
                )),
            }
            continue;
        }
        let Some(key) = combo.strip_prefix("Shift+") else {
            warnings.push(format!("{}-qator: faqat Shift+<harf> mumkin", number + 1));
            continue;
        };
        let Some(vk) = letter_vk(key) else {
            warnings.push(format!("{}-qator: tugma A..Z bo'lishi kerak", number + 1));
            continue;
        };
        let mut chars = value.chars();
        let Some(output) = chars.next() else {
            warnings.push(format!("{}-qator: belgi yo'q", number + 1));
            continue;
        };
        if chars.next().is_some() || !matches!(output, 'ö' | 'ğ' | 'ş' | 'ç') {
            warnings.push(format!("{}-qator: faqat ö, ğ, ş yoki ç mumkin", number + 1));
            continue;
        }
        if keys.iter().any(|entry: &FallbackKey| entry.vk == vk) {
            warnings.push(format!("{}-qator: Shift+{} takrorlangan", number + 1, key));
            continue;
        }
        keys.push(FallbackKey { vk, output });
    }
    (keys, auto_capitalize, warnings)
}

fn letter_vk(key: &str) -> Option<u32> {
    let mut chars = key.chars();
    let c = chars.next()?.to_ascii_uppercase();
    if chars.next().is_some() || !c.is_ascii_uppercase() {
        return None;
    }
    Some(vk::A + (c as u32 - 'A' as u32))
}

fn vk_letter(code: u32) -> Option<char> {
    let offset = code.checked_sub(vk::A)?;
    if offset < 26 {
        Some((b'A' + offset as u8) as char)
    } else {
        None
    }
}

/// Faol Shift-qoidalarini sozlamalar oynasida ko‘rsatish uchun qisqa matnga aylantiradi.
pub fn format_fallback_keys(keys: &[FallbackKey]) -> String {
    let formatted: Vec<String> = keys
        .iter()
        .filter_map(|entry| {
            let letter = vk_letter(entry.vk)?;
            Some(format!("Shift+{letter} → {}", entry.output))
        })
        .collect();
    if formatted.is_empty() {
        "Sozlanmagan (settings.txt)".to_owned()
    } else {
        formatted.join(", ")
    }
}

/// `settings.txt` matnida `auto_capitalize` qiymatini izoh va boshqa qatorlarni saqlagan holda yangilaydi.
pub fn set_auto_capitalize_in_text(text: &str, enabled: bool) -> String {
    let target = if enabled {
        "auto_capitalize=true"
    } else {
        "auto_capitalize=false"
    };
    let mut found = false;
    let mut out = String::with_capacity(text.len() + 32);
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some((key, _)) = trimmed.split_once('=') {
            if key.trim() == "auto_capitalize" {
                if !found {
                    out.push_str(target);
                    out.push('\n');
                    found = true;
                }
                continue;
            }
        }
        out.push_str(line);
        out.push('\n');
    }
    if !found {
        out.push_str(target);
        out.push('\n');
    }
    out
}

/// `auto_capitalize` sozlamasini `settings.txt` fayliga atomik tarzda saqlaydi.
pub fn persist_auto_capitalize(path: &std::path::Path, enabled: bool) -> std::io::Result<()> {
    use std::io::Write;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let existing = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(err) => return Err(err),
    };
    let updated = set_auto_capitalize_in_text(&existing, enabled);
    let tmp = path.with_extension(format!("txt.tmp.{}", std::process::id()));
    let mut file = std::fs::File::create(&tmp)?;
    file.write_all(updated.as_bytes())?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_configurable_shift_keys() {
        let (keys, auto, warnings) =
            parse("auto_capitalize=true\nShift+Q=ö\nShift+W=ğ\nShift+X=ş\nShift+V=ç\n");
        assert!(warnings.is_empty());
        assert!(auto);
        assert_eq!(keys.len(), 4);
        assert_eq!(
            keys[0],
            FallbackKey {
                vk: 0x51,
                output: 'ö'
            }
        );
        assert_eq!(
            keys[3],
            FallbackKey {
                vk: 0x56,
                output: 'ç'
            }
        );
    }

    #[test]
    fn invalid_or_duplicate_entries_are_rejected() {
        let (keys, auto, warnings) =
            parse("auto_capitalize=maybe\nShift+X=ş\nShift+X=ç\nAlt+V=ç\nShift+1=ö\n");
        assert_eq!(
            keys,
            vec![FallbackKey {
                vk: 0x58,
                output: 'ş'
            }]
        );
        assert!(!auto);
        assert_eq!(warnings.len(), 4);
    }

    #[test]
    fn formats_fallback_keys_for_ui() {
        let (keys, _, _) = parse("Shift+X=ş\nShift+V=ç\n");
        assert_eq!(format_fallback_keys(&keys), "Shift+X → ş, Shift+V → ç");
        assert_eq!(format_fallback_keys(&[]), "Sozlanmagan (settings.txt)");
    }

    #[test]
    fn persist_auto_capitalize_preserves_comments_and_fallback_keys() {
        let path =
            std::env::temp_dir().join(format!("yk-common-settings-{}.txt", std::process::id()));
        let initial = "# Izoh\nauto_capitalize=false\nShift+X=ş\nShift+V=ç\n";
        std::fs::write(&path, initial).unwrap();

        persist_auto_capitalize(&path, true).unwrap();
        let after_true = std::fs::read_to_string(&path).unwrap();
        assert!(after_true.contains("# Izoh"));
        assert!(after_true.contains("Shift+X=ş"));
        let (keys, auto, warnings) = parse(&after_true);
        assert!(warnings.is_empty());
        assert!(auto);
        assert_eq!(keys.len(), 2);

        persist_auto_capitalize(&path, false).unwrap();
        let after_false = std::fs::read_to_string(&path).unwrap();
        let (keys, auto, warnings) = parse(&after_false);
        assert!(warnings.is_empty());
        assert!(!auto);
        assert_eq!(keys.len(), 2);

        std::fs::remove_file(path).unwrap();
    }
}
