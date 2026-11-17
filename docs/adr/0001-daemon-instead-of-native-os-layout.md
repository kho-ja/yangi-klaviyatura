# Daemon (tray + hotkey) instead of a native OS keyboard layout

We need system-wide conversion while typing on Windows, macOS and Linux (including Wayland), with a trivial on/off switch. We decided to build a background daemon with a tray icon and an `Alt+Shift` global hotkey — not a native keyboard layout/text service registered in the OS language list.

## Considered Options

1. **Native OS layouts** (Windows TSF/layout DLL, macOS Input Method, Linux IBus engine): the "true" UX (appears in Win+Space / Input menu), but requires three different native languages (our core is Rust), roughly triples the work, and Microsoft/Apple/Google are expected to ship official Uzbek layouts following the 2026 alphabet law (effective 2026-10-21, in force 2027-04-22). When official layouts arrive, the selector UX becomes available anyway — and our daemon composes with them instead of conflicting.
2. **Third-party text expander (Espanso etc.)**: rejected after hands-on testing — heavy setup, no easy on/off, no single-click language feel.
3. **Daemon**: one Rust codebase for all three OSes (verified in `docs/research/language-choice.md`: Windows `WH_KEYBOARD_LL`, macOS `CGEventTap`, Linux evdev+uinput which works on Wayland), single toggle behavior everywhere, ships as one binary per OS.

## Consequences

- We will never appear in the OS language picker; the tray icon + `Alt+Shift` is our "language switch".
- macOS needs Accessibility (TCC) permission; Linux needs one-time evdev/uinput access (udev rule).
- On Windows, input cannot be injected into elevated (admin) apps from a medium-integrity process without `uiAccess`.
- Native layout shells (TSF/IME/IBus) remain a future option (ADR-worthy when started); the conversion core must stay UI-free so it can be reused there.

_Amended by [ADR-0009](0009-ship-tsf-text-service.md): on Windows we **will** appear in the OS language picker via a TSF text service; the daemon stays as fallback. Linux/macOS remain picker-less per the original decision._
