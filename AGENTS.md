# Agents

Navigation pointers and non-obvious gotchas for `yangi-klaviyatura`.

- **Domain vocabulary:** read `GLOSSARY.md` before naming symbols, writing docs, or reviewing conversion logic.
- **Architectural decisions:** check `docs/adr/` before changing conversion rules, hotkeys, or OS shell boundaries; amend the relevant ADR + `GLOSSARY.md` in the same PR when reversing a decision.
- **Coding standards & review rules:** read `CONTRIBUTING.md` (Uzbek `///`/`//!` doc comments, `unsafe` boundaries, `mmap` atomic-write rule).
- **Quality bar & offline data:** `crates/engine/tests/quality.rs` can skip when neither `model.bin` (preferred) nor `model.ykmm` is present in the data directory. In worktrees or fresh clones, set `YANGI_KLAVIYATURA_DATA=<path-to-data>` (or build `lexicon.bin` via `cargo run --release -p yangi-klaviyatura-engine --bin build_lexicon -- --data <dir>`).
- **Windows TSF builds & live testing:** build with `pwsh -NoProfile -ExecutionPolicy Bypass -File native/tsf/build.ps1`; install with `sudo pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/install-tsf.ps1`. Already-open apps (including T3 Code and existing Notepad tabs) keep the old COM DLL in memory until restarted — always verify in a newly launched app.
- **CI monitoring:** use `gh run watch <id> --compact --interval 15 --exit-status` instead of raw `gh run watch` to avoid verbose screen-refresh floods.
