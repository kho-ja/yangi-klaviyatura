//! Fokuslangan macOS Accessibility nishonining avtomatik konvertatsiya va takliflar uchun yaroqliligini aniqlaydi.
//!
//! Qaror mantiqi Objective-C qatlamidan ajratilgan, chunki xavfsizlik cheklovlari
//! (parol maydonlari, Secure Event Input, begona IME tarkibi) har bir platformada
//! bir xil va unit testlar bilan tekshiriladigan bo‘lishi kerak.

/// Fokuslangan macOS Accessibility elementining tekshiriladigan xususiyatlari.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TargetInfo<'a> {
    /// `IsSecureEventInputEnabled()` holati — faol bo‘lsa hech qachon aralashilmaydi.
    pub secure_input: bool,
    /// Fokus daemonning o‘z ilovasida (`NSApp.active`) ekanini bildiradi.
    pub is_self_app: bool,
    /// Tanishtiruv oynasidagi sinov `NSTextField` faol ekanini bildiradi.
    pub is_trial_field: bool,
    /// Joriy oldingi ilova foydalanuvchi istisnolar ro‘yxatida ekanini bildiradi.
    pub excluded_app: bool,
    /// Konvertatsiya umumiy kaliti yoqilganligini bildiradi.
    pub power_enabled: bool,
    /// Boshqa IME tarkib kiritishi (marked text) faol ekanini bildiradi.
    pub marked_text: bool,
    /// Accessibility roli (`kAXRoleAttribute`), masalan `AXTextField` yoki `AXWebArea`.
    pub role: Option<&'a str>,
    /// Accessibility quyi roli (`kAXSubroleAttribute`), masalan `AXSecureTextField`.
    pub subrole: Option<&'a str>,
    /// `kAXSubroleAttribute` o‘qishda kutilmagan AX xatosi (masalan, timeout) yuz berganini bildiradi.
    /// Xavfsizlik uchun bunday nishon parol maydoni bo‘lishi mumkinligi sababli rad etiladi.
    pub subrole_unreadable: bool,
    /// Element tahrirlanishi mumkinligini bildiradi (veb/Electron uchun `AXValue` yoki `AXSelectedTextRange`).
    pub editable: bool,
}

/// Veb va Electron konteyner rollari uchun qo‘shimcha tahrirlanish tekshiruvi zarurligini qaytaradi.
pub fn role_needs_editable_check(role: &str) -> bool {
    matches!(
        role,
        "AXWebArea" | "AXGroup" | "AXStaticText" | "AXCell" | "AXScrollArea"
    )
}

/// Berilgan Accessibility nishoni avtomatik konvertatsiya va takliflar uchun yaroqli ekanini qaytaradi.
pub fn is_eligible(target: &TargetInfo<'_>) -> bool {
    if !target.power_enabled
        || target.secure_input
        || target.excluded_app
        || target.marked_text
        || target.subrole_unreadable
    {
        return false;
    }
    if target.subrole == Some("AXSecureTextField") {
        return false;
    }
    if target.is_self_app {
        return target.is_trial_field;
    }
    match target.role {
        Some("AXTextField" | "AXTextArea" | "AXComboBox") => true,
        Some(role) if role_needs_editable_check(role) => target.editable,
        _ => false,
    }
}

/// Objective-C qatlamidan fokuslangan AX nishoni bayroqlarini uzatish uchun C-ABI tuzilmasi.
#[cfg(target_os = "macos")]
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct RawTargetFlags {
    pub secure_input: bool,
    pub is_self_app: bool,
    pub is_trial_field: bool,
    pub excluded_app: bool,
    pub power_enabled: bool,
    pub marked_text: bool,
    pub editable: bool,
    pub subrole_unreadable: bool,
}

/// Objective-C qatlami uchun berilgan AX roli tahrirlanish tekshiruvini talab qilishini aniqlaydi.
///
/// # Safety
/// `role` null bo‘lishi mumkin; null bo‘lmasa, NUL bilan tugaydigan yaroqli C satri bo‘lishi shart.
#[cfg(target_os = "macos")]
#[no_mangle]
pub unsafe extern "C" fn yk_role_needs_editable_check(role: *const std::ffi::c_char) -> bool {
    if role.is_null() {
        return false;
    }
    // SAFETY: Chaqiruvchi null bo‘lmagan `role` NUL bilan tugaydigan yaroqli C satri ekanini kafolatlaydi.
    unsafe { std::ffi::CStr::from_ptr(role) }
        .to_str()
        .is_ok_and(role_needs_editable_check)
}

/// Objective-C qatlamidan fokuslangan AX nishonining konvertatsiyaga yaroqliligini tekshiradi.
///
/// # Safety
/// `role` va `subrole` null bo‘lishi mumkin; null bo‘lmasa, NUL bilan tugaydigan
/// yaroqli C satri bo‘lishi shart.
#[cfg(target_os = "macos")]
#[no_mangle]
pub unsafe extern "C" fn yk_target_eligible(
    flags: RawTargetFlags,
    role: *const std::ffi::c_char,
    subrole: *const std::ffi::c_char,
) -> bool {
    let role = if role.is_null() {
        None
    } else {
        // SAFETY: Chaqiruvchi null bo‘lmagan `role` NUL bilan tugaydigan yaroqli C satri ekanini kafolatlaydi.
        unsafe { std::ffi::CStr::from_ptr(role) }.to_str().ok()
    };
    let subrole = if subrole.is_null() {
        None
    } else {
        // SAFETY: Chaqiruvchi null bo‘lmagan `subrole` NUL bilan tugaydigan yaroqli C satri ekanini kafolatlaydi.
        unsafe { std::ffi::CStr::from_ptr(subrole) }.to_str().ok()
    };
    is_eligible(&TargetInfo {
        secure_input: flags.secure_input,
        is_self_app: flags.is_self_app,
        is_trial_field: flags.is_trial_field,
        excluded_app: flags.excluded_app,
        power_enabled: flags.power_enabled,
        marked_text: flags.marked_text,
        role,
        subrole,
        subrole_unreadable: flags.subrole_unreadable,
        editable: flags.editable,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_target() -> TargetInfo<'static> {
        TargetInfo {
            secure_input: false,
            is_self_app: false,
            is_trial_field: false,
            excluded_app: false,
            power_enabled: true,
            marked_text: false,
            role: Some("AXTextField"),
            subrole: None,
            subrole_unreadable: false,
            editable: false,
        }
    }

    #[test]
    fn standard_text_roles_are_eligible_when_not_secure() {
        for role in ["AXTextField", "AXTextArea", "AXComboBox"] {
            let t = TargetInfo {
                role: Some(role),
                ..base_target()
            };
            assert!(is_eligible(&t), "{role} yaroqli bo‘lishi kerak");
        }
        let search = TargetInfo {
            role: Some("AXTextField"),
            subrole: Some("AXSearchField"),
            ..base_target()
        };
        assert!(is_eligible(&search));
    }

    #[test]
    fn secure_subrole_is_never_eligible() {
        for role in ["AXTextField", "AXTextArea", "AXWebArea", "AXGroup"] {
            let t = TargetInfo {
                role: Some(role),
                subrole: Some("AXSecureTextField"),
                editable: true,
                ..base_target()
            };
            assert!(
                !is_eligible(&t),
                "{role} + AXSecureTextField rad etilishi kerak"
            );
        }
    }

    #[test]
    fn web_and_electron_roles_require_editable_flag() {
        for role in [
            "AXWebArea",
            "AXGroup",
            "AXStaticText",
            "AXCell",
            "AXScrollArea",
        ] {
            let non_editable = TargetInfo {
                role: Some(role),
                editable: false,
                ..base_target()
            };
            assert!(
                !is_eligible(&non_editable),
                "tahrirlanmaydigan {role} rad etilishi kerak"
            );

            let editable = TargetInfo {
                role: Some(role),
                editable: true,
                ..base_target()
            };
            assert!(
                is_eligible(&editable),
                "tahrirlanadigan {role} ruxsat etilishi kerak"
            );
        }
    }

    #[test]
    fn global_guards_block_conversion() {
        let cases = [
            TargetInfo {
                power_enabled: false,
                ..base_target()
            },
            TargetInfo {
                secure_input: true,
                ..base_target()
            },
            TargetInfo {
                excluded_app: true,
                ..base_target()
            },
            TargetInfo {
                marked_text: true,
                ..base_target()
            },
        ];
        for t in cases {
            assert!(!is_eligible(&t));
        }
    }

    #[test]
    fn self_app_is_only_eligible_in_trial_field() {
        let non_trial = TargetInfo {
            is_self_app: true,
            is_trial_field: false,
            role: Some("AXTextField"),
            editable: true,
            ..base_target()
        };
        assert!(!is_eligible(&non_trial));

        let trial = TargetInfo {
            is_self_app: true,
            is_trial_field: true,
            role: None,
            editable: false,
            ..base_target()
        };
        assert!(is_eligible(&trial));

        let trial_powered_off = TargetInfo {
            is_self_app: true,
            is_trial_field: true,
            power_enabled: false,
            ..base_target()
        };
        assert!(!is_eligible(&trial_powered_off));
    }

    #[test]
    fn unknown_or_missing_role_is_ineligible() {
        for role in [None, Some("AXButton"), Some("AXWindow"), Some("AXMenuItem")] {
            let t = TargetInfo {
                role,
                editable: true,
                ..base_target()
            };
            assert!(!is_eligible(&t));
        }
    }

    #[test]
    fn subrole_unreadable_fails_closed() {
        for role in ["AXTextField", "AXTextArea", "AXComboBox", "AXWebArea"] {
            let t = TargetInfo {
                role: Some(role),
                subrole: None,
                subrole_unreadable: true,
                editable: true,
                ..base_target()
            };
            assert!(
                !is_eligible(&t),
                "o‘qib bo‘lmagan subrole bilan {role} rad etilishi kerak"
            );
        }
    }

    #[test]
    fn role_needs_editable_check_matches_web_and_electron_roles() {
        for role in [
            "AXWebArea",
            "AXGroup",
            "AXStaticText",
            "AXCell",
            "AXScrollArea",
        ] {
            assert!(role_needs_editable_check(role));
        }
        for role in ["AXTextField", "AXTextArea", "AXComboBox", "AXButton", ""] {
            assert!(!role_needs_editable_check(role));
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn c_abi_delegates_to_is_eligible() {
        let role = std::ffi::CString::new("AXWebArea").unwrap();
        let text_field = std::ffi::CString::new("AXTextField").unwrap();
        let secure = std::ffi::CString::new("AXSecureTextField").unwrap();
        let base_flags = RawTargetFlags {
            power_enabled: true,
            editable: true,
            ..RawTargetFlags::default()
        };
        // SAFETY: `role`, `text_field` va `secure` NUL bilan tugaydigan yaroqli C satrlari.
        unsafe {
            assert!(yk_role_needs_editable_check(role.as_ptr()));
            assert!(!yk_role_needs_editable_check(text_field.as_ptr()));
            assert!(!yk_role_needs_editable_check(std::ptr::null()));

            assert!(yk_target_eligible(
                base_flags,
                role.as_ptr(),
                std::ptr::null(),
            ));
            assert!(!yk_target_eligible(
                base_flags,
                role.as_ptr(),
                secure.as_ptr(),
            ));
            assert!(!yk_target_eligible(
                RawTargetFlags {
                    subrole_unreadable: true,
                    ..base_flags
                },
                text_field.as_ptr(),
                std::ptr::null(),
            ));
        }
    }
}
