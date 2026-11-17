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