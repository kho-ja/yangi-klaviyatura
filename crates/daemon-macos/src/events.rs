use std::time::Duration;
use yangi_klaviyatura_core::Output;

#[derive(Debug, PartialEq)]
pub enum Injection<'a> {
    Delete,
    Pause(Duration),
    Text(&'a str),
}

pub fn inject<'a>(outputs: &'a [Output], mut emit: impl FnMut(Injection<'a>)) {
    let mut deleted = false;
    for output in outputs {
        let text = match output {
            Output::Insert(text) => text,
            Output::Replace {
                delete_before,
                text,
            } => {
                for _ in 0..*delete_before {
                    emit(Injection::Delete);
                    deleted = true;
                }
                text
            }
        };
        if !text.is_empty() {
            if deleted {
                // Give Electron time to process the full delete burst before Unicode.
                emit(Injection::Pause(Duration::from_millis(2)));
                deleted = false;
            }
            emit(Injection::Text(text));
        }
    }
}
pub const KCG_ANNOTATED_SESSION_EVENT_TAP: u32 = 2;
pub const KCG_EVENT_KEY_DOWN: u32 = 10;
const LEFT_DOWN: u32 = 1;
const RIGHT_DOWN: u32 = 3;
const OTHER_DOWN: u32 = 25;
const MOUSE_DOWN: u64 = (1 << LEFT_DOWN) | (1 << RIGHT_DOWN) | (1 << OTHER_DOWN);

pub fn resets_word(kind: u32) -> bool {
    matches!(kind, LEFT_DOWN | RIGHT_DOWN | OTHER_DOWN)
}
/// Faqat `KeyDown` va sichqoncha bosilishini tinglaymiz: `KeyUp` ishlov bermagani uchun
/// ortiqcha callback chaqiruvlarini oldini olamiz.
pub const MASK: u64 = MOUSE_DOWN | (1 << KCG_EVENT_KEY_DOWN);

#[test]
fn subscribe_to_keys_and_reset_only_on_mouse_down() {
    assert_eq!(KCG_ANNOTATED_SESSION_EVENT_TAP, 2);
    for kind in 0..64 {
        assert_eq!(
            MASK & (1 << kind) != 0,
            matches!(kind, 1 | 3 | 10 | 25)
        );
        assert_eq!(resets_word(kind), matches!(kind, 1 | 3 | 25));
    }
}

#[test]
fn delay_once_between_deletes_and_text() {
    use Injection::*;
    let mut steps = Vec::new();
    let outputs = [
        Output::Replace {
            delete_before: 2,
            text: "ö".into(),
        },
        Output::Insert("ğ".into()),
    ];
    inject(&outputs, |step| steps.push(step));
    assert_eq!(
        steps,
        [
            Delete,
            Delete,
            Pause(std::time::Duration::from_millis(2)),
            Text("ö"),
            Text("ğ")
        ]
    );
}
