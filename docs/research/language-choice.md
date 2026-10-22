# Language choice for the core + desktop daemons of the Uzbek Latin keyboard converter

**Date:** 2026-10-22
**Status:** Research report (primary sources only)
**Project:** Cross-platform system-wide keyboard text converter for the new Uzbek Latin alphabet (o'/g' → ö/ğ, optionally sh/ch → ş/ç), architecture = shared conversion "core" + thin per-platform shells (Windows `WH_KEYBOARD_LL` → future TSF; macOS `CGEventTap` → future Input Method; Linux evdev grab + uinput → future IBus/Fcitx5; 2027+ Android IME / iOS Keyboard Extension).

**Summary:** Rust is the only candidate language for which a *verified* primary-source path exists on every platform we need, today and for the planned future paths. Microsoft's own docs describe exactly the low-level keyboard hook pitfalls (message-loop requirement, `LowLevelHooksTimeout` silent removal, injection flags, UIPI), and Rust reaches that API through the official `windows-rs`/`windows-sys` crates — with kanata (Rust) proving the whole loop (hook → convert → `SendInput`) in production. On macOS, Apple's current documentation for `CGEvent.tapCreate` confirms both the run-loop model and the assistive-access permission gate, and kanata likewise drives `CGEventTap` from Rust via the `core-graphics` crate. On Linux, the kernel's evdev/uinput interfaces are display-server-agnostic by construction (kernel docs + keyd/evsieve explicitly market Wayland/X11/VT independence), and the `evdev` Rust crate exposes `EVIOCGRAB` (`Device::grab`) directly. For the IME endgame, IBus is introspectable and real Rust IBus engines already exist (eei, ibus-afrim: Rust + thin C shim), while Fcitx5's official tutorial makes it a C++17-addon platform (limited Lua) — bridged from a Rust core via `cxx` if needed. Mobile FFI is best served by UniFFI (documented "full support for Kotlin, Swift"). C++ remains the strongest *alternative* (it natively speaks Fcitx5/TSF/Objective-C++), but costs the most in solo-developer safety and speed; C# is fastest *on Windows only* and weakens the Linux/macOS and mobile stories; Go is hobbled by cgo for macOS and missing hook bindings in `x/sys`; TypeScript/Node still requires C/C++ native addons for the OS interception layer and adds a runtime to ship; Python is unsuitable as the daemon language (interpreter to embed/ship, and no primary-source evidence of a production-grade system-wide hook daemon in Python).

---

## Methodology

- Every substantive claim below is followed by the URL of the **primary source that owns the claim**: Microsoft Learn (Win32 API reference), Apple developer documentation (retrieved via Apple's official `developer.apple.com/tutorials/data/documentation/...json` documentation data endpoint, because the HTML pages are JavaScript-rendered), Linux kernel documentation and the kernel UAPI header, official project documentation/sites (ibus `meson.build` + repo, fcitx5 official wiki tutorial), official crate/package documentation (docs.rs, pkg.go.dev, rustup book, Mozilla UniFFI guide), and the **source code and release artifacts of real projects** (kanata, keyd, evsieve, Interception, eei, ibus-afrim) fetched from their canonical repositories.
- General web search was **not available** in this research session (search API returned HTTP 402), so URLs were targeted directly; official search endpoints that *were* used: Microsoft Learn's docs search API (`learn.microsoft.com/api/search`) and the GitHub REST API (repo/language metadata).
- Anything I could not confirm from such a source is explicitly marked **UNVERIFIED**. Claims marked *(judgment)* are reasoning, not sourced facts.
- Note on kanata: it is used heavily here as evidence because it is a production, cross-platform keyboard daemon that already implements all three desktop interception paths we plan to use. Its existence is evidence of *feasibility*, not of design correctness for our different problem (we convert text; kanata remaps keys).

---

## Q1 — Windows: `SetWindowsHookExW(WH_KEYBOARD_LL)` per language

### 1.1 The API itself (facts that constrain *every* language equally)

- `WH_KEYBOARD_LL` (value 13) "Installs a hook procedure that monitors low-level keyboard input events" and is **Global only** (scope table in the remarks). — https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowshookexw
- The hook callback (`LowLevelKeyboardProc`) **"is called in the context of the thread that installed it. The call is made by sending a message to the thread that installed the hook. Therefore, the thread that installed the hook must have a message loop."** — https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc
  → Language consequence: a dedicated thread with a Win32 message pump is mandatory (or the main GUI thread must pump). This is a *design* requirement, not a language barrier.
- **Injection / no-DLL-injection nuance:** "the `WH_KEYBOARD_LL` hook is not injected into another process. Instead, the context switches back to the process that installed the hook and it is called in its original context." — https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc
  The same time, `SetWindowsHookExW` remarks say global hooks generally "must be in libraries" and "An error may occur if the hMod parameter is NULL and dwThreadId is zero or specifies the identifier of a thread created by another process." — https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowshookexw
  In practice low-level hooks are installed **from an EXE with `hMod = NULL`** (proven by kanata below); the DLL-injection language covers *other* hook types. *(The exact NULL-hMod behavior for `WH_KEYBOARD_LL` is exercised in production but the doc text is ambiguous — treat as a spike item.)*
- **Hook timeout (critical pitfall):** the hook procedure "should process a message in less time than the data entry specified in the `LowLevelHooksTimeout` value in `HKEY_CURRENT_USER\Control Panel\Desktop` … If the hook procedure times out, the system passes the message to the next hook. However, on Windows 7 and later, **the hook is silently removed without being called. There is no way for the application to know whether the hook is removed.**" Since Windows 10 1709 the maximum allowed timeout is 1000 ms (default is 1000 ms if configured higher). Microsoft further advises: run low-level hooks "on a dedicated thread that passes the work off to a worker thread and then immediately returns. In most cases … it should monitor raw input instead." — https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc
  → Our converter must do its rule evaluation fast (trivial for a small state machine) and never block the hook thread.
- **Injected-event flags:** `KBDLLHOOKSTRUCT.flags` contains `LLKHF_INJECTED` (0x10, "event was injected … from any process") and `LLKHF_LOWER_IL_INJECTED` (0x02, injected from lower integrity level). — https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-kbdllhookstruct
  → An echoing converter must filter its own injected events or it will recurse (`SendInput` re-enters the hook).
- **UIPI limits output, not capture:** "This function [SendInput] fails when it is blocked by UIPI. … Applications are permitted to inject input only into applications that are at an equal or lesser integrity level." And notably, "neither GetLastError nor the return value will indicate the failure was caused by UIPI blocking." — https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput
  → Converting keystrokes *into elevated (admin) windows* from a medium-integrity process will silently fail. The full `uiAccess` manifest remedy for accessibility tooling is referenced by Microsoft's hook docs (Store-app section mentions "UIAccess processes (accessibility tools)") but the complete uiAccess mechanics were **not retrieved** — **UNVERIFIED**, spike item.
- **Store (UWP) targets:** "window hook DLLs are not loaded in-process for the Windows Store app processes … unless they are installed by either UIAccess processes", but for `WH_KEYBOARD_LL` "The notification is delivered on the installer's thread." — https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowshookexw
- **.NET-specific pitfall (documented by Microsoft on the API page):** "In .NET apps, you must ensure the callback is not moved around by the garbage collector (otherwise your app will crash with an ExecutionEngineException). One way to do this is by making the callback a static method of your class." — https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowshookexw

### 1.2 Rust — **feasible, official bindings, production-proven**

- Microsoft maintains the official Rust projections ("Rust for Windows"): "`windows-rs` provides Rust crates for Windows APIs … `windows` and `windows-sys` provide broad API coverage behind feature flags for binary applications." — https://github.com/microsoft/windows-rs (README fetched via `https://api.github.com/repos/microsoft/windows-rs/readme`); canonical generated docs: https://microsoft.github.io/windows-docs-rs/ (linked from https://docs.rs/windows/latest/windows/)
- Verified directly: the official `windows-sys` crate documents **`SetWindowsHookExA` / `SetWindowsHookExW`** under `Win32::UI::WindowsAndMessaging` — https://docs.rs/windows-sys/latest/windows_sys/Win32/UI/WindowsAndMessaging/
- Production proof (kanata, Rust): `src/oskbd/windows/llhook.rs` calls
  `SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), ptr::null_mut(), 0)`, keeps the user callback in a `thread_local!` `Cell`, unhooks on `Drop`, and in `hook_proc` **drops events where `LLKHF_INJECTED` is set** with the comment "`SendInput()` internally calls the hook function. Filter out injected events to prevent infinite recursion." The file's comments cite the Microsoft `LowLevelKeyboardProc`/`KBDLLHOOKSTRUCT` docs verbatim; the file originates from the `kbremap` project. — https://raw.githubusercontent.com/jtroo/kanata/main/src/oskbd/windows/llhook.rs (origin: https://github.com/timokroeger/kbremap)
- kanata's dependency set shows both binding styles in use: `winapi` (for the hook) and `windows-sys` with `Win32_UI_WindowsAndMessaging` (plus an optional kernel `Interception` driver backend via `kanata-interception`). — https://raw.githubusercontent.com/jtroo/kanata/main/Cargo.toml

### 1.3 C# / .NET — **works natively via P/Invoke; two documented caveats**

- P/Invoke with source-generated `LibraryImport`, including callbacks "defined as a delegate that corresponds to the unmanaged function" — official .NET docs: https://learn.microsoft.com/en-us/dotnet/standard/native-interop/pinvoke
- Caveat 1 (GC of the callback delegate): Microsoft's own hook-API remarks (above): callback must not be moved by the GC.
- Caveat 2 (distribution): framework-dependent apps need the .NET runtime; Native AOT produces a self-contained native binary but "Apps include required runtime libraries (just like self-contained apps), increasing their size", requires the C++ toolchain on Windows / clang on Linux, and imposes trimming/AOT-compatibility limits. — https://learn.microsoft.com/en-us/dotnet/core/deploying/native-aot/

### 1.4 C / C++ — **native; this is the API's home**

The API, headers (`winuser.h`), and docs above are C; nothing additional to prove. *(Judgment: fine for the daemon, but no shared-core story for mobile without writing FFI yourself.)*

### 1.5 Go — **possible, but no first-party bindings for the hook API**

- Go's official extended stdlib `golang.org/x/sys/windows` package index contains **no** `SetWindowsHookEx*`, no `WH_*` hook constants, and no `CallNextHookEx` (verified by scanning the full package index on pkg.go.dev); it *does* export `NewCallback`/`NewCallbackCDecl` for writing callbacks callable from C. — https://pkg.go.dev/golang.org/x/sys/windows
  → A Go implementation must resolve `SetWindowsHookExW` manually (syscall/`GetProcAddress`) or take a third-party wrapper; feasible, extra glue, **UNVERIFIED** beyond the missing-binding fact (no spike performed).
- Go ⇄ C requires **cgo**: "Cgo enables the creation of Go packages that call C code", with pointer-passing restrictions because "Go is a garbage collected language"; crucially, **"cgo is disabled by default when cross-compiling"** and "When cross-compiling, you must specify a C cross-compiler" — https://pkg.go.dev/cmd/cgo
  Since macOS (CoreFoundation run loop + CGEventTap) realistically needs cgo, Go's otherwise-famous cross-compilation story degrades to per-OS builds with a C toolchain. *(UNVERIFIED: specific ergonomics of running a CFRunLoop/tap callback from cgo.)*
- Static binaries & size: "The linker in the gc toolchain creates statically-linked binaries by default. All Go binaries therefore include the Go runtime … A simple C 'hello, world' … around 750 kB … An equivalent Go program using fmt.Printf weighs a couple of megabytes". — https://go.dev/doc/faq

### 1.6 TypeScript / Node.js — **the OS layer must still be C/C++**

- Node's official addon wrapper docs: "header-only **C++ wrapper classes** which simplify the use of the **C based Node-API** provided by Node.js", ABI-stable across Node versions ("additions built with it run with Node.js versions which support the targeted Node-API version"). — https://github.com/nodejs/node-addon-api (README) and https://nodejs.org/api/n-api.html
  → A Node/TS core still requires a native C/C++ addon per platform to call `SetWindowsHookExW`/`CGEventTap`/evdev; you end up maintaining C++ *plus* a Node process. *(Judgment: strictly more moving parts for a per-keystroke latency-sensitive daemon; distribution ships a Node runtime — packaging approach (e.g. single-exec bundlers) **UNVERIFIED**, not researched.)*

### 1.7 Python — **not recommended for the daemon** (see also Q6)

- To run Python inside any host you must embed/initialize the interpreter and link against libpython (`Py_Initialize`, `pythonX.Y-config --ldflags --embed`). — https://docs.python.org/3/extending/embedding.html
- Linux-side access is technically available (the `evsieve` README even recommends the `python-evdev` library for complex event manipulation, and `keyd` uses an *optional* Python script for app-specific remapping), but **no primary-source evidence was found of a production system-wide Windows/macOS keyboard-hook daemon written in Python** — **UNVERIFIED**, and we did not find one while surveying the real projects (kanata Rust, keyd C, evsieve Rust, kmonad Haskell, Interception C/C++). *(Judgment: runtime to ship + packaging + latency/GIL concerns make it unsuitable as the core/daemon language; fine for tests and tooling.)*

---

## Q2 — macOS: CGEventTap in Rust

### 2.1 What Apple's documentation actually says (permission model + mechanics)

Source (official Apple documentation data for the current Swift API, `CGEvent/tapCreate(tap:place:options:eventsOfInterest:callback:userInfo:)`, described as "Creates an event tap", C counterpart `CGEventTapCreate`):
HTML: https://developer.apple.com/documentation/coregraphics/cgevent/tapcreate(tap:place:options:eventsofinterest:callback:userinfo:)
Data used: `https://developer.apple.com/tutorials/data/documentation/coregraphics/cgevent/tapcreate(tap:place:options:eventsofinterest:callback:userinfo:).json`

Verbatim quotes from that document:

- **Permission gate for key events:** "Event taps receive key up and key down events if one of the following conditions is true: The current process is running as the root user. **Access for assistive devices is enabled.** In OS X v10.4, you can enable this feature using System Preferences, Universal Access panel, Keyboard view."
  → Apple's own wording still references OS X v10.4 UI; the modern equivalent is the TCC **Accessibility** (Privacy & Security) grant. The mapping of "access for assistive devices" to the current TCC service is **UNVERIFIED from Apple dev docs** (kanata's source refers to TCC errors, e.g. an error path that "doesn't mention TCC" — https://raw.githubusercontent.com/jtroo/kanata/main/src/oskbd/macos.rs).
- **HID placement requires root:** "Only processes running as the root user may locate an event tap at the point where HID events enter the window server; for other users, this function returns [null]." (i.e., `kCGHIDEventTap` placement is root-only; session/annotated-session taps are the normal path.)
- **Mask silently degraded if not permitted:** "If the event tap is not permitted to monitor one or more of the events specified in the … parameter, then the appropriate bits in the mask are cleared. If that action results in an empty mask, this function returns [null]."
- **Run-loop model:** "Your callback function is invoked from the run loop to which the event tap is added as a source. The thread safety of the callback is defined by the run loop's environment." After creating a tap you must `CFMachPortCreateRunLoopSource` + `CFRunLoopAddSource`.
- **Passive vs active:** the `options` parameter is "A constant that specifies whether the new event tap is a passive listener or an active filter" (i.e., listen-only vs swallow/modify). — https://developer.apple.com/documentation/coregraphics/quartz-event-services (section index)

*(Whether a **plain CLI binary** can appear in the Accessibility TCC list at all — a known practical wrinkle for non-bundled tools — is **UNVERIFIED** here and should be an early spike.)*

### 2.2 Rust bindings status

- `core-graphics` (maintained by the Servo org; version **0.25.0**, released 2026-09-11 per docs.rs) exposes exactly the types needed: module `core_graphics::event` contains `CGEventTap`, `CGEventTapLocation`, `CGEventTapOptions`, `CGEventTapPlacement`, `CGEventType`, `CallbackResult`, `CGEventTapProxy` etc. — https://docs.rs/core-graphics/latest/core_graphics/ and https://docs.rs/core-graphics/latest/core_graphics/event/index.html (note: docs.rs reports only **28.52% of the crate documented** — thin docs, but the API surface is verified present)
- **Production proof (kanata, Rust on macOS):** `src/oskbd/macos.rs` imports `core_graphics::event::{CGEvent, CGEventTap, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement, CGEventType}` and `core_graphics::event_source::CGEventSource`, manages `tap.enable()` lifecycle, and also shows both output strategies: `event.post(CGEventTapLocation::AnnotatedSession)` / `event.post(CGEventTapLocation::HID)` **and** driving the Karabiner DriverKit virtual HID device (`karabiner_driverkit::regrab_input()`, `send_key`) — i.e., in one real project, macOS output uses CGEventPost for some events and a **DriverKit-based virtual device** for keyboard output, with TCC/IOHID error handling around it. — https://raw.githubusercontent.com/jtroo/kanata/main/src/oskbd/macos.rs (dependency declared in https://raw.githubusercontent.com/jtroo/kanata/main/Cargo.toml: `karabiner-driverkit = "0.4.0"`, `core-graphics = "0.25.0"`, `objc = "0.2.7"`, plus a TODO comment "delete cargo-clippy when the objc crate is replaced")
- **objc2** (the modern Objective-C runtime binding project that merged `objc`, `objc-foundation`, etc.) is actively maintained — https://github.com/madsmtm/objc2 (README). **UNVERIFIED:** whether objc2's generated framework crates cover CoreGraphics/Quartz Event Services specifically; the observed production pattern (kanata) is the C-API `core-graphics` crate + legacy `objc` crate, not objc2, for this subsystem.
- Whether **unprivileged** `CGEventPost` to the HID tap point is permitted for synthesized key events (kanata posts to both `AnnotatedSession` and `HID`) is **UNVERIFIED** — spike item (it decides whether we need CGEventPost-only output or a DriverKit-grade solution like kanata's).

---

## Q3 — Linux: evdev grab (EVIOCGRAB) + uinput under Wayland

### 3.1 Kernel documentation (the interfaces are display-server-agnostic)

- **evdev:** "evdev is the generic input event interface. It passes the events generated in the kernel straight to the program… **This is the preferred interface for userspace to consume user input, and all clients are encouraged to use it.**" Devices live in `/dev/input/eventX`. — https://www.kernel.org/doc/html/latest/input/input.html
- **EVIOCGRAB:** defined in the kernel UAPI header: `#define EVIOCGRAB _IOW('E', 0x90, int) /* Grab/Release device */` (plus `EVIOCREVOKE`). — https://raw.githubusercontent.com/torvalds/linux/master/include/uapi/linux/input.h
  Grab semantics are documented from the Rust side in the `evdev` crate: "**Grab the device through a kernel syscall. This prevents other clients (including kernel-internal ones such as rfkill) from receiving events from this device.**" — https://docs.rs/evdev/latest/evdev/struct.Device.html
- **uinput:** "uinput is a kernel module that makes it possible to emulate input devices from userspace. By writing to /dev/uinput … a process can create a virtual input device … the process can send events through it, that will be delivered to userspace and in-kernel consumers." Docs also recommend **libevdev** as the wrapper ("less error-prone than accessing uinput directly, and should be considered for new software"). — https://www.kernel.org/doc/html/latest/input/uinput.html
- **Wayland/X11 independence (by construction + corroboration):** evdev/uinput sit *below* the display server in the kernel, so neither Wayland nor X11 is involved. Real projects say so explicitly:
  - keyd: "a flexible system wide daemon which remaps keys using **kernel level input primitives (evdev, uinput)**", with a "client-server model that facilitates scripting and **display server agnostic** application remapping. (Currently ships with support for X, sway, and gnome (**wayland**))" and "System wide config (**works in a VT**)." — https://raw.githubusercontent.com/rvaiya/keyd/master/README.md
  - evsieve: "read events from Linux event devices (evdev) and write them to virtual event devices (uinput)" — https://raw.githubusercontent.com/KarsMulder/evsieve/master/README.md

### 3.2 What the real projects are written in (primary sources: their own repos)

| Project | Language | Evidence |
|---|---|---|
| **kanata** | Rust | Cargo.toml target deps: `evdev = "0.13.0"`, `nix` (ioctl feature), `mio`, `signal-hook` for Linux; `core-graphics`/`objc` for macOS; `winapi`/`windows-sys`/`kanata-interception` for Windows — https://raw.githubusercontent.com/jtroo/kanata/main/Cargo.toml . Linux code: `Device::open`, `dev.grab()?` / `dev.ungrab()?` (with comment "grab-ungrab-grab sequence magically fixes an issue with a Lenovo Yoga"), `uinput::VirtualDevice::builder()` — https://raw.githubusercontent.com/jtroo/kanata/main/src/oskbd/linux.rs |
| **keyd** | C | "hand tuned input loop written in C that takes <<1ms"; "written entirely in C … in less than 2000 lines of C"; kernel headers as only hard dependency; Python only for the *optional* app-mapper — https://raw.githubusercontent.com/rvaiya/keyd/master/README.md |
| **evsieve** | Rust | "Compiling this program requires the Rust toolchain and the libevdev library"; generates bindings with `rust-bindgen` — https://raw.githubusercontent.com/KarsMulder/evsieve/master/README.md (repo language metadata: Rust — `https://api.github.com/repos/KarsMulder/evsieve/languages`) |
| **Interception** (kanata's optional Windows backend) | C/C++ (kernel driver) | "Source code is built upon Windows Driver Kit"; driver installation "requires execution inside a prompt with administrative rights"; **dual-licensed with a separate paid "Interception API License"/"Interception License" for commercial use** — https://raw.githubusercontent.com/oblitum/Interception/master/README.md → licensing pitfall if we ever adopt the driver route on Windows (evdev/uinput on Linux needs no such driver) |

### 3.3 Permissions / ops facts (verified from kanata's official docs)

- User needs `input` **and** `uinput` group membership, `modprobe uinput`, a udev rule `KERNEL=="uinput", MODE="0660", GROUP="uinput"`, and optionally a systemd *user* service (or run as root; keyd runs as a root systemd service). — https://raw.githubusercontent.com/jtroo/kanata/main/docs/setup-linux.md and https://raw.githubusercontent.com/rvaiya/keyd/master/README.md (`sudo systemctl enable --now keyd`)
- Known ecosystem wrinkle (documented by keyd): because a virtual device subsumes real keyboards, **libinput's disable-while-typing** needs a quirk override (`/etc/libinput/local-overrides.quirks`) or trackpads misbehave — https://raw.githubusercontent.com/rvaiya/keyd/master/README.md (FAQ). Relevant to us: our converter also creates a virtual device.

**Conclusion for Q3:** evdev grab + uinput demonstrably works display-server-independently (Wayland *and* X11 *and* VT), and Rust has first-class, documented crate support (`evdev::Device::grab`, `uinput::VirtualDevice`) already used in production by kanata/evsieve.

---

## Q4 — IME path: IBus and Fcitx5 engine languages

### 4.1 IBus — C, Vala, Python officially; Rust proven feasible by third parties

- IBus's own build system declares its compiled languages as **C and Vala**, uses **GObject Introspection** (`gobject-introspection-1.0`, generating **`IBus-1.0.gir`** with `--warn-all`), generates a **Vala VAPI** (`vapigen`), and installs **Python (PyGObject) overrides** — https://raw.githubusercontent.com/ibus/ibus/master/meson.build (snippet: `[ 'c', 'vala' ]`, `python = import('python').find_installation('python3')`, `introspection_dep = dependency('gobject-introspection-1.0' …)`, `'Build vala binding': true`).
- Repo layout corroborates: `engine/main.vala` (the built-in "simple" engine is **Vala**), `bindings/pygobject`, `bindings/vala`, `docs/specification`, `docs/reference` — https://github.com/ibus/ibus (contents via GitHub API).
- **Real Rust IBus engines exist** (existence proof, GitHub repository search API `q=ibus+engine+rust`): `Mindful/eei`, `fodydev/ibus-afrim`, `manhavn/ibus-telex`, `my7bropx/SmartType`, `marixdev/vnkey`, …
  - `eei` language stats: **Rust 42,988 / C 5,573 / CMake** — README: "If you are set up to **compile both C and Rust**, installation should be as simple as…" — https://github.com/Mindful/eei
  - `ibus-afrim` language stats: **Rust 15,930 / C 5,072 / CMake**; README credits: "We extracted the minimal IBus project **in rust** from their work [eei]" — https://github.com/fodydev/ibus-afrim
  → The observed pattern is: **Rust logic + a thin C shim against libibus (or its D-Bus protocol) built via CMake**, *not* a pure-Rust/`gir`-generated binding.
- **Is a Rust IBus engine realistic? Yes** — that is a *verified* statement (two+ shipped examples above). Whether the *pure GI route* (generating Rust bindings from `IBus-1.0.gir` with the gtk-rs `gir` generator) works cleanly is **UNVERIFIED** (no primary source checked; no spike). The C-shim route is verified.

### 4.2 Fcitx5 — C++17 addons (plus a limited Lua option); no official Rust path

- Official developer tutorial: "this tutorial assumes you are using Linux or FreeBSD for development and have basic knowledge about Command-line, **C++ and CMake**"; addons are shared libraries (`add_library(quwei SHARED quwei.cpp)`, linked to `Fcitx5::Core`), implementing `fcitx::InputMethodEngineV2`; "**Right now Lua is also supported, but only a small set of API is supported**." — https://fcitx-im.org/wiki/Develop_an_simple_input_method (official fcitx wiki, linked from the project README)
- Project README: platform support "X11/Wayland"; engines are separate packages; also notes Fcitx 5 ports exist for **Mac, iOS, Android** — https://raw.githubusercontent.com/fcitx/fcitx5/master/README.md
- There is **no GObject introspection** for Fcitx5 (it is a C++ framework; the tutorial's only scripting surface is the limited Lua module). A Rust core would be consumed by a Fcitx5 addon via **C++ FFI** — the natural tool is `cxx` ("safe interop between Rust and C++ … FFI bridge operates at zero or negligible overhead, i.e. no copying, no serialization, no memory allocation, no runtime checks") — https://cxx.rs/
- **UNVERIFIED:** no official or surveyed example of a Rust-implemented Fcitx5 engine was found; treat "Rust core + C++ fcitx5 shim via cxx" as plausible-but-unproven (spike item).

### 4.3 Windows/macOS IME futures (context, lightly verified)

- Not investigated in depth this round: TSF (Windows) and macOS Input Method are **UNVERIFIED** language-wise. Both are COM/Obj-C-heavy ecosystems, which is an argument *for* keeping the core in a language with cheap C ABI exports (Rust `cdylib`/`staticlib` — kanata already builds `crate-type = ["rlib", "staticlib"]` — https://raw.githubusercontent.com/jtroo/kanata/main/Cargo.toml).

---

## Q5 — Future mobile FFI (Rust core → Kotlin/Swift)

From the official UniFFI user guide (Mozilla):

- "UniFFI is a tool that automatically generates foreign-language bindings targeting Rust libraries … consolidating business logic in a single Rust library while targeting multiple platforms." **"UniFFI comes with full support for Kotlin, Swift and Python"** (Ruby also ships; third-party bindings exist). — https://mozilla.github.io/uniffi-rs/latest/
- Explicit caveat: "**this tool will not help you ship a Rust library to these platforms**, but it will help you avoid writing bindings code by hand." (Linking/packaging is on you.) — same page
- **Kotlin/Android specifics:** configuration options include `android` ("Used to toggle on Android specific optimizations") and `android_cleaner` ("Use the `android.system.SystemCleaner` … **Fallback in both instances is the one shipped with JNA**") → **UniFFI's Kotlin bindings use JNA** to reach the native library; Android is an anticipated target. — https://mozilla.github.io/uniffi-rs/latest/kotlin/configuration.html
  - **UNVERIFIED:** JNA call-overhead/per-keystroke latency on Android, and whether a Kotlin/JNI (hand-rolled or generated) path would be preferable — spike if/when Android ships.
- **Swift/iOS specifics:** "UniFFI ships with **production-quality support** for generating Swift bindings"; generated artifacts are "C header files declaring the FFI structs/functions", "A modulemap", and "A Swift source file" → i.e., a plain **C ABI** usable from Xcode (guide has dedicated *Compiling a Swift module* and *Integrating with Xcode* pages). Swift 6 conformance is "partial" (Sendable tracking linked to an open issue). — https://mozilla.github.io/uniffi-rs/latest/swift/overview.html
- Alternative/complement for C++-side consumers (e.g., Fcitx5 addon, future TSF): `cxx` — https://cxx.rs/ (quote above).
- **JNA vs JNI:** for Kotlin the *officially documented* UniFFI route is JNA (above); a hand-written JNI surface is possible but is manual work — **UNVERIFIED** (Android developer JNI docs were not retrieved).

---

## Q6 — Runtime, distribution, cross-compilation, signing

### 6.1 No-runtime / binary-size facts (verified where possible)

| Language | Runtime shipping | Verified size datapoint | Source |
|---|---|---|---|
| **Rust** | None (native static-ish binary; no GC runtime) | kanata v1.12.0 published release archives: **linux-binaries-x64.zip 2.24 MB**, macos-arm64 **2.37 MB**, macos-x64 **2.38 MB**, windows-x64 **8.48 MB**, windows-arm64 **3.61 MB** (zip archive sizes as published) — kanata also sets `opt-level = "z"`, `lto = "fat"`, `panic = "abort"`, `codegen-units = 1` | `https://api.github.com/repos/jtroo/kanata/releases/latest`; https://raw.githubusercontent.com/jtroo/kanata/main/Cargo.toml |
| **C / C++** | None | keyd is packaged across distros as a small C daemon (no size figure published in README) | https://raw.githubusercontent.com/rvaiya/keyd/master/README.md |
| **Go** | Go runtime baked in (statically linked by default) | Official FAQ: hello-world ≈ **"a couple of megabytes"** vs **≈750 kB** for statically-linked C; `-ldflags=-w` strips DWARF to shrink | https://go.dev/doc/faq |
| **C# / .NET** | Framework-dependent: needs .NET runtime. Native AOT: self-contained but "Apps include required runtime libraries … increasing their size" | No numeric figure in official docs — **UNVERIFIED** | https://learn.microsoft.com/en-us/dotnet/core/deploying/native-aot/ |
| **TypeScript / Node** | Node.js runtime must be present or bundled | Not researched — **UNVERIFIED** | — |
| **Python** | Interpreter must be embedded/linked (`pythonX.Y-config --ldflags --embed`) or shipped | Not researched for packaging tools — **UNVERIFIED** | https://docs.python.org/3/extending/embedding.html |

### 6.2 Cross-compilation

- **Rust:** official rustup book: "To compile to other platforms you must install other target platforms. This is done with the `rustup target add` command… Note that `rustup target add` only installs the Rust standard library … There are typically other tools necessary to cross-compile, particularly a **linker**." — https://rust-lang.github.io/rustup/cross-compilation.html
- **Go:** easy *without* cgo; "cgo is disabled by default when cross-compiling … you must specify a C cross-compiler" — https://pkg.go.dev/cmd/cgo → our macOS path (CoreFoundation/CGEventTap) realistically forces cgo, weakening cross-compilation. *(Windows hook calls alone could be done without cgo via `syscall`, UNVERIFIED.)*
- **.NET Native AOT:** docs list **per-OS prerequisite toolchains** (Windows: VS C++ workload; Linux distros: clang + zlib; macOS: Xcode CLT) and state binaries "target a specific runtime environment, such as Linux x64 or Windows x64". Cross-*OS* publishing (e.g., Linux → Windows) is **not documented** — **UNVERIFIED** (likely unsupported/awkward).
- **C/C++:** per-target toolchains/linkers required (general knowledge; no single primary doc fetched — *(judgment)*).
- **Python/Node:** packaging complexity for native daemons not researched — **UNVERIFIED**.

### 6.3 Code signing (language-agnostic, but it hits *us* because we ship executables)

- **macOS (Apple, official):** "Beginning in macOS 10.15, all software built after June 1, 2019, and **distributed with Developer ID must be notarized** to run." Requirements: valid code signatures on all executables, a **Developer ID** certificate, **Hardened Runtime**, secure timestamp, no `get-task-allow` entitlement; results are stapled as a ticket Gatekeeper checks at first run. Notarization works from `notarytool`/Notary API (scriptable CI). — https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution (content via `https://developer.apple.com/tutorials/data/documentation/security/notarizing-macos-software-before-distribution.json`)
  - Language-neutral: applies equally to a Rust/C++/Go/Python binary. Rust and C++ emit plain Mach-O binaries that sign with `codesign` — *(judgment; no language-specific signing doc exists either way)*.
- **Windows (Microsoft, official):** SmartScreen evaluates **publisher reputation (signed?) and file-hash reputation**; "When a file is not signed, SmartScreen reputation must build for each new version of your files, starting with zero reputation"; signed-but-new binaries still warn "until its hash or publisher certificate accumulates sufficient evidence"; EV certs "no longer bypass SmartScreen"; recommended path: Microsoft Store (never warns) or **Artifact Signing** ("Starts at $9.99/month", CI-friendly); on Windows 11, **Smart App Control "will block execution of unsigned files unless the file has a positive reputation"**. — https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation (related official page located via MS docs search: https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options — *content not independently retrieved*, UNVERIFIED beyond title)
- **Linux:** no signing gate for daemons; the gate is **device-node permissions** (uinput/input groups + udev rule, above — https://raw.githubusercontent.com/jtroo/kanata/main/docs/setup-linux.md).
- *(Judgment)* The signing burden is identical for all six languages; what differs is that interpreted options (Python/Node) also require shipping and signing *their* runtime components inside the payload, and macOS notarization scans the whole bundle.

---

## Q7 — Development speed vs robustness for a solo developer *(judgment, informed by the evidence above)*

- **Rust:** Highest up-front cost (ownership, `unsafe` FFI blocks, borrow-checker on callback plumbing). Robustness payoff is real for a *per-keystroke global daemon*: no GC pauses in the hot path, memory-safety without a GC, `Drop`-based unhook/cleanup (kanata's `KeyboardHook` implements exactly that), one language for core + three daemons + (via UniFFI) mobile + (via cxx/C shim) IME shims. Mitigation: kanata + kbremap are effectively *reference implementations* of the three interception paths (permissively licensed: kanata is LGPL-3.0-only — note the license! kanata's repo states `license = "LGPL-3.0-only"`; **reusing its code verbatim would impose LGPL obligations** — check before copying; kbremap's license was not checked — UNVERIFIED). — https://raw.githubusercontent.com/jtroo/kanata/main/Cargo.toml
- **C++:** Fastest path to *all* IME targets (Fcitx5 addon, TSF, Obj-C++ on macOS), zero-runtime, mature. Slowest safe development; memory-safety risk in exactly the kind of event-loop code we write; mobile still needs FFI (or rewrite). No verified cross-platform interception library in one language surveyed.
- **C# / .NET:** By far the fastest *on Windows* (P/Invoke is documented and ergonomic, GC caveat is documented and manageable). But Linux/macOS daemons still need native glue (P/Invoke to CoreFoundation/evdev), runtime/AOT trade-offs for distribution, and mobile reuse is weak (Native AOT Android: "Experimental, no built-in Java interop" per https://learn.microsoft.com/en-us/dotnet/core/deploying/native-aot/). Good if Windows-only; incomplete for our matrix.
- **Go:** Fast to write, simple concurrency; but: no first-party hook bindings (manual syscalls), cgo forced on macOS (GC⇄C pointer rules, cross-compile disabled by default), and weakest story for IME shims/mobile FFI of the compiled options. *(FFI to Kotlin/Swift via cgo export is possible but UNVERIFIED and unconventional.)*
- **TypeScript / Node:** Fast iteration for *logic*, but the actual interception must be C/C++ addons anyway → you maintain two stacks plus a runtime; weakest latency/robustness profile for a keystroke daemon; no verified example surveyed. UNVERIFIED overall feasibility beyond addon mechanics.
- **Python:** Fastest prototyping of the *rules* (and perfectly fine for tests/tools), but as the daemon/core it forces embedding/shipping an interpreter, and we found **no primary-source example** of a production system-wide keyboard daemon in Python. Unsuitable for the core; optionally fine as a config/tooling layer (as keyd does).

---

## Comparison table

Legend: ✅ verified feasible (primary source) · 🟡 feasible with caveats/manual glue · 🔴 weak/infeasible for our purposes · ⚠ UNVERIFIED

| Criterion | **Rust** | **TypeScript/Node** | **C++** | **C#/.NET** | **Go** | **Python** |
|---|---|---|---|---|---|---|
| **Windows `WH_KEYBOARD_LL` hook** | ✅ official `windows-sys` exposes `SetWindowsHookExW`; kanata production loop (hook → filter `LLKHF_INJECTED` → `SendInput`) | 🟡 needs a C/C++ Node-API addon (Node-API is C-based) ⚠ no verified Node hook example | ✅ native API | ✅ P/Invoke documented; GC-delegate pitfall documented by MS | 🟡 no hook API in `x/sys/windows`; manual syscall + `NewCallback` ⚠ untried | 🔴 no verified daemon example; runtime to embed ⚠ |
| **macOS CGEventTap** | ✅ `core-graphics` 0.25 exposes `CGEventTap*`; kanata production use; Apple's tapCreate docs define permission/run-loop model | 🟡 same native-addon requirement ⚠ | ✅ (C API direct) ⚠ untested here | 🟡 P/Invoke to CoreFoundation works in principle ⚠ | 🟡 possible via cgo (CFRunLoop complexity ⚠) | 🟡 pyobjc exists ⚠ but runtime/latency 🔴 *(judgment)* |
| **Linux evdev grab + uinput (Wayland+X11)** | ✅ `evdev` crate `Device::grab`/`uinput::VirtualDevice`; kanata + evsieve production | 🟡 needs native bindings ⚠ | ✅ (keyd proves C) | ✅ (P/Invoke ioctls) ⚠ untested | 🟡 possible via syscalls/CGo ⚠ | 🟡 `python-evdev` exists (evsieve README) but daemon packaging 🔴 *(judgment)* |
| **IME-engine path** | ✅ IBus: real Rust engines exist (eei, ibus-afrim: Rust+C shim); Fcitx5: 🟡 C++ shim via `cxx` ⚠ unproven | 🔴 same as above + runtime | ✅ Fcitx5 native (official tutorial is C++), IBus native (C/Vala), TSF native | 🟡 IBus 🟡 (GI usable from managed? ⚠), Fcitx5 🔴 C++ ABI | 🔴 cgo both sides ⚠ | 🟡 IBus has official Python/PyGObject bindings ✅; Fcitx5 limited Lua only 🔴 *(per official tutorial)* |
| **Future mobile FFI (Android Kotlin / iOS Swift)** | ✅ UniFFI "full support for Kotlin, Swift"; Kotlin uses JNA; Swift via C header+modulemap; cxx as C++ alternative | 🔴 not applicable (different runtime on mobile) | 🟡 manual JNI/bridging ⚠ | 🔴 Native AOT Android "no built-in Java interop" (MS doc) | 🔴 cgo-export FFI ⚠ unconventional | 🔴 no documented path ⚠ |
| **Distribution (no runtime, size, cross-build)** | ✅ no runtime; kanata archives 2.2–8.5 MB (verified); `rustup target add` cross story documented | 🔴 ships/bundles Node runtime ⚠ size unverified | ✅ no runtime; per-target toolchains *(judgment)* | 🟡 runtime or Native AOT (bigger, per-OS toolchains, AOT limits) | 🟡 static but Go runtime ≈ "couple of MB" hello-world (FAQ); cgo breaks cross-build | 🔴 must embed/ship interpreter (embedding doc) |
| **Code signing implications** | neutral (macOS notarization + Windows SmartScreen apply to all executables — verified for both) | neutral (adds runtime payload) | neutral | neutral | neutral | neutral (adds runtime payload) |
| **Dev speed for solo dev** | 🟡 slower start, best robustness + one-language reuse *(judgment)* | 🟡 fast logic, two stacks *(judgment)* | 🔴 slowest safe *(judgment)* | ✅ fastest on Windows, 🟡 cross-platform *(judgment)* | 🟡 fast but FFI friction *(judgment)* | ✅ fastest prototype, 🔴 as shipped daemon *(judgment)* |

---

## Final recommendation

**Primary recommendation: Rust for the shared core *and* for the three desktop daemons.**

Reasoning (evidence-linked):

1. **It is the only candidate where every currently-needed platform path is *verified* end-to-end:** official `windows-sys` exposes `SetWindowsHookExW` (docs.rs verification) with kanata demonstrating the full swallow-echo loop including the `LLKHF_INJECTED` recursion guard; `core-graphics` exposes `CGEventTap` with kanata driving it in production under Apple's documented permission model; the `evdev` crate exposes `Device::grab` (kernel `EVIOCGRAB`) plus `uinput::VirtualDevice`, and the kernel docs confirm evdev/uinput are display-server-agnostic (Wayland and X11 and VT).
2. **The future paths line up behind Rust too:** IBus engines in Rust are a *shipped reality* (eei, ibus-afrim — Rust + thin C shim); Fcitx5 needs a C++ addon, for which `cxx` provides verified zero-overhead Rust⇄C++ interop; mobile needs Kotlin/Swift bindings, for which Mozilla documents UniFFI "full support" (JNA for Kotlin incl. Android options, C-header/modulemap Swift for Xcode); the core can already be built as a `staticlib` (kanata does).
3. **Distribution is the best-in-class combination:** no runtime, small verified binaries (kanata archives ≈2.2 MB Linux / ≈2.4 MB macOS / 3.6–8.5 MB Windows zips), documented cross-compilation via `rustup target add`, and signing/notarization/SmartScreen requirements that are language-neutral and unaffected by choosing Rust.
4. **Solo-developer robustness:** one language across core + daemons + mobile FFI shrinks context-switching; `Drop`-based resource cleanup maps naturally onto hook/token lifecycles; there are mature, closely-matching open-source projects to learn from (kanata, kbremap, evsieve) — with the caveat that **kanata is LGPL-3.0-only**, so treat it as a *reference for techniques*, not code to copy without license review.

**Top alternative: C++.** If the IME endgame (Fcitx5 addon, future Windows TSF, Objective-C++ on macOS) is judged more important than memory-safety and mobile-FFI ergonomics, C++ is the language every desktop IME ecosystem natively speaks (Fcitx5's official tutorial is C++17 + CMake; IBus accepts C; TSF is COM/C++), with zero-runtime distribution. The costs: slowest safe development for a solo dev, no memory safety in a global event-loop daemon, and you'd still hand-write JNI/Obj-C bridges for mobile. **Runner-up for a Windows-first cut: C#/.NET** — fastest to a working `WH_KEYBOARD_LL` converter (documented P/Invoke), but its Linux/macOS/mobile stories all require additional native layers, so it only wins if scope shrinks to Windows.

---

## Open questions / spike list

1. **Windows — hook lifecycle under load:** implement a prototype LL hook on a dedicated pumping thread, verify the `LowLevelHooksTimeout` silent-removal behavior (can we detect it? watchdog via `GetMessage` liveness?), and measure callback budget < 1000 ms worst case. Also confirm `hMod = NULL` install from an EXE for `WH_KEYBOARD_LL` (docs ambiguity vs kanata's practice).
2. **Windows — elevated targets:** reproduce the UIPI `SendInput` silent failure into an *admin* window; evaluate `uiAccess` (manifest + signed + secure path) vs running elevated vs accepting "won't convert into elevated apps". (**UNVERIFIED** mechanics — Microsoft uiAccess docs not retrieved this round.)
3. **Windows — keystroke echo parity:** decide swallow+re-`SendInput` of individual keys vs `VkKeyScan`/Unicode `VK_PACKET` output (kanata has `send_uc` via `VK_PACKET` — inspect its behavior with non-US layouts, since our conversion emits ö/ğ/ş/ç).
4. **macOS — TCC from a CLI binary:** whether a bare (non-bundled) executable can obtain the Accessibility/"assistive devices" grant; if not, ship a tiny signed+notarized `.app` wrapper (notarization requirements verified above). (**UNVERIFIED**.)
5. **macOS — output strategy:** test `CGEvent.post` at `AnnotatedSession` vs `HID` from an unprivileged process (kanata posts to both; privilege requirements **UNVERIFIED**), and whether the Karabiner DriverKit route (as kanata uses) is ever necessary; also test Secure Input contexts (password fields) where taps are suppressed (**UNVERIFIED**).
6. **Linux — permissions & quirks:** validate uinput/input groups + udev rule (kanata's documented recipe), the grab/ungrab/grab workaround kanata needs for at least one Lenovo model, and the libinput disable-while-typing quirk keyd documents for virtual devices.
7. **IME — Rust IBus engine:** spike the eei/ibus-afrim pattern (Rust + small C shim via CMake) vs generating bindings from `IBus-1.0.gir` (GI route **UNVERIFIED**); spike a Fcitx5 addon in C++ calling the Rust core through `cxx` (**UNVERIFIED**, no known example found).
8. **Mobile — UniFFI smoke test:** generate Kotlin + Swift bindings for a toy rules engine, measure JNA call overhead per keystroke on an Android emulator (**UNVERIFIED**), and confirm the "UniFFI will not help you ship" packaging work (Gradle `externalNativeBuild`, Xcode static link) is acceptable — or decide mobile uses *shared JSON rules* instead of FFI (the project's fallback plan).
9. **Licensing hygiene:** kbremap's license (source of kanata's `llhook.rs`) not checked — **UNVERIFIED**; kanata itself is LGPL-3.0-only (Cargo.toml verified). Decide clean-room vs copy-with-attribution before reusing any hook code.
10. **Windows future TSF / macOS future Input Method:** language constraints not researched this round (**UNVERIFIED**) — revisit before committing, though a C-ABI Rust core keeps both doors open.

---

### Appendix: primary sources consulted (grouped)

**Microsoft:** `SetWindowsHookExW` https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowshookexw · `LowLevelKeyboardProc` https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc · `KBDLLHOOKSTRUCT` https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-kbdllhookstruct · `SendInput` https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput · P/Invoke https://learn.microsoft.com/en-us/dotnet/standard/native-interop/pinvoke · Native AOT https://learn.microsoft.com/en-us/dotnet/core/deploying/native-aot/ · SmartScreen reputation https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation · docs search API https://learn.microsoft.com/api/search?search=SmartScreen%20code%20signing

**Apple:** `CGEvent/tapCreate` https://developer.apple.com/documentation/coregraphics/cgevent/tapcreate(tap:place:options:eventsofinterest:callback:userinfo:) (data: `…/tutorials/data/documentation/coregraphics/cgevent/tapcreate(tap:place:options:eventsofinterest:callback:userinfo:).json`) · Quartz Event Services index https://developer.apple.com/documentation/coregraphics/quartz-event-services (data endpoint) · Notarization https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution (data endpoint)

**Linux:** kernel input docs https://www.kernel.org/doc/html/latest/input/input.html · uinput https://www.kernel.org/doc/html/latest/input/uinput.html · UAPI `input.h` (EVIOCGRAB) https://raw.githubusercontent.com/torvalds/linux/master/include/uapi/linux/input.h

**Crates/packages:** windows-sys https://docs.rs/windows-sys/latest/windows_sys/Win32/UI/WindowsAndMessaging/ · windows (stub→canonical) https://docs.rs/windows/latest/windows/ · windows-rs https://github.com/microsoft/windows-rs · core-graphics https://docs.rs/core-graphics/latest/core_graphics/ (+ `/event/index.html`) · evdev https://docs.rs/evdev/latest/evdev/struct.Device.html · objc2 https://github.com/madsmtm/objc2 · cxx https://cxx.rs/ · UniFFI https://mozilla.github.io/uniffi-rs/latest/ (+ `/kotlin/configuration.html`, `/swift/overview.html`) · Go `x/sys/windows` https://pkg.go.dev/golang.org/x/sys/windows · cgo https://pkg.go.dev/cmd/cgo · Go FAQ https://go.dev/doc/faq · rustup cross-compilation https://rust-lang.github.io/rustup/cross-compilation.html · Node-API wrapper https://github.com/nodejs/node-addon-api (+ https://nodejs.org/api/n-api.html) · Python embedding https://docs.python.org/3/extending/embedding.html

**Projects:** kanata (Cargo.toml, `src/oskbd/windows/llhook.rs`, `src/oskbd/linux.rs`, `src/oskbd/macos.rs`, `docs/setup-linux.md`, releases API) under https://github.com/jtroo/kanata · kbremap https://github.com/timokroeger/kbremap · keyd https://github.com/rvaiya/keyd · evsieve https://github.com/KarsMulder/evsieve · Interception https://github.com/oblitum/Interception · IBus https://github.com/ibus/ibus (meson.build) · eei https://github.com/Mindful/eei · ibus-afrim https://github.com/fodydev/ibus-afrim · Fcitx5 https://github.com/fcitx/fcitx5 + official tutorial https://fcitx-im.org/wiki/Develop_an_simple_input_method
