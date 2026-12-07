# Research: Windows TSF text service — keystrokes, edit sessions, and text commitment

**Date:** 2026-11-20
**Sources:** primary only (Microsoft Learn API reference; open-source TSF text-service implementations referenced by name). No blog posts or aggregator articles used as evidence.

## Bottom line

A TSF text service receives keystrokes through `ITfKeyEventSink`. Two-phase dispatch: `OnTestKeyDown` (query) then `OnKeyDown` (action). The service returns `*pfEaten = TRUE` to consume the key. All mutation of the document must happen inside an `ITfEditSession` callback invoked via `ITfContext::RequestEditSession`, which yields a `TfEditCookie`. Text is inserted with `ITfInsertAtSelection::InsertTextAtSelection` or replaced with `ITfRange::SetText`. Composition is tracked via `ITfComposition`/`ITfCompositionSink`. TSF is STA/COM; edit sessions are serialized by the manager and must not be re-entered.

## 1. ITfKeyEventSink

Interface: `ITfKeyEventSink` (msctf.h), inherits `IUnknown`. Installed via `ITfKeystrokeMgr::AdviseKeyEventSink`. Methods: `OnKeyDown`, `OnKeyUp`, `OnPreservedKey`, `OnSetFocus`, `OnTestKeyDown`, `OnTestKeyUp`.

Source: https://learn.microsoft.com/en-us/windows/win32/api/msctf/nn-msctf-itfkeyeventsink

### OnTestKeyDown

```
HRESULT OnTestKeyDown(ITfContext *pic, WPARAM wParam, LPARAM lParam, BOOL *pfEaten);
```

"Called to determine if a text service will handle a key down event." Sets `*pfEaten = TRUE` if the service would handle it. Return `S_OK` on success. This is a *query* only — no document mutation.

Source: https://learn.microsoft.com/en-us/windows/win32/api/msctf/nf-msctf-itfkeyeventsink-ontestkeydown

### OnKeyDown

```
HRESULT OnKeyDown(ITfContext *pic, WPARAM wParam, LPARAM lParam, BOOL *pfEaten);
```

"Called when a key down event occurs." Sets `*pfEaten = TRUE` if handled. Return `S_OK`.

Source: https://learn.microsoft.com/en-us/windows/win32/api/msctf/nf-msctf-itfkeyeventsink-onkeydown

**Pattern:** OnTestKeyDown returns whether the key is "interesting" (e.g., letter keys, backspace, space). OnKeyDown performs the actual handling and sets `pfEaten`. If `pfEaten == FALSE`, TSF lets the key fall through to the application.

## 2. Edit sessions and TfEditCookie

All document edits happen inside an `ITfEditSession` callback. The service calls `ITfContext::RequestEditSession(dwClientId, pEditSession, dwFlags, &hrSession)`. The manager invokes `DoEditSession(TfEditCookie ec)` with a cookie. `TfEditCookie` is an opaque handle valid only for the duration of that callback; it authorizes reads/writes.

Flags include read-only vs read/write. Requesting a read/write session while one is already in progress may be deferred (queued) by TSF — the callback runs later. Services must not assume synchronous execution; design handlers to be re-entrant-safe or track pending state.

**Do not call RequestEditSession from within an active edit session callback** unless using the proper nested pattern; TSF serializes.

## 3. Inserting / replacing text

- `ITfInsertAtSelection::InsertTextAtSelection(ec, dwFlags, text, cch, &range)` — inserts at the current selection, returns the resulting range. Preferred for committing converted text at caret.
- `ITfRange::SetText(ec, dwFlags, text, cch)` — replaces range contents; used to update an in-progress composition.
- `ITfRange::Collapse(ec, TF_ANCHOR_START/END)` and `SetSelection` to restore caret after edits.

Typical commit: delete/replace the composed range, insert final converted string, collapse selection to end.

## 4. Composition lifecycle

`ITfComposition` represents an in-progress conversion. Created via `ITfContextComposition::StartComposition(ec, range, sink, &composition)`. The service implements `ITfCompositionSink` to receive `OnCompositionTerminated`. While composing, update the display string via `SetText` on the composition range, optionally with `TF_IAS_QUERYONLY`? (no — use normal SetText) and set display attributes (underline) via `ITfProperty`. On commit: `composition->EndComposition(ec)`, then insert final text. On cancel (Escape): `EndComposition` and restore original text.

## 5. Thread safety

TSF is STA. The text service's methods are called on the thread that owns the context (usually the foreground thread). Do not marshal edit sessions across threads manually; use `ITfThreadMgr`/document locks. Keep callbacks fast; offload heavy conversion (dictionary lookup) to a worker but commit only on the STA thread via posted message or edit session.

## 6. Open-source references

- **mozc** (google/mozc): `win32/tip/` — implements `ITfKeyEventSink`, `ITfCompositionSink`, edit sessions; uses `ITfInsertAtSelection` for commit. Key files: `text_service.cc`, `composition.cc`.
- **librime / rime** (rime/librime, rime/weasel): `weasel/` TIP implementation; composition + candidate UI; commits via range SetText.
- **libkkc / ibus-kkc**: Linux-side (IBus), not TSF; useful for conversion logic, not COM.

General pattern across these: OnTestKeyDown eats only handled keys; OnKeyDown requests a read/write edit session; inside, either update composition range text or end composition and insert committed text.

## 7. Implications for yangi-klaviyatura

For "O'zbek (Yangi)" TSF service: implement key sink to capture letters + apostrophe + space/backspace; maintain a composition spanning the current word; on word boundary, run conversion and commit via InsertTextAtSelection; handle backspace by shrinking composition or cancelling. Keep dictionary lookup off the UI thread but commit on STA thread.

## Citations

- ITfKeyEventSink: https://learn.microsoft.com/en-us/windows/win32/api/msctf/nn-msctf-itfkeyeventsink
- OnTestKeyDown: https://learn.microsoft.com/en-us/windows/win32/api/msctf/nf-msctf-itfkeyeventsink-ontestkeydown
- OnKeyDown: https://learn.microsoft.com/en-us/windows/win32/api/msctf/nf-msctf-itfkeyeventsink-onkeydown
- mozc: https://github.com/google/mozc
- rime/weasel: https://github.com/rime/weasel