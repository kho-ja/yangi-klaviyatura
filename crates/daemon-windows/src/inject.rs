//! Bitta tugma uçun hamma öçiriş va UTF-16 hodisalarini birga yuboramiz.
//! Windows heç bir hodisani qabul qilmasa asl tugma ötadi. Qisman
//! qabul qilinganda takroriy matn yoki Tab yubormaymiz.

use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE,
    VIRTUAL_KEY, VK_BACK,
};

use yangi_klaviyatura_core::Output;

#[derive(Debug, PartialEq, Eq)]
pub enum Delivery {
    Complete,
    Partial,
    Rejected,
}

fn delivery(sent: usize, expected: usize) -> Delivery {
    match sent {
        n if n == expected => Delivery::Complete,
        0 => Delivery::Rejected,
        _ => Delivery::Partial,
    }
}

fn batch(outputs: &[Output]) -> Vec<INPUT> {
    let mut inputs = Vec::new();
    for output in outputs {
        let (remove, text) = match output {
            Output::Insert(text) => (0, text),
            Output::Replace {
                delete_before,
                text,
            } => (*delete_before, text),
        };
        for _ in 0..remove {
            inputs.extend([key(VK_BACK, false), key(VK_BACK, true)]);
        }
        for unit in text.encode_utf16() {
            inputs.extend([unicode(unit, false), unicode(unit, true)]);
        }
    }
    inputs
}

/// Bitta tugmadan kelgan tuzatiş va ajratgiçni bir paketda yuboramiz.
pub fn send(outputs: &[Output]) -> Delivery {
    let inputs = batch(outputs);
    if inputs.is_empty() {
        return Delivery::Complete;
    }
    if !crate::caret::permitted() || crate::caret::take_focus_change() {
        return Delivery::Rejected;
    }
    // SAFETY: INPUT massivi çaqiruv davomida amal qiladi va har bir element ölçami berilgan.
    let sent = unsafe { SendInput(&inputs, size_of::<INPUT>() as i32) };
    delivery(sent as usize, inputs.len())
}

#[test]
fn replacement_and_boundary_stay_together() {
    let inputs = batch(&[
        Output::Replace {
            delete_before: 1,
            text: "ö𐐀".into(),
        },
        Output::Insert(" ".into()),
    ]);
    assert_eq!(inputs.len(), 10);
    // SAFETY: batch faqat INPUT_KEYBOARD turidagi ki maydonini yaratadi.
    let keys: Vec<_> = inputs.iter().map(|v| unsafe { v.Anonymous.ki }).collect();
    assert_eq!(keys[0].wVk, VK_BACK);
    assert_eq!(
        keys[2..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|p| p[0].wScan)
            .collect::<Vec<_>>(),
        "ö𐐀 ".encode_utf16().collect::<Vec<_>>()
    );
    for pair in keys.as_chunks::<2>().0 {
        assert_eq!(pair[1].dwFlags, pair[0].dwFlags | KEYEVENTF_KEYUP);
    }
}

#[test]
fn partial_delivery_is_distinct_from_rejection() {
    assert_eq!(delivery(0, 4), Delivery::Rejected);
    assert_eq!(delivery(2, 4), Delivery::Partial);
    assert_eq!(delivery(4, 4), Delivery::Complete);
}

fn key(vk: VIRTUAL_KEY, up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: if up {
                    KEYEVENTF_KEYUP
                } else {
                    Default::default()
                },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

/// Unicode belgi yuborish (VK'siz) — layout'dan qat'i nazar to'g'ridan-to'g'ri matn.
fn unicode(ch: u16, up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(0),
                wScan: ch,
                dwFlags: if up {
                    KEYEVENTF_UNICODE | KEYEVENTF_KEYUP
                } else {
                    KEYEVENTF_UNICODE
                },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}
