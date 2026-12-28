# Research: Expo Exact as a foundation for the Uzbek keyboard

**Checked:** 2026-12-11  
**Exact snapshot:** [`expo/exact` commit `4e3b386ea77cc218a23a72868976080c3d522984`](https://github.com/expo/exact/commit/4e3b386ea77cc218a23a72868976080c3d522984)

## Bottom line

**Exact is not a substitute for this project's Windows TSF text service or its system-wide keyboard path.** Exact is an app framework: it can render and run an Uzbek conversion app, and its Rust data seam could potentially reuse this project's conversion crates. Its Windows IME support handles composition in text fields belonging to an Exact app; it does not make that app a Windows input method available to other applications or register an `O'zbek (Yangi)` profile. Keep the TSF implementation as the OS integration. Consider Exact only for a separately justified companion app, preview, or prototype.

## What Exact is, and platform status

Exact describes itself as an all-platform app framework. Apps declare UI in Contract and use TypeScript or Rust for data logic; native hosts run that app UI, while web builds use the browser DOM. This is a way to build an application, not a keyboard-layout or input-method framework. ([Exact README: overview and architecture](https://github.com/expo/exact/blob/4e3b386ea77cc218a23a72868976080c3d522984/README.md#how-it-works))

In the checked snapshot, Exact lists web, iOS, macOS, Linux, and Android as working (with Android Material 3 work ongoing), and labels Windows **Early**. Its Windows section describes building and driving apps on Windows 11 x64. These are Exact app-host support claims, not claims that it can install a system keyboard. ([Exact README: platforms and Windows status](https://github.com/expo/exact/blob/4e3b386ea77cc218a23a72868976080c3d522984/README.md#platforms), [Early: Windows](https://github.com/expo/exact/blob/4e3b386ea77cc218a23a72868976080c3d522984/README.md#early-windows))

Exact also says it is pre-1.0, changes daily, has no packaged release, and offers no API stability or backwards-compatibility guarantee. That makes it a volatile production dependency, especially for this project's Windows-focused delivery. ([Exact README: pre-1.0 status](https://github.com/expo/exact/blob/4e3b386ea77cc218a23a72868976080c3d522984/README.md))

## Input handling: app IME is not a system text service

Exact's Windows host has an `ime.rs` module. It handles Windows IME `Enabled`, `Preedit`, `Commit`, and `Disabled` events, and associates composition with the focused input target in the Exact presenter. The associated HWND is the Exact app's own window. This supports text composition *inside that app*; it is not a global key-event interception or a TSF text-service implementation. ([Exact Windows IME source](https://github.com/expo/exact/blob/4e3b386ea77cc218a23a72868976080c3d522984/host/windows/src/ime.rs); [Windows host source tree](https://github.com/expo/exact/tree/4e3b386ea77cc218a23a72868976080c3d522984/host/windows/src))

Windows documents TSF text services as COM implementations activated by the TSF manager; keyboard events are delivered through `ITfKeyEventSink`, and language profiles are managed through `ITfInputProcessorProfiles`. Those are the OS-facing pieces needed for an input service that participates in Windows text input and language-profile selection. ([Microsoft TSF overview](https://learn.microsoft.com/en-us/windows/win32/tsf/text-services-framework), [`ITfTextInputProcessor`](https://learn.microsoft.com/en-us/windows/win32/api/msctf/nn-msctf-itftextinputprocessor), [`ITfKeyEventSink`](https://learn.microsoft.com/en-us/windows/win32/api/msctf/nn-msctf-itfkeyeventsink), [`ITfInputProcessorProfiles`](https://learn.microsoft.com/en-us/windows/win32/api/msctf/nn-msctf-itfinputprocessorprofiles))

The public Exact README, Windows host documentation, and Windows host source inspected for this report describe app-window IME handling, not a documented seam for implementing/registering a Windows TSF service. This is a conclusion about the checked public snapshot; it does not rule out undocumented or future extension points.

## Fit with this repository

This project already separates its Rust conversion logic from OS integration: the workspace has `core` and `engine` crates, and the engine is built as both an `rlib` and `staticlib`. The Windows TSF shell is C++ and calls the Rust engine. The architecture decision keeps the daemon as a fallback while adding a native TSF service for Windows' language-picker UX. ([workspace `Cargo.toml`](../../Cargo.toml), [`crates/engine/Cargo.toml`](../../crates/engine/Cargo.toml), [ADR-0009](../adr/0009-ship-tsf-text-service.md))

That division maps cleanly to the actual OS boundary: Rust owns conversion; Windows TSF owns receiving keys and editing the focused document. Exact's Rust data-module path could be used to build a standalone conversion/settings/demo app around shared Rust logic, with an adapter at Exact's data seam. It would only process the app's own fields unless it independently used an OS input-service integration; Exact's app UI does not replace the TSF shell. ([Exact README: Rust data modules and native hosts](https://github.com/expo/exact/blob/4e3b386ea77cc218a23a72868976080c3d522984/README.md#how-it-works))

## Realistic options

| Option | Assessment |
|---|---|
| Replace the TSF shell with an Exact Windows app | **Not suitable** for the requested `Win+Space`/system-wide keyboard behavior. It would be a foreground app with its own text fields, not a registered text service. |
| Keep TSF and use Exact for a companion app | **Technically plausible, but optional.** A separate app could explain the alphabet, preview conversions, or expose settings; reuse of the Rust engine would need an Exact-compatible adapter. This adds a second app and adopts a pre-1.0 framework with early Windows support. |
| Prototype conversion inside an Exact input field | **Useful only for UI or conversion-flow experiments.** It can test app-local behavior, but cannot validate TSF lifecycle, compatibility with other applications, profile installation, or system-wide typing. |
| Keep the current native approach | **Best fit for the keyboard itself.** Continue using the Rust core/engine behind the Windows TSF integration; Exact is not needed to solve this OS integration problem. |

## Caveats

The repository's docs disagree about TSF maturity: the root README and Windows install guide describe a working/released TSF keyboard, while [`native/tsf/README.md`](../../native/tsf/README.md) and comments in [`native/tsf/CMakeLists.txt`](../../native/tsf/CMakeLists.txt) still describe an ABI smoke build. The checked-in [`tsf_text_service.cpp`](../../native/tsf/tsf_text_service.cpp) does implement TSF COM interfaces and profile registration, but this research did not run Windows installation or cross-application typing tests. Treat that discrepancy as a separate release-readiness question, not as evidence that Exact supplies the missing behavior.

Exact's platform maturity, release model, and API stability can change. Claims above about those properties and Windows support are dated to the pinned upstream commit, checked 2026-12-11.
