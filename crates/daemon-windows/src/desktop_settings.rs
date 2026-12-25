//! Windows tanlovlarini umumiy sozlamalar faylida saqlash.
use crate::{hook, indicator, popup};
use std::{cell::Cell, fs, io, path::Path};
use windows::{core::w, Win32::UI::WindowsAndMessaging::*};
use winreg::{enums::*, RegKey};
use yangi_klaviyatura_daemon_common::{action::DaemonState, settings::settings_path};
pub const SAVE: u32 = WM_APP + 43;
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const NAME: &str = "YangiKlaviyaturaDesktop";
const KEYS: [&str; 8] = [
    "desktop.enabled",
    "desktop.model",
    "desktop.suggestions",
    "desktop.old",
    "desktop.indicator",
    "desktop.sound",
    "desktop.motion",
    "desktop.journey",
];
thread_local! {static LAST:Cell<Option<[bool;8]>>=const{Cell::new(None)};}
fn read(text: &str, legacy: &str, osd: &str, model: bool) -> [bool; 8] {
    let mut parts = legacy.split_whitespace();
    let mut values = [
        true,
        model,
        parts.next() != Some("false"),
        parts.next() == Some("true"),
        osd.trim() != "false",
        true,
        true,
        false,
    ];
    for (key, val) in text.lines().filter_map(|s| s.split_once('=')) {
        if let (Some(i), Ok(v)) = (
            KEYS.iter().position(|k| *k == key.trim()),
            val.trim().parse(),
        ) {
            values[i] = v;
        }
    }
    values
}
fn write(path: &Path, values: [bool; 8]) -> io::Result<()> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            String::new()
        }
        Err(e) => return Err(e),
    };
    let mut next = String::new();
    for line in text.lines() {
        if line.starts_with(crate::exceptions::PREFIX) {
            continue;
        }
        if line
            .split_once('=')
            .is_some_and(|(k, _)| KEYS.contains(&k.trim()))
        {
            continue;
        }
        next.push_str(line);
        next.push('\n');
    }
    for (key, value) in KEYS.iter().zip(values) {
        next.push_str(&format!("{key}={value}\n"));
    }
    crate::exceptions::append(&mut next);
    if next != text {
        let tmp = path.with_extension("desktop.tmp");
        fs::write(&tmp, next)?;
        fs::rename(tmp, path)?;
    }
    Ok(())
}
fn warn(startup: bool) {
    // SAFETY: matn va sarlavha statik UTF-16 satrlari.
    unsafe {
        MessageBoxW(
            None,
            if startup {
                w!("Windows bilan işga tuşirişni özgartirib bölmadi.")
            } else {
                w!("Sozlamalarni saqlab bölmadi.")
            },
            w!("Yangi Klaviyatura"),
            MB_OK | MB_ICONWARNING,
        );
    }
}
pub fn restore(mut state: DaemonState) -> DaemonState {
    let p = settings_path();
    crate::exceptions::restore(&fs::read_to_string(&p).unwrap_or_default());
    let legacy = |file: &str| fs::read_to_string(p.with_file_name(file)).unwrap_or_default();
    let vals = read(
        &fs::read_to_string(&p).unwrap_or_default(),
        &legacy("completion.txt"),
        &legacy("indicator.txt"),
        state.engine.model_enabled(),
    );
    let [on, model, suggest, old, osd, sound, motion, seen] = vals;
    crate::welcome::restore(sound, motion, seen);
    state.enabled = on;
    state.engine.set_model_enabled(model);
    popup::restore(suggest, old);
    indicator::restore(osd);
    LAST.set(Some(vals));
    if write(&p, vals).is_err() {
        warn(false)
    }
    state
}
pub fn save() {
    let Some(mut vals) = LAST.get() else { return };
    (vals[0], vals[1]) = hook::controls();
    if popup::available() {
        vals[2] = popup::enabled();
    }
    vals[3] = popup::old();
    vals[4] = indicator::enabled();
    vals[5..].copy_from_slice(&crate::welcome::choices());
    LAST.set(Some(vals));
    if write(&settings_path(), vals).is_err() {
        warn(false)
    }
}
fn command() -> io::Result<String> {
    let exe = std::env::current_exe()?;
    Ok(format!("\"{}\"", exe.display()))
}
pub fn startup() -> bool {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(RUN)
        .and_then(|key| key.get_value::<String, _>(NAME))
        .is_ok_and(|v| command().is_ok_and(|cmd| cmd == v))
}
fn change(key: &RegKey, on: bool) -> io::Result<()> {
    if on {
        key.set_value(NAME, &command()?)
    } else {
        key.delete_value(NAME)
    }
}
pub fn toggle_startup() {
    let on = !startup();
    if RegKey::predef(HKEY_CURRENT_USER)
        .create_subkey(RUN)
        .and_then(|(key, _)| change(&key, on))
        .is_err()
        || startup() != on
    {
        warn(true)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn migration_and_restart() {
        let dir = std::env::temp_dir().join(format!("yksettings-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let p = dir.join("settings.txt");
        fs::write(&p, "# test\nShift+X=ş\nauto_capitalize=true\n").unwrap();
        assert_eq!(
            read("", "false true", "false", true),
            [true, true, false, true, false, true, true, false]
        );
        let vals = [false, false, true, true, false, false, false, true];
        write(&p, vals).unwrap();
        write(&p, vals).unwrap();
        let text = fs::read_to_string(&p).unwrap();
        assert!(text.contains("Shift+X=ş"));
        assert_eq!(text.matches("desktop.").count(), KEYS.len());
        assert_eq!(read(&text, "false false", "true", true), vals);
        let (_, caps, warnings) = yangi_klaviyatura_daemon_common::settings::parse(&text);
        assert!(caps && warnings.is_empty());
        fs::remove_file(p).unwrap();
        fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn journey_settings_roundtrip() {
        let dir = std::env::temp_dir().join(format!("yk-journey-{}", std::process::id()));
        let p = dir.join("settings.txt");
        for mask in 0..256 {
            let values = std::array::from_fn(|i| mask & (1 << i) != 0);
            write(&p, values).unwrap();
            let text = fs::read_to_string(&p).unwrap();
            assert_eq!(text.lines().count(), KEYS.len());
            let restored = read(&text, "", "", true);
            assert_eq!(restored, values);
            crate::welcome::restore(restored[5], restored[6], restored[7]);
            assert_eq!(crate::welcome::choices(), values[5..]);
        }
        fs::remove_file(p).unwrap();
        fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn startup_roundtrip() {
        let root = RegKey::predef(HKEY_CURRENT_USER);
        let path = format!(r"Software\YangiKlaviyaturaTest{}", std::process::id());
        let (key, _) = root.create_subkey(&path).unwrap();
        change(&key, true).unwrap();
        assert_eq!(
            key.get_value::<String, _>(NAME).unwrap(),
            command().unwrap()
        );
        change(&key, false).unwrap();
        assert!(key.get_raw_value(NAME).is_err());
        drop(key);
        root.delete_subkey(path).unwrap();
    }
}
