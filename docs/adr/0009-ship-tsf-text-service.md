# Ship a TSF text service on Windows (in addition to the hook daemon)

We decided that Yangi O'zbek Klaviaturasi **will** appear in Windows' Win+Space language picker via a real Text Services Framework (TSF) text service. The existing hook daemon is not replaced: it stays as fallback for non-TSF apps and as the common path for Linux/macOS. This resolves the tension with ADR-0001, whose "we will never appear in the OS language picker" consequence is now amended for Windows specifically.

## Considered Options

1. **Hook daemon only** (original ADR-0001 position): keep relying on the low-level hook + tray toggle; wait for official Uzbek layouts to cover the picker UX. Rejected because the daemon's injection cannot target elevated/admin apps from a medium-integrity process, and a first-class `O'zbek (Yangi)` entry in the language list is the expected UX for a keyboard product.
2. **TSF text service** (chosen): a C++ COM shell over the Rust core, registered as a language profile. Gives the native picker UX on Windows while the conversion core stays UI-free and reusable.
3. **Wait for official layouts**: deferred — official layouts (law in force 2027-04-22) may arrive, but shipping our own gives control over the conversion rules and a consistent cross-platform feel; the daemon composes with them rather than conflicting.

## Consequences

- ADR-0001's "never appear in the OS language picker" now reads "never appear *except on Windows, via TSF*"; Linux/macOS still use the tray toggle.
- T9 (COM service, registration, uninstall) becomes a real shipping milestone, not an experiment; the ABI smoke build already committed is the first slice.
- The COM DLL is never shipped partially registered: full build + Win+Space interactive verification required before distribution (per ADR-0008).
- The conversion core (`crates/core`) must remain UI-free so both the daemon and the TSF shell reuse it.
## Desktop preview amendment (2026-12-24)

The per-user desktop preview uses the hook daemon and the current keyboard layout. Its installer never registers a language profile or removes an existing TSF profile. The TSF release remains a separate package. Use one converter at a time. Left-clicking the tray face and Ctrl+Alt+Y both reset the current word and toggle the daemon. The right-click menu also controls the language model independently.

Build with `pwsh -NoProfile -File scripts/package-desktop.ps1` after preparing the release data. The preview ships the verified model.ykmm, lexicon.bin and a separate normalized suggestions.bin. The hook cannot type into higher-integrity processes. The tray face indicates the daemon toggle only.

Windows Desktop registers Ctrl+Alt+L with MOD_NOREPEAT for alphabet switching. The shortcut follows the same command as Settings → Writing and preserves the power toggle. If another application owns the shortcut, the manual switch stays available. The introduction uses a single native EDIT with the shared keyboard path. Slint paints the surrounding instructions only.
