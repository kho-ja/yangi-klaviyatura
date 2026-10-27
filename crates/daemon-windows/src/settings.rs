//! T6 (#7): zaxira tugmalar sozlamasi.
//!
//! Fayl `%APPDATA%\YangiKlaviyatura\settings.txt` da saqlanadi. Oddiy
//! `kalit=belgi` formati ataylab tanlangan: tray/UI hali bo'lmasa ham
//! foydalanuvchi kombinatsiyalarni o'zgartira oladi, keyingi tray menyusi esa
//! aynan shu faylni tahrirlaydi.

use std::path::PathBuf;

use crate::action::{FallbackKey, vk};

const DEFAULT: &str = "# Yangi O'zbek Klaviaturasi — zaxira tugmalar (T6)\n# Format: Shift+<harf>=<belgi>\n# Qo'llab-quvvatlanadigan belgilar: ö, ğ, ş, ç.\n# Ctrl yoki Alt bilan birga bu qoida ishlamaydi.\n# Standartlar katta harf yozishni buzmasligi uchun kam ishlatiladigan tugmalarda.\nShift+X=ş\nShift+V=ç\n";

/// Diskdan o'qiladigan zaxira tugma sozlamalari.
#[derive(Debug, Clone)]
pub struct Settings {
    pub fallback_keys: Vec<FallbackKey>,
    pub path: PathBuf,
    /// Fayl noto'g'ri bo'lsa foydalanuvchiga ko'rsatish uchun ogohlantirishlar.
    pub warnings: Vec<String>,
}

impl Settings {
    pub fn load() -> Self {
        let path = settings_path();
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(_) => {
                if let Some(parent) = path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let _ = std::fs::write(&path, DEFAULT);
                DEFAULT.to_string()
            }
        };
        let (fallback_keys, warnings) = parse(&text);
        Self {
            fallback_keys,
            path,
            warnings,
        }
    }
}

fn settings_path() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("YangiKlaviyatura")
        .join("settings.txt")
}

fn parse(text: &str) -> (Vec<FallbackKey>, Vec<String>) {
    let mut keys = Vec::new();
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
    (keys, warnings)
}

fn letter_vk(key: &str) -> Option<u32> {
    let mut chars = key.chars();
    let c = chars.next()?.to_ascii_uppercase();
    if chars.next().is_some() || !c.is_ascii_uppercase() {
        return None;
    }
    Some(vk::A + (c as u32 - 'A' as u32))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_configurable_shift_keys() {
        let (keys, warnings) = parse("Shift+Q=ö\nShift+W=ğ\nShift+X=ş\nShift+V=ç\n");
        assert!(warnings.is_empty());
        assert_eq!(keys.len(), 4);
        assert_eq!(keys[0], FallbackKey { vk: vk::Q, output: 'ö' });
        assert_eq!(keys[3], FallbackKey { vk: vk::V, output: 'ç' });
    }

    #[test]
    fn invalid_or_duplicate_entries_are_rejected() {
        let (keys, warnings) = parse("Shift+X=ş\nShift+X=ç\nAlt+V=ç\nShift+1=ö\n");
        assert_eq!(keys, vec![FallbackKey { vk: vk::X, output: 'ş' }]);
        assert_eq!(warnings.len(), 3);
    }
}
