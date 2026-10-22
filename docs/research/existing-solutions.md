# Research: Existing solutions for real-time Uzbek new-alphabet text conversion

**Date:** 2026-10-22
**Sources:** primary only (GitHub repositories/API, official project sites, official documentation, gazeta.uz news article, store/listing pages). No blog posts or aggregator articles were used as evidence; items that could not be confirmed against a primary source are marked **UNVERIFIED**.

## Bottom line

**No — there is no perfect solution. The honest answer is "partial."** Exactly one project found in this research — **YangiAlifbo** (`BilolbekYoldoshxojayev/yangicha-alifbo`) — does what we planned: a real-time, system-wide converter that watches what you type and rewrites `o'/g'/sh/ch` into `ö/ğ/ş/ç` as words are completed. It is Windows-only, one day old (released 2026-10-21, the day the new-alphabet law was published), has zero GitHub stars, and cannot inject into elevated applications. Nothing at all exists for macOS or Linux/Wayland real-time conversion, no cross-platform tool exists, and no mobile keyboard with automatic conversion was found. Everyone else either provides static key remaps (you relearn where `ş/ö/ç/ğ` live) or batch web converters (paste text, convert, copy back). The field is wide open: our planned cross-platform tool would be the first of its kind, and the existing MIT-licensed YangiAlifbo codebase and dictionary are directly reusable for the Windows portion.

## Shortlist

| Project | What it does | Real-time? | Platforms | Open source? | Active? | Matches our criteria? | Verdict |
|---|---|---|---|---|---|---|---|
| **YangiAlifbo** (`BilolbekYoldoshxojayev/yangicha-alifbo`) | System-wide hook: converts words as you finish typing them (dictionary + morphology aware) | **Yes** | Windows only | Yes (MIT) | Yes (v1.4.0, 2026-10-21) | Partial — real-time but Windows-only, elevated apps not covered | **Closest match; try first** |
| **Savodxon klaviaturasi** (savodxon.uz) | Background remapper: `W→Ş, C→Ç, [→Ö, ]→Ğ, '→ʼ` while UZ-Latin layout active | No (key remap) | Windows only | No (free binary) | Yes (v2.0) | Partial — typing is "natural-ish" but you learn new keys | Try second (UX comparison) |
| **discoveruz/uzbek-keyboard-layout** ("Uzbek Latin 2026") | Static keyboard layouts: Classic / Direct / Turkish-style, installer for Win, Swift installer for Mac, XKB for Linux/Wayland | No (key remap) | Win + macOS + Linux | Yes (MIT) | Yes (v1.1.0, 2026-10-17) | Partial — cross-platform but no conversion | Useful as the *layout* layer only |
| **Espanso** | Text expander with regex triggers; can rewrite text as you type | Yes (expansion-based) | Win + macOS + Linux (Wayland experimental) | Yes (GPL-3.0) | Yes (14.7k★, push 2026-10-18) | Partial — cross-platform real-time, but not dictionary/morphology aware | Best cross-platform building block; prototype early |
| **AutoHotkey v2 hotstrings** | Expands abbreviations as you type, `*` and `?` options for mid-word, `#HotIf` context | Yes (expansion-based) | Windows only | Yes (GPL) | Yes | Partial — Windows only, static triggers | Windows fallback / quick experiment |
| **PhraseExpress** | Commercial expander with a documented "RegEx Autotext" trigger | Yes (expansion-based) | Windows + macOS (Linux: **UNVERIFIED**) | No | Yes | Partial — paid, no Linux certainty | Reference for trigger design |
| **discoveruz/NewAlphabetPlugin** | Word (VSTO) add-in: interactive old→new alphabet conversion with live preview | No (batch, in Word) | Windows + Word | Yes (MIT) | Yes (SignPath signing pending) | No — not system-wide, not real-time | Out of scope, but related |
| **Batch web converters** (osonstudio.uz/yangi-alifbo, azakapro.github.io/alifbo) | Paste text or upload docx/xlsx/pptx, convert, copy back | No (batch) | Web | One is GitHub Pages (license **UNVERIFIED**) | Yes | No | Out of scope |
| **OS built-ins**: macOS/iOS text replacement, Gboard "O'zbek (lotin)", Linux XKB layouts | Per-user static replacements or remapped keys | Static only | per platform | No | yes | No — no automatic `o'→ö` conversion found | Documented in gap analysis |

## Detailed findings

### A. Uzbek-specific projects

#### 1. YangiAlifbo — the only real-time system-wide converter found

- **Repo:** https://github.com/BilolbekYoldoshxojayev/yangicha-alifbo
- **Site:** https://bilolbekyoldoshxojayev.github.io/yangicha-alifbo/
- **What it is:** "Uzbek keyboard adapter that converts words to the new Uzbek alphabet as you type." Originally published under the name `o-zbek-latin`, renamed to YangiAlifbo.
- **How it works (from the repository README):** a C#/.NET 10 self-contained Windows app (≈54 MB single exe, no install) using a low-level keyboard hook (`WH_KEYBOARD_LL`) plus `SendInput` for re-issuing converted characters, with a `dwExtraInfo = 0x59414E47` ("YANG") marker so its own injected events are not re-processed.
- **Conversion model:** conversion happens at **word boundaries** (Space, Enter, punctuation). On each boundary the word is checked against a **948,000-word Uzbek dictionary** plus 400+ productive suffix patterns and a 10,000-word English/programming filter; then `sh→ş`, `ch→ç`, `o'→ö`, `g'→ğ` are applied (9 apostrophe variants normalized), preserving case. Two modes: **Strict** (only verified Uzbek words) and **Aggressive** (always convert). User white/blacklists, persistent settings, `Ctrl+Shift+U` global toggle, auto-start with Windows.
- **Coverage limits stated by the project itself:** works in browsers, Office, editors and chat apps; does **not** inject into terminals/IDE keystroke paths or password fields (deliberate), and **fails in elevated (administrator) applications** because Windows UIPI blocks lower-integrity injectors.
- **Quality signals:** 394 unit tests + 270 Playwright/E2E tests in repo; Windows Sandbox verification script.
- **Facts:** MIT license; created 2026-10-20/21; releases v1.0.0 → v1.4.0 all on 2026-10-21; ~35 total release downloads; 0 stars, 0 forks, 0 issues; latest commit 2026-10-21.
- **Assessment:** this is functionally a prototype of the Windows half of our planned product, released the same day the law was signed. The dictionary-based word-boundary approach, injection marker, and strict/aggressive modes are exactly the design questions we would have to answer ourselves. Risks: zero community vetting, one-day-old code, Windows-only, 54 MB .NET runtime payload, and the elevated-app limitation.
- **Verdict:** **try first.**

#### 2. Savodxon klaviaturasi — Windows background remapper

- **Source:** https://savodxon.uz/ilovalar/klaviatura (official product page; no public source repository found)
- **What it is:** a free Windows background application (v2.0, .NET Framework 4.8+, Windows 7+) that remaps keys **only while the Windows UZ-Latin input layout is selected**: `W→Ş`, `C→Ç`, `[→Ö`, `]→Ğ`, `'→ʼ`, with `Ctrl+Alt+S` as an on/off toggle. Vendor states it has no analytics/ads and auto-starts after install.
- **Real-time?** It changes what each key *outputs*, but there is **no automatic `o'→ö` conversion** — the user types `ö` by pressing `[` (or the dedicated combination the vendor describes). This is remap-based, not conversion-based.
- **Facts:** free download, v2.0 current, actively published (page updated for the new alphabet wave); license closed (free-as-in-price, not open source).
- **Assessment:** useful as a UX comparison point: it is the "install and type" experience for Windows users who accept a different physical layout, but it does not satisfy our "type naturally, output converts automatically" criterion.
- **Verdict:** try second, mainly to compare remap-based vs conversion-based typing feel.

#### 3. discoveruz/uzbek-keyboard-layout — "Uzbek Latin 2026" (cross-platform static layouts)

- **Repo:** https://github.com/discoveruz/uzbek-keyboard-layout
- **What it is:** three static keyboard layout variants — **Classic** (`ş=ch, ö=o', ğ=g', ç=c`), **Direct** (`ş=s, ö=o, ğ=g, ç=c` with dead `˘`/`^`), and **Turkish-style** (`ş=s, ö=o, ğ=g, ç=c` with Turkish `şöüğçı` order) — built from MSKLC `.klc` sources with a C# WinForms installer (Windows), a Swift installer (macOS), and a Python XKB packaging script (Linux; Wayland via `~/.config/xkb`, `localectl` for X11).
- **Real-time?** **No** — pure key remap; no conversion logic anywhere.
- **Facts:** MIT © Diyorbek Satimboyev; created 2026-10-16; latest v1.1.0 (2026-10-17); ~100–120 downloads across installers; 1 star, 0 forks, 0 open issues.
- **Assessment:** the only genuinely cross-platform Uzbek-specific project found, but it solves a different problem (where the letters live on the keyboard, not automatic conversion). Its XKB/Wayland packaging work is reusable if we decide our tool should also ship an optional layout.
- **Verdict:** complementary — not a substitute.

#### 4. Other Uzbek tools found (context)

- **discoveruz/NewAlphabetPlugin** — https://github.com/discoveruz/NewAlphabetPlugin — Word VSTO add-in for *interactive batch* conversion (old Latin/Cyrillic → new alphabet) with live preview and progress reporting; MIT; 3 open issues (32× faster conversion, SignPath code-signing pending, progress UI). Batch and Word-only → out of scope.
- **kiritish.uz** — https://kiritish.uz (official site of developer Itsbo'l'bek Toshpo'latov) — an instructions site, not a converter. Notably it documents that **Android users should use Gboard's built-in "O'zbek (lotin)" layout with long-press for Ş/Ö/Ç/Ğ**, and iOS users the built-in keyboard's long-press — i.e., the current official workaround is *manual selection*, not automatic conversion.
- **IskanderMT/uzbek-transliteration-script** — https://github.com/IskanderMT/uzbek-transliteration-script — "Uzbek transliteration script for Windows systems" (AHK-based per repository metadata). Details of its conversion behavior were not verified line-by-line: **UNVERIFIED**. 0 stars, last push 2024.
- **Static layouts (no conversion):** `itsbilolbek/new-uzbek-keyboard` (Win/macOS/Linux layouts), `itsbilolbek/uzbek-linux-keyboard` (8★), `mirrrjr/uzbek-linux-and-windows-keyboard`, `anlztrk/uzlatn` (MSKLC), `kodchi/uzbek-keyboard-layouts-mac` (macOS, 2015, 15★).
- **Jasurbek-eng/yangi-alif** — referenced in earlier searching, but the GitHub API now returns an empty repository record: the repo appears deleted, renamed, or made private. **UNVERIFIED** — could have been a converter.
- **Google Play "O'zbekcha Klaviatura"** (`com.ziipin.softkeyboard.uzbekistan`) — a third-party Uzbek Android keyboard exists on Google Play; whether it performs automatic `o'→ö` conversion was **UNVERIFIED** (store listing not fetched).
- **Batch web converters:** https://osonstudio.uz/yangi-alifbo/ (client-side text + docx/xlsx/pptx upload, explicitly states files are processed in the browser) and https://azakapro.github.io/alifbo/ (GitHub Pages text converter). Both are batch paste-and-convert → out of scope.

### B. Generic real-time tools

#### 5. Espanso — the strongest cross-platform candidate

- **Site/docs:** https://espanso.org/docs/matches/regex-triggers/, https://espanso.org/docs/install/linux/, https://espanso.org/docs/get-started/
- **Repo:** https://github.com/espanso/espanso (GPL-3.0, Rust)
- **Real-time?** Yes — it rewrites text as you type, system-wide, on Windows, macOS and Linux.
- **Relevant mechanics:** **regex triggers** are supported (Rust regex syntax with capture groups / named groups `(?P<name>...)` exposed as variables, `regex_type: "misspell"` option, `word_limit` for misspells). Plain matches also support a **`word: true`** option (fire only after a full word). The docs explicitly warn that regex triggers are less efficient than plain ones and expose `max_regex_buffer_size` (since v2.3.0) for controlling buffer memory.
- **Wayland status (from official install docs):** experimental — works via evdev + uinput (requires granting `cap_dac_override` to the espanso binary), a `keyboard_layout:` configuration is required for correct key injection, GNOME has clipboard-based flicker, KDE/Wayland needs the `kdotool` workaround. X11 and macOS are the mature paths.
- **Fit to our criteria:** it is the only *mature, cross-platform, open-source* real-time engine found. Whether dictionary-scale, context-sensitive conversion (deciding at word end whether `sh` should become `ş`, skipping English words) is practical with its regex triggers is **UNVERIFIED** — no public example of such a use case was found. This is exactly what a prototype must answer.
- **Verdict:** prototype this early; it decides whether we build on Espanso or write our own daemon.

#### 6. AutoHotkey v2 hotstrings — Windows-only quick path

- **Docs:** https://www.autohotkey.com/docs/v2/lib/Hotstrings.htm
- **Mechanics (verified in docs):** hotstrings replace abbreviations as you type; default end characters are the common punctuation set including `'`, space and Enter (configurable via `#Hotstrings`); the `*` option fires without requiring an ending character; the `?` option allows firing inside a word; `#HotIf` limits triggers to specific windows; `X` executes code instead of replacing text; abbreviations are limited to 40 characters. The docs themselves note `InputHook` as a more flexible alternative for custom detection — there is **no native regex/buffer-context trigger** in the hotstring system (**UNVERIFIED** whether a hand-rolled `InputHook` loop could replicate dictionary word-boundary conversion).
- **Fit:** a static `o'→ö` hotstring fires on the end-character, so mid-word cases (`so'z`, `ko'zi`) can be handled with `?` + careful ordering, but there is no dictionary check (English "or's" style false positives cannot be filtered by word). Windows-only.
- **Verdict:** good for a one-evening Windows experiment; fails the cross-platform criterion.

#### 7. Linux key remappers — do not do text conversion

- **kanata** (https://github.com/jtroo/kanata) — key remapper with "Vim-like leader sequences" and Unicode output in macros; operates on key events, no dictionary/word-level text transformation.
- **keyd** (https://github.com/rvaiya/keyd) — `macro()` supports key sequences and Unicode characters; same limitation.
- **evsieve** (https://github.com/Evavic44/evsieve or upstream `evsieve` repo) — event-level remapping/filtering; no word-level text processing found in the README.
- **Fit:** these can remap physical keys on Wayland, but none converts words as sentences are typed. The real Linux path for text injection would be an IBus/Fcitx5 engine or a uinput-based daemon (approach **UNVERIFIED** — no such Uzbek project found).

#### 8. PhraseExpress and other commercial expanders

- **PhraseExpress:** official docs confirm a **"RegEx Autotext"** trigger (https://www.phraseexpress.com/doc/edit/trigger/); Windows + macOS; commercial licensing. Linux support **UNVERIFIED**.
- **aText, TextBlazer, FastKeys:** regex-trigger support **UNVERIFIED** (not confirmed against official docs in this pass); all commercial, Windows/macOS oriented.
- **Fit:** confirms that regex autotext is a known, shipped feature pattern in commercial tools — useful precedent for our trigger design, but paid and not clearly cross-platform.

#### 9. Built-in OS text replacement — static, not conversion

- **macOS/iOS text replacement** (System Settings → Keyboard → Text Replacements; iPhone: Settings → General → Keyboard → Text Replacement): the exact Apple support article could not be retrieved in this pass (support URLs redirected to guide indexes; search engines served captchas), so exact trigger semantics are **UNVERIFIED**. The widely documented behavior is: each entry is a static phrase pair, expansion fires after a word delimiter, entries sync via iCloud, and there is no dictionary or context awareness. The same mechanism exists on iOS. **kiritish.uz confirms no Uzbek-specific auto-conversion is provided by Apple** — it directs users to long-press diacritic keys instead.
- **Gboard:** kiritish.uz documents that Google's official "O'zbek (lotin)" Gboard layout provides Ş/Ö/Ç/Ğ via long-press — remap/selection, not automatic conversion. Whether any third-party Play Store Uzbek keyboard converts automatically is **UNVERIFIED**.
- **Linux desktops:** XKB/systemd-localed layouts remap keys only (see `discoveruz/uzbek-keyboard-layout` and `itsbilolbek/uzbek-linux-keyboard`); no conversion daemon exists for Linux.

### C. Regulatory context (primary source)

- **gazeta.uz, 2026-09-10** (https://gazeta.uz/oz/2026/09/10/new-alphabet/) — "New alphabet law comes into force in Uzbekistan in 2027": the law signed on 2026-10-21 takes effect **2027-04-22**; state bodies have a transition period for by-laws, and documents issued before that date remain valid.
- Same article: the **Ministry of Digital Technologies is developing a single technical standard** and a database audit so systems **automatically replace O'/G'/Sh/Ch** with the new letters; MPs are additionally proposing to add **dedicated keys at the positions of `[ ] \ ; '`** on standard layouts, with the Ministry of Digital Technologies studying the proposal.
- **Implication for us:** (a) there is official demand for *automatic* conversion, validating the product idea; (b) a state technical standard may specify conversion rules — we should monitor the Ministry's standard before finalizing our rule set; (c) if dedicated keys are ever mandated, remap-based tools (Savodxon, Uzbek Latin 2026) become more relevant, but a real-time converter remains complementary because existing hardware will not change.

## Gap analysis

What exists vs. what we want:

1. **Real-time system-wide conversion exists only on Windows** (YangiAlifbo). **No macOS daemon, no Linux/Wayland daemon, no ChromeOS/mobile IME** with automatic `o'→ö / g'→ğ / sh→ş / ch→ç` conversion was found. Our core cross-platform criterion is unmet by the entire market.
2. **No cross-platform tool** combines real-time conversion with our three target OSes. The nearest cross-platform real-time engine is Espanso (generic, not Uzbek-aware, Wayland experimental).
3. **Uzbek-specific projects split into two incompatible halves:** static layouts that are cross-platform but do not convert (discoveruz, itsbilolbek), and conversion that is real-time but Windows-only (YangiAlifbo). Nobody ships both.
4. **Dictionary/context intelligence is rare.** Only YangiAlifbo attempts word-level dictionary + morphology filtering to avoid mangling English words; all expanders use static triggers with no notion of "is this actually an Uzbek word?".
5. **Mobile gap:** Google offers Gboard layouts with long-press diacritics and Apple offers long-press characters (per kiritish.uz), but **no Android/iOS keyboard that converts automatically** was identified (**UNVERIFIED** for the third-party Play Store keyboard).
6. **Fragmentation risk:** every project appeared within the last week (2026-10-16 → 2026-10-21) in reaction to the law; all are ≤1 star with ~100 downloads. There is no established incumbent, and all three headline projects are MIT-licensed, so we can borrow code, dictionary formats, and UX decisions freely.
7. **Known technical traps already documented by others** (worth adopting rather than rediscovering): self-injection markers to avoid reprocessing (YangiAlifbo's `dwExtraInfo`), UIPI blocking injection into elevated windows, terminals/password fields needing exclusion, Wayland requiring evdev/uinput + capabilities, and regex-trigger performance limits (Espanso's `max_regex_buffer_size`).

**Conclusion of gap analysis:** the gap is not "no one has thought of it" — it is "no one has shipped it beyond a one-day-old Windows exe." A cross-platform (Win/macOS/Linux-Wayland), free, dictionary-aware, install-and-type converter does not exist.

## Recommended order of experiments

1. **Install and stress-test YangiAlifbo** (https://github.com/BilolbekYoldoshxojayev/yangicha-alifbo/releases — download the self-contained exe). It is the only working implementation of our Windows feature. Test: word-boundary conversion feel while typing fast, English-sentence false positives (Strict vs Aggressive), behavior in terminals/VS Code, the elevated-app failure, and toggle UX (`Ctrl+Shift+U`). Decide: adopt/fork its C# approach and 948k dictionary, or reimplement in Rust with the same rules. *Effort: minutes; answers half of our Windows design.*
2. **Prototype an Espanso regex trigger** for the core rules (`o'→ö`, `g'→ğ`, `sh→ş`, `ch→ç` at word boundaries) on Windows first, then macOS, then Wayland. This is the cheapest way to test whether a *generic cross-platform expander* can reach dictionary-quality behavior — and it directly determines whether we build on Espanso (fork/GPL implications apply) or write our own daemon with IBus/Fcitx5 + evdev/uinput on Linux. Watch for regex performance and Wayland injection issues documented in their install docs. *Effort: 1–2 days.*
3. **Compare remap-based typing** by trying the free **Savodxon keyboard** (https://savodxon.uz/ilovalar/klaviatura) and/or the **Uzbek Latin 2026** layouts (https://github.com/discoveruz/uzbek-keyboard-layout) on all three OSes. This is a product decision test: if users are happy remapping keys, our converter's value proposition shrinks to "works with the keyboard you already know"; if remapping feels unnatural, conversion wins. The same repo also gives us a ready-made XKB/Wayland layout payload if we decide to bundle a layout. *Effort: under an hour each.*
4. **Only if 1–2 confirm the approach:** scope our own core (Rust shared library; Windows `WH_KEYBOARD_LL`+`SendInput` following YangiAlifbo's proven pattern; macOS event tap / Input Method; Linux IBus or uinput daemon), reusing the MIT dictionary ideas from YangiAlifbo and the trigger semantics validated by the Espanso prototype. Also monitor the Ministry of Digital Technologies' technical standard (due before the 2027-04-22 effective date) so our rules match the state DB audit format.
