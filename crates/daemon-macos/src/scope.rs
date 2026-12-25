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
    /// Element tahrirlanishi mumkinligini bildiradi (veb/Electron uchun `AXValue` yoki `AXSelectedTextRange`).
    pub editable: bool,
}

/// Berilgan Accessibility nishoni avtomatik konvertatsiya va takliflar uchun yaroqli ekanini qaytaradi.
pub fn is_eligible(target: &TargetInfo<'_>) -> bool {
    if !target.power_enabled || target.secure_input || target.excluded_app || target.marked_text {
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
        Some("AXWebArea" | "AXGroup" | "AXStaticText" | "AXCell" | "AXScrollArea") => {
            target.editable
        }
        _ => false,
    }
}

/// Objective-C qatlamidan fokuslangan AX nishonining konvertatsiyaga yaroqliligini tekshiradi.
///
/// # Safety
/// `role` va `subrole` null bo‘lishi mumkin; null bo‘lmasa, NUL bilan tugaydigan
/// yaroqli C satri bo‘lishi shart.
#[cfg(target_os = "macos")]
#[no_mangle]
pub unsafe extern "C" fn yk_target_eligible(
    secure_input: bool,
    is_self_app: bool,
    is_trial_field: bool,
    excluded_app: bool,
    power_enabled: bool,
    marked_text: bool,
    role: *const std::ffi::c_char,
    subrole: *const std::ffi::c_char,
    editable: bool,
) -> bool {
    // SAFETY: Chaqiruvchi null bo‘lmagan `role` NUL bilan tugaydigan yaroqli C satri ekanini kafolatlaydi.
    let role = if role.is_null() {
        None
    } else {
        unsafe { std::ffi::CStr::from_ptr(role) }.to_str().ok()
    };
    // SAFETY: Chaqiruvchi null bo‘lmagan `subrole` NUL bilan tugaydigan yaroqli C satri ekanini kafolatlaydi.
    let subrole = if subrole.is_null() {
        None
    } else {
        unsafe { std::ffi::CStr::from_ptr(subrole) }.to_str().ok()
    };
    is_eligible(&TargetInfo {
        secure_input,
        is_self_app,
        is_trial_field,
        excluded_app,
        power_enabled,
        marked_text,
        role,
        subrole,
        editable,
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

    #[cfg(target_os = "macos")]
    #[test]
    fn c_abi_delegates_to_is_eligible() {
        let role = std::ffi::CString::new("AXWebArea").unwrap();
        let secure = std::ffi::CString::new("AXSecureTextField").unwrap();
        // SAFETY: `role` va `secure` NUL bilan tugaydigan yaroqli C satrlari.
        unsafe {
            assert!(yk_target_eligible(
                false,
                false,
                false,
                false,
                true,
                false,
                role.as_ptr(),
                std::ptr::null(),
                true,
            ));
            assert!(!yk_target_eligible(
                false,
                false,
                false,
                false,
                true,
                false,
                role.as_ptr(),
                secure.as_ptr(),
                true,
            ));
        }
    }
}
