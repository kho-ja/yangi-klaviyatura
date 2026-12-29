//! Faol dastur va faqat foydalanuvchi tanlagan istisnolar.
use std::{
    cell::{Cell, RefCell},
    collections::BTreeSet,
};
use windows::{
    core::PWSTR,
    Win32::{Foundation::*, System::Threading::*, UI::WindowsAndMessaging::*},
};
pub const FOCUS: u32 = WM_APP + 44;
pub const PREFIX: &str = "desktop.exclude=";
thread_local! {
 static RULES:RefCell<BTreeSet<String>>=RefCell::default();
 static CURRENT:RefCell<String>=RefCell::default();
 static WINDOW:Cell<HWND>=Cell::default();
 static APPS:RefCell<Vec<String>>=RefCell::default();
 static OFFSET:Cell<usize>=const{Cell::new(0)};
 static ICON_DIRTY:Cell<bool>=const{Cell::new(false)};
}
/// O'z jarayonimizning bajariluvchi fayl yo'lini keshlaydi: hook ichida `OpenProcess`
/// chaqirmasdan Welcome va Sozlamalar oynalarini tanish uchun.
fn own_executable() -> &'static str {
    static OWN: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    OWN.get_or_init(|| {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.to_str().map(str::to_lowercase))
            .unwrap_or_else(|| "yangi-klaviyatura.exe".to_owned())
    })
}
fn parse(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|l| l.strip_prefix(PREFIX))
        .map(|s| s.trim().to_lowercase())
        .filter(|s| {
            s.ends_with(".exe")
                && (!s.contains(['/', '\\']) || std::path::Path::new(s).is_absolute())
        })
        .collect()
}
pub fn restore(text: &str) {
    RULES.set(parse(text))
}
pub fn append(out: &mut String) {
    RULES.with_borrow(|rules| {
        for app in rules {
            out.push_str(PREFIX);
            out.push_str(app);
            out.push('\n')
        }
    })
}
pub fn allowed(name: &str) -> bool {
    RULES.with_borrow(|r| !r.contains(name) && !r.contains(basename(name)))
}
/// Ochiq oynalar va avval öçirilgan ilovalarni bitta röyxatda jamlaymiz.
pub fn scan() {
    unsafe extern "system" fn collect(h: HWND, data: LPARAM) -> windows::core::BOOL {
        // SAFETY: EnumWindows shu oqimda ishlaydi, names chaqiruv oxirigacha yashaydi.
        unsafe {
            if IsWindowVisible(h).as_bool()
                && GetWindowTextLengthW(h) > 0
                && GetWindow(h, GW_OWNER).is_err()
                && GetWindowLongW(h, GWL_EXSTYLE) & WS_EX_TOOLWINDOW.0 as i32 == 0
            {
                let mut pid = 0;
                GetWindowThreadProcessId(h, Some(&mut pid));
                if pid != std::process::id() {
                    let name = executable(pid);
                    if name.ends_with(".exe")
                        && !matches!(
                            basename(&name),
                            "shellexperiencehost.exe"
                                | "startmenuexperiencehost.exe"
                                | "searchhost.exe"
                        )
                    {
                        (*(data.0 as *mut BTreeSet<String>)).insert(name);
                    }
                }
            }
            true.into()
        }
    }
    let mut names = BTreeSet::<String>::new();
    // SAFETY: callback manzilni saqlamaydi.
    unsafe {
        let _ = EnumWindows(Some(collect), LPARAM(&mut names as *mut _ as isize));
    }
    let mut apps = RULES.with_borrow(|r| r.iter().cloned().collect::<Vec<_>>());
    apps.extend(names.into_iter().filter(|n| allowed(n)));
    APPS.set(apps);
    OFFSET.set(0);
}
pub fn blocked() -> bool {
    CURRENT.with_borrow(|s| !allowed(s)) || unknown()
}
pub fn unknown() -> bool {
    !WINDOW.get().0.is_null() && CURRENT.with_borrow(String::is_empty)
}
pub fn basename(name: &str) -> &str {
    name.rsplit('\\').next().unwrap_or(name)
}
pub fn matches_window() -> bool {
    // SAFETY: faol oynani kesh bilan soliştiramiz.
    unsafe { GetForegroundWindow() == WINDOW.get() && !WINDOW.get().0.is_null() }
}
pub fn page_len() -> usize {
    APPS.with_borrow(|a| a.len().saturating_sub(OFFSET.get()).min(3))
}
pub fn page() -> Vec<String> {
    APPS.with_borrow(|a| a.iter().skip(OFFSET.get()).take(3).cloned().collect())
}
pub fn next(delta: i32) {
    APPS.with_borrow(|a| {
        let pages = a.len().div_ceil(3).max(1) as i32;
        OFFSET.set(3 * ((OFFSET.get() as i32 / 3 + delta).rem_euclid(pages) as usize));
    });
    crate::preferences::refresh()
}
pub fn toggle(name: String, owner: HWND) {
    if name.is_empty() {
        return;
    }
    RULES.with_borrow_mut(|r| {
        if !r.remove(&name) {
            r.insert(name);
        }
    });
    crate::desktop_settings::save();
    crate::popup::cancel();
    crate::hook::reset_input();
    crate::tray::update(owner, crate::hook::controls().0);
}
fn executable(pid: u32) -> String {
    // SAFETY: faqat jarayon fayli nomini öqiymiz va deskriptorni yopamiz.
    unsafe {
        let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return String::new();
        };
        let mut buf = [0u16; 2048];
        let mut len = buf.len() as u32;
        let result = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_FORMAT(0),
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        );
        let _ = CloseHandle(handle);
        if result.is_err() {
            return String::new();
        }
        String::from_utf16_lossy(&buf[..len as usize]).to_lowercase()
    }
}
fn is_shell_tray_class(class: &str) -> bool {
    matches!(
        class,
        "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "NotifyIconOverflowWindow"
            | "TopLevelWindowForOverflowXamlIsland"
            | "XamlExplorerHostIslandWindow"
    )
}
/// Fokus almashganda birinchi harf tushib qolmasligi uchun joriy oynani hook ichida
/// sinxron yangilaydi. Tray ikonkasini yangilash `Shell_NotifyIconW` IPC chaqiruvi
/// bo'lgani uchun kechiktiriladi; `true` qaytsa chaqiruvchi `FOCUS` xabarini yuboradi.
pub fn sync_from_hook() -> bool {
    // SAFETY: faol oynaning sinfi va jarayon identifikatorini öqiymiz.
    unsafe {
        let h = GetForegroundWindow();
        if h.0.is_null() || WINDOW.get() == h {
            return false;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        let mut class = [0u16; 96];
        let n = GetClassNameW(h, &mut class);
        if is_shell_tray_class(&String::from_utf16_lossy(&class[..n as usize])) {
            return false;
        }
        let before = (blocked(), unknown());
        WINDOW.set(h);
        if pid == std::process::id() {
            CURRENT.set(own_executable().to_owned());
        } else {
            CURRENT.set(executable(pid));
        }
        if before != (blocked(), unknown()) {
            crate::popup::cancel();
            crate::hook::reset_input();
            ICON_DIRTY.set(true);
            return true;
        }
        false
    }
}
pub fn sync() {
    let dirty = ICON_DIRTY.replace(false);
    // SAFETY: faol oynaning sinfi va jarayon identifikatorini öqiymiz.
    unsafe {
        let h = GetForegroundWindow();
        if h.0.is_null() || WINDOW.get() == h {
            if dirty {
                crate::hook::refresh_icon();
            }
            return;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        let mut class = [0u16; 96];
        let n = GetClassNameW(h, &mut class);
        if is_shell_tray_class(&String::from_utf16_lossy(&class[..n as usize])) {
            if dirty {
                crate::hook::refresh_icon();
            }
            return;
        }
        let before = (blocked(), unknown());
        WINDOW.set(h);
        if pid == std::process::id() {
            CURRENT.set(own_executable().to_owned());
        } else {
            CURRENT.set(executable(pid));
        }
        if before != (blocked(), unknown()) {
            crate::popup::cancel();
            crate::hook::reset_input();
            crate::hook::refresh_icon();
        } else if dirty {
            crate::hook::refresh_icon();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rules() {
        restore("desktop.exclude=Zen.exe\ndesktop.exclude=zen.exe\ndesktop.exclude=bad/path.exe\n");
        CURRENT.set("zen.exe".into());
        assert!(blocked());
        assert_eq!(crate::tray::status(true).0, 104);
        assert_eq!(crate::tray::status(false).0, 102);
        CURRENT.set("notepad.exe".into());
        assert!(!blocked());
        let mut text = String::new();
        append(&mut text);
        assert_eq!(text, "desktop.exclude=zen.exe\n");
        restore("desktop.exclude=a.exe\ndesktop.exclude=b.exe\ndesktop.exclude=c.exe");
        APPS.set(vec![
            "a.exe".into(),
            "b.exe".into(),
            "c.exe".into(),
            "zen.exe".into(),
        ]);
        assert!(!allowed(r"c:\apps\a.exe"));
        assert!(!allowed("a.exe"));
        assert!(allowed("zen.exe"));
        next(1);
        assert_eq!(page(), ["zen.exe"]);
        next(1);
        assert_eq!(page().len(), 3);
    }
}
