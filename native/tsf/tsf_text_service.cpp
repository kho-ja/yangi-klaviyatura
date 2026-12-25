#include <windows.h>
#include <msctf.h>
#include <strsafe.h>
#include <cstdint>
#include <string>
#include <vector>

#include "yangi_klaviyatura_engine.h"

#ifdef YK_ENGLISH_PROBE
#include "english_ids.h"
static const wchar_t* kServiceName = L"Yangi Klaviyatura B (Zen)";
static const wchar_t* kProfileDesc = L"Yangi Klaviyatura B (Zen)";
#else
// {A1B2C3D4-E5F6-7890-ABCD-EF1234567890}
static const CLSID CLSID_YangiKlaviyaturaTSF =
    {0xa1b2c3d4, 0xe5f6, 0x7890, {0xab, 0xcd, 0xef, 0x12, 0x34, 0x56, 0x78, 0x90}};
static const wchar_t* kClsidString = L"{A1B2C3D4-E5F6-7890-ABCD-EF1234567890}";

// {B2C3D4E5-F6A7-8901-BCDE-F12345678901}
static const GUID GUID_PROFILE_YangiKlaviyatura =
    {0xb2c3d4e5, 0xf6a7, 0x8901, {0xbc, 0xde, 0xf1, 0x23, 0x45, 0x67, 0x89, 0x01}};

static const LANGID kProfileLanguage = 0x0443;
static const wchar_t* kServiceName = L"Yangi O'zbek Klaviaturasi (TSF)";
static const wchar_t* kProfileDesc = L"O'zbek (Yangi)";

#endif
#pragma comment(linker, "/EXPORT:DllGetClassObject")
#pragma comment(linker, "/EXPORT:DllCanUnloadNow")
#pragma comment(linker, "/EXPORT:DllRegisterServer")
#pragma comment(linker, "/EXPORT:DllUnregisterServer")

static HMODULE g_hModule = nullptr;
static LONG g_cRef = 0;

static bool FileExistsW(const std::wstring& path) {
    const DWORD attrs = GetFileAttributesW(path.c_str());
    return attrs != INVALID_FILE_ATTRIBUTES && !(attrs & FILE_ATTRIBUTE_DIRECTORY);
}

static std::wstring FindDataDir() {
    wchar_t dllPath[MAX_PATH] = {};
    if (GetModuleFileNameW(g_hModule, dllPath, MAX_PATH) == 0) {
        return {};
    }
    std::wstring dir(dllPath);
    const std::size_t slash = dir.find_last_of(L"\\/");
    if (slash == std::wstring::npos) return {};
    dir.resize(slash);

    // 1. Check `<dll_dir>\data\model.bin` first.
    {
        const std::wstring candidate = dir + L"\\data";
        if (FileExistsW(candidate + L"\\model.bin")) return candidate;
    }

    // 2. Walk up to 5 parent directories for dev layout (`target\release\data` or `data`).
    std::wstring cur = dir;
    for (int depth = 0; depth < 5; ++depth) {
        const std::wstring relData = cur + L"\\target\\release\\data";
        if (FileExistsW(relData + L"\\model.bin")) return relData;
        const std::wstring directData = cur + L"\\data";
        if (FileExistsW(directData + L"\\model.bin")) return directData;

        const std::size_t p = cur.find_last_of(L"\\/");
        if (p == std::wstring::npos) break;
        cur.resize(p);
    }
    return {};
}

static void EnsureEngineDataInitialized() {
    const std::wstring dataDir = FindDataDir();
    if (!dataDir.empty()) {
        static_assert(sizeof(wchar_t) == sizeof(std::uint16_t), "Windows wchar_t must be UTF-16");
        yangi_engine_init_data_dir(
            reinterpret_cast<const std::uint16_t*>(dataDir.data()),
            dataDir.size());
    }
}

#ifdef YK_ENGLISH_PROBE
#include "candidate_panel.h"
#endif

static bool IsWordChar(wchar_t ch) {
    return yangi_engine_is_word_char(static_cast<std::uint16_t>(ch)) != 0;
}

using EngineUtf16Fn = std::size_t (*)(const std::uint16_t*, std::size_t, std::uint16_t*, std::size_t);

static std::wstring CallEngineUtf16(EngineUtf16Fn fn, const std::wstring& input) {
    if (input.empty()) return {};
    static_assert(sizeof(wchar_t) == sizeof(std::uint16_t), "Windows wchar_t must be UTF-16");
    const std::size_t needed = fn(
        reinterpret_cast<const std::uint16_t*>(input.data()),
        input.size(),
        nullptr,
        0);
    if (needed == 0) return {};
    std::wstring output(needed, L'\0');
    const std::size_t written = fn(
        reinterpret_cast<const std::uint16_t*>(input.data()),
        input.size(),
        reinterpret_cast<std::uint16_t*>(&output[0]),
        output.size());
    output.resize(written);
    return output;
}

static std::wstring ConvertLive(const std::wstring& raw) {
    return CallEngineUtf16(yangi_engine_convert_live_utf16, raw);
}

static std::wstring PreviewWord(const std::wstring& raw) {
    return CallEngineUtf16(yangi_engine_preview_word_utf16, raw);
}

static std::wstring CommitWord(const std::wstring& raw) {
    return CallEngineUtf16(yangi_engine_commit_word_utf16, raw);
}

static bool HasModifierKeyDown() {
    return (GetKeyState(VK_CONTROL) & 0x8000) ||
           (GetKeyState(VK_MENU) & 0x8000) ||
           (GetKeyState(VK_LWIN) & 0x8000) ||
           (GetKeyState(VK_RWIN) & 0x8000);
}

static bool TranslateKeyToChar(WPARAM wParam, LPARAM lParam, wchar_t* outChar) {
    if (HasModifierKeyDown()) return false;
    BYTE keyState[256] = {};
    if (!GetKeyboardState(keyState)) return false;
    const UINT scanCode = static_cast<UINT>((lParam >> 16) & 0xFF);
    wchar_t buf[4] = {};
    // Bit 2 (0x4) preserves dead-key state on Windows 10 1607+.
    const int res = ToUnicodeEx(
        static_cast<UINT>(wParam),
        scanCode,
        keyState,
        buf,
        4,
        0x4,
        GetKeyboardLayout(0));
    if (res == 1 && buf[0] >= 0x20) {
        *outChar = buf[0];
        return true;
    }
    return false;
}

class YangiTextService;

enum class EditAction {
    UpdateWord,     // Start composition if needed and set composition text
    CommitAndEnd,   // Replace composition text with final text and end composition
    CancelAndEnd,   // End composition leaving existing text as-is
    UndoTrailing,   // Delete 1 trailing boundary char before caret (step 1 of undo)
    UndoRevertWord, // Verify text before caret matches updated word, then revert to original
};

struct UndoRecord {
    std::wstring original;
    std::wstring updated;
    bool hasTrailing = false;
    bool fresh = false;
};

class YangiEditSession : public ITfEditSession {
public:
    YangiEditSession(YangiTextService* service, ITfContext* ctx, EditAction action, std::wstring text)
        : m_service(service), m_ctx(ctx), m_action(action), m_text(std::move(text)), m_ref(1) {
        m_ctx->AddRef();
    }
    ~YangiEditSession();

    STDMETHODIMP QueryInterface(REFIID riid, void** ppv) override {
        if (!ppv) return E_INVALIDARG;
        if (IsEqualIID(riid, IID_IUnknown) || IsEqualIID(riid, IID_ITfEditSession)) {
            *ppv = static_cast<ITfEditSession*>(this);
            AddRef();
            return S_OK;
        }
        *ppv = nullptr;
        return E_NOINTERFACE;
    }
    STDMETHODIMP_(ULONG) AddRef() override { return InterlockedIncrement(&m_ref); }
    STDMETHODIMP_(ULONG) Release() override {
        ULONG r = InterlockedDecrement(&m_ref);
        if (r == 0) delete this;
        return r;
    }

    STDMETHODIMP DoEditSession(TfEditCookie ec) override;

private:
    YangiTextService* m_service;
    ITfContext* m_ctx;
    EditAction m_action;
    std::wstring m_text;
    LONG m_ref;
};

class YangiTextService
    : public ITfTextInputProcessorEx,
      public ITfKeyEventSink,
      public ITfCompositionSink {
public:
    YangiTextService()
        : m_ref(1),
          m_tid(TF_CLIENTID_NULL),
          m_threadMgr(nullptr),
          m_composition(nullptr) {
        InterlockedIncrement(&g_cRef);
    }

    ~YangiTextService() {
        ClearCompositionState();
        InterlockedDecrement(&g_cRef);
    }

    // IUnknown
    STDMETHODIMP QueryInterface(REFIID riid, void** ppv) override {
        if (!ppv) return E_INVALIDARG;
        if (IsEqualIID(riid, IID_IUnknown) ||
            IsEqualIID(riid, IID_ITfTextInputProcessor) ||
            IsEqualIID(riid, IID_ITfTextInputProcessorEx)) {
            *ppv = static_cast<ITfTextInputProcessorEx*>(this);
            AddRef();
            return S_OK;
        }
        if (IsEqualIID(riid, IID_ITfKeyEventSink)) {
            *ppv = static_cast<ITfKeyEventSink*>(this);
            AddRef();
            return S_OK;
        }
        if (IsEqualIID(riid, IID_ITfCompositionSink)) {
            *ppv = static_cast<ITfCompositionSink*>(this);
            AddRef();
            return S_OK;
        }
        *ppv = nullptr;
        return E_NOINTERFACE;
    }
    STDMETHODIMP_(ULONG) AddRef() override { return InterlockedIncrement(&m_ref); }
    STDMETHODIMP_(ULONG) Release() override {
        ULONG r = InterlockedDecrement(&m_ref);
        if (r == 0) delete this;
        return r;
    }

    // ITfTextInputProcessor / ITfTextInputProcessorEx
    STDMETHODIMP Activate(ITfThreadMgr* pThreadMgr, TfClientId tid) override {
        return ActivateEx(pThreadMgr, tid, 0);
    }

    STDMETHODIMP ActivateEx(ITfThreadMgr* pThreadMgr, TfClientId tid, DWORD /*dwFlags*/) override {
        if (!pThreadMgr) return E_INVALIDARG;
#ifdef YK_ENGLISH_PROBE
        wchar_t host[MAX_PATH]{};
        if(!GetModuleFileNameW(nullptr,host,MAX_PATH)) return S_OK;
        auto base=wcsrchr(host,L'\\');
        if(!base || (_wcsicmp(base+1,L"zen.exe") && _wcsicmp(base+1,L"yk_host_test.exe"))) return S_OK;
#endif
        m_threadMgr = pThreadMgr;
        m_threadMgr->AddRef();
        m_tid = tid;

        // Lazily load model + lexicon once per process on a background thread.
        EnsureEngineDataInitialized();

        ITfKeystrokeMgr* ksm = nullptr;
        if (SUCCEEDED(pThreadMgr->QueryInterface(IID_ITfKeystrokeMgr, (void**)&ksm))) {
            ksm->AdviseKeyEventSink(tid, static_cast<ITfKeyEventSink*>(this), TRUE);
            ksm->Release();
        }
        return S_OK;
    }

    STDMETHODIMP Deactivate() override {
        ClearCompositionState();
        yangi_engine_reset_context();
        if (m_threadMgr) {
            ITfKeystrokeMgr* ksm = nullptr;
            if (SUCCEEDED(m_threadMgr->QueryInterface(IID_ITfKeystrokeMgr, (void**)&ksm))) {
                ksm->UnadviseKeyEventSink(m_tid);
                ksm->Release();
            }
            m_threadMgr->Release();
            m_threadMgr = nullptr;
        }
        m_tid = TF_CLIENTID_NULL;
        return S_OK;
    }

    // ITfCompositionSink
    STDMETHODIMP OnCompositionTerminated(TfEditCookie /*ecWrite*/, ITfComposition* pComposition) override {
        if (!pComposition || pComposition == m_composition) {
            ClearCompositionState();
            yangi_engine_reset_context();
        }
        return S_OK;
    }

    // ITfKeyEventSink
    STDMETHODIMP OnTestKeyDown(ITfContext* pic, WPARAM wParam, LPARAM lParam, BOOL* pfEaten) override {
        if (!pfEaten) return E_INVALIDARG;
        *pfEaten = FALSE;
        if (HasModifierKeyDown()) return S_OK;
#ifdef YK_ENGLISH_PROBE
        if (m_composition && panel.handles(pic,wParam)) { *pfEaten=TRUE; return S_OK; }
#endif

        if (!m_rawWord.empty()) {
            if (wParam == VK_BACK || wParam == VK_ESCAPE) {
                *pfEaten = TRUE;
                return S_OK;
            }
            if (wParam == VK_RETURN) {
                // Only eat Enter if committing the word actually changes its spelling.
                if (PreviewWord(m_rawWord) != ConvertLive(m_rawWord)) {
                    *pfEaten = TRUE;
                }
                return S_OK;
            }
            wchar_t ch = 0;
            if (TranslateKeyToChar(wParam, lParam, &ch)) {
                *pfEaten = TRUE;
            }
            return S_OK;
        }

        if (wParam == VK_BACK && m_lastUndo.fresh) {
            *pfEaten = TRUE;
            return S_OK;
        }

        wchar_t ch = 0;
        if (TranslateKeyToChar(wParam, lParam, &ch) && IsWordChar(ch)) {
            *pfEaten = TRUE;
        }
        return S_OK;
    }

    STDMETHODIMP OnKeyDown(ITfContext* pic, WPARAM wParam, LPARAM lParam, BOOL* pfEaten) override {
        if (!pfEaten) return E_INVALIDARG;
        *pfEaten = FALSE;
        if (!pic || HasModifierKeyDown()) {
            m_lastUndo.fresh = false;
            return S_OK;
        }

#ifdef YK_ENGLISH_PROBE
        if (m_composition && panel.handles(pic,wParam)) {
            *pfEaten=TRUE;
            if(wParam!=VK_TAB) panel.move(wParam);
            else {
                auto word=panel.choice();
                panel.close();
                m_rawWord.clear();
                m_lastUndo.fresh=false;
                RequestAction(pic,EditAction::CommitAndEnd,word+L" ");
            }
            return S_OK;
        }
        panel.close();
#endif
        if (!m_rawWord.empty()) {
            m_lastUndo.fresh = false;
            if (wParam == VK_BACK) {
                *pfEaten = TRUE;
                m_rawWord.pop_back();
                if (m_rawWord.empty()) {
                    RequestAction(pic, EditAction::CommitAndEnd, L"");
                } else {
                    RequestAction(pic, EditAction::UpdateWord, ConvertLive(m_rawWord));
                }
                return S_OK;
            }
            if (wParam == VK_ESCAPE) {
                *pfEaten = TRUE;
                m_rawWord.clear();
                yangi_engine_reset_context();
                RequestAction(pic, EditAction::CancelAndEnd, L"");
                return S_OK;
            }
            if (wParam == VK_RETURN) {
                const std::wstring live = ConvertLive(m_rawWord);
                if (PreviewWord(m_rawWord) != live) {
                    *pfEaten = TRUE;
                    std::wstring committed = CommitWord(m_rawWord);
                    m_rawWord.clear();
                    if (committed != live) {
                        m_lastUndo = {live, committed, false, true};
                    }
                    yangi_engine_reset_context();
                    RequestAction(pic, EditAction::CommitAndEnd, std::move(committed));
                }
                return S_OK;
            }
            wchar_t ch = 0;
            if (TranslateKeyToChar(wParam, lParam, &ch)) {
                *pfEaten = TRUE;
                if (IsWordChar(ch)) {
                    m_rawWord.push_back(ch);
                    RequestAction(pic, EditAction::UpdateWord, ConvertLive(m_rawWord));
                } else {
                    const std::wstring live = ConvertLive(m_rawWord);
                    std::wstring committed = CommitWord(m_rawWord);
                    m_rawWord.clear();
                    if (committed != live) {
                        m_lastUndo = {live, committed, true, true};
                    }
                    committed.push_back(ch);
                    if (ch == L'.' || ch == L'!' || ch == L'?') {
                        yangi_engine_reset_context();
                    }
                    RequestAction(pic, EditAction::CommitAndEnd, std::move(committed));
                }
                return S_OK;
            }
            return S_OK;
        }

        if (wParam == VK_BACK && m_lastUndo.fresh) {
            *pfEaten = TRUE;
            if (m_lastUndo.hasTrailing) {
                m_lastUndo.hasTrailing = false;
                RequestAction(pic, EditAction::UndoTrailing, L"");
            } else {
                m_lastUndo.fresh = false;
                RequestAction(pic, EditAction::UndoRevertWord, L"");
            }
            return S_OK;
        }

        m_lastUndo.fresh = false;
        wchar_t ch = 0;
        if (TranslateKeyToChar(wParam, lParam, &ch) && IsWordChar(ch)) {
            *pfEaten = TRUE;
            m_rawWord.assign(1, ch);
            RequestAction(pic, EditAction::UpdateWord, ConvertLive(m_rawWord));
        }
        return S_OK;
    }

    STDMETHODIMP OnTestKeyUp(ITfContext*, WPARAM, LPARAM, BOOL* pfEaten) override {
        if (pfEaten) *pfEaten = FALSE;
        return S_OK;
    }

    STDMETHODIMP OnKeyUp(ITfContext*, WPARAM, LPARAM, BOOL* pfEaten) override {
        if (pfEaten) *pfEaten = FALSE;
        return S_OK;
    }

    STDMETHODIMP OnSetFocus(BOOL fForeground) override {
        if (!fForeground) {
            ClearCompositionState();
            yangi_engine_reset_context();
        }
        return S_OK;
    }

    STDMETHODIMP OnPreservedKey(ITfContext*, const GUID&, BOOL* pfEaten) override {
        if (pfEaten) *pfEaten = FALSE;
        return S_OK;
    }

    void ExecuteEditAction(ITfContext* ctx, TfEditCookie ec, EditAction action, const std::wstring& text) {
        switch (action) {
            case EditAction::UpdateWord:
                if (m_composition) {
                    UpdateCompositionText(ctx, ec, text);
                } else {
                    StartCompositionWithText(ctx, ec, text);
                }
#ifdef YK_ENGLISH_PROBE
                if (!m_rawWord.empty() && ConvertLive(m_rawWord)==text)
                    panel.update(ctx,ec,m_composition,text);
#endif
                break;

            case EditAction::CommitAndEnd:
                if (m_composition) {
                    ReplaceCompositionAndEnd(ctx, ec, text);
                } else if (!text.empty()) {
                    InsertTextDirectly(ctx, ec, text);
                }
                break;

            case EditAction::CancelAndEnd:
                if (m_composition) {
                    EndCompositionAtCaret(ctx, ec);
                }
                break;

            case EditAction::UndoTrailing:
                DeleteCharsBeforeCaret(ctx, ec, 1);
                break;

            case EditAction::UndoRevertWord:
                RevertWordBeforeCaret(ctx, ec);
                break;
        }
    }

private:
#ifdef YK_ENGLISH_PROBE
    CandidatePanel panel;
#endif
    void ClearCompositionState() {
#ifdef YK_ENGLISH_PROBE
        panel.close();
#endif
        if (m_composition) {
            m_composition->Release();
            m_composition = nullptr;
        }
        m_rawWord.clear();
        m_lastUndo.fresh = false;
    }

    void RequestAction(ITfContext* pic, EditAction action, std::wstring text) {
        AddRef();
        YangiEditSession* es = new YangiEditSession(this, pic, action, std::move(text));
        HRESULT hrSession = S_OK;
        pic->RequestEditSession(m_tid, es, TF_ES_ASYNCDONTCARE | TF_ES_READWRITE, &hrSession);
        es->Release();
    }

    static void MoveSelectionToRangeEnd(ITfContext* ctx, TfEditCookie ec, ITfRange* range) {
        if (!range) return;
        range->Collapse(ec, TF_ANCHOR_END);
        TF_SELECTION sel = {};
        sel.range = range;
        sel.style.ase = TF_AE_NONE;
        sel.style.fInterimChar = FALSE;
        ctx->SetSelection(ec, 1, &sel);
    }

    void InsertTextDirectly(ITfContext* ctx, TfEditCookie ec, const std::wstring& text) {
        ITfInsertAtSelection* ias = nullptr;
        if (SUCCEEDED(ctx->QueryInterface(IID_ITfInsertAtSelection, (void**)&ias)) && ias) {
            ITfRange* range = nullptr;
            if (SUCCEEDED(ias->InsertTextAtSelection(ec, 0, text.c_str(), static_cast<LONG>(text.size()), &range)) && range) {
                MoveSelectionToRangeEnd(ctx, ec, range);
                range->Release();
            }
            ias->Release();
        }
    }

    void StartCompositionWithText(ITfContext* ctx, TfEditCookie ec, const std::wstring& text) {
        ITfInsertAtSelection* ias = nullptr;
        ITfContextComposition* cc = nullptr;
        if (FAILED(ctx->QueryInterface(IID_ITfInsertAtSelection, (void**)&ias)) || !ias) {
            return;
        }
        if (FAILED(ctx->QueryInterface(IID_ITfContextComposition, (void**)&cc)) || !cc) {
            ias->Release();
            return;
        }

        ITfRange* insertRange = nullptr;
        if (SUCCEEDED(ias->InsertTextAtSelection(ec, TF_IAS_QUERYONLY, nullptr, 0, &insertRange)) && insertRange) {
            ITfComposition* comp = nullptr;
            if (SUCCEEDED(cc->StartComposition(ec, insertRange, static_cast<ITfCompositionSink*>(this), &comp)) && comp) {
                insertRange->SetText(ec, 0, text.c_str(), static_cast<LONG>(text.size()));
                MoveSelectionToRangeEnd(ctx, ec, insertRange);
                m_composition = comp;
            } else {
                insertRange->SetText(ec, 0, text.c_str(), static_cast<LONG>(text.size()));
                MoveSelectionToRangeEnd(ctx, ec, insertRange);
                m_rawWord.clear();
            }
            insertRange->Release();
        }

        cc->Release();
        ias->Release();
    }

    void UpdateCompositionText(ITfContext* ctx, TfEditCookie ec, const std::wstring& text) {
        ITfRange* range = nullptr;
        if (SUCCEEDED(m_composition->GetRange(&range)) && range) {
            range->SetText(ec, 0, text.c_str(), static_cast<LONG>(text.size()));
            MoveSelectionToRangeEnd(ctx, ec, range);
            range->Release();
        }
    }

    void ReplaceCompositionAndEnd(ITfContext* ctx, TfEditCookie ec, const std::wstring& text) {
        ITfComposition* comp = m_composition;
        m_composition = nullptr;

        ITfRange* range = nullptr;
        if (SUCCEEDED(comp->GetRange(&range)) && range) {
            range->SetText(ec, 0, text.c_str(), static_cast<LONG>(text.size()));
            MoveSelectionToRangeEnd(ctx, ec, range);
            range->Release();
        }
        comp->EndComposition(ec);
        comp->Release();
    }

    void EndCompositionAtCaret(ITfContext* ctx, TfEditCookie ec) {
        ITfComposition* comp = m_composition;
        m_composition = nullptr;

        ITfRange* range = nullptr;
        if (SUCCEEDED(comp->GetRange(&range)) && range) {
            MoveSelectionToRangeEnd(ctx, ec, range);
            range->Release();
        }
        comp->EndComposition(ec);
        comp->Release();
    }

    void DeleteCharsBeforeCaret(ITfContext* ctx, TfEditCookie ec, LONG count) {
        TF_SELECTION sel = {};
        ULONG fetched = 0;
        if (FAILED(ctx->GetSelection(ec, TF_DEFAULT_SELECTION, 1, &sel, &fetched)) || fetched == 0 || !sel.range) {
            return;
        }
        BOOL isEmpty = FALSE;
        if (SUCCEEDED(sel.range->IsEmpty(ec, &isEmpty)) && isEmpty) {
            LONG shifted = 0;
            sel.range->ShiftStart(ec, -count, &shifted, nullptr);
            if (shifted < 0) {
                sel.range->SetText(ec, 0, L"", 0);
                MoveSelectionToRangeEnd(ctx, ec, sel.range);
            }
        } else {
            sel.range->SetText(ec, 0, L"", 0);
            MoveSelectionToRangeEnd(ctx, ec, sel.range);
        }
        sel.range->Release();
    }

    void RevertWordBeforeCaret(ITfContext* ctx, TfEditCookie ec) {
        if (m_lastUndo.updated.empty()) {
            DeleteCharsBeforeCaret(ctx, ec, 1);
            return;
        }
        TF_SELECTION sel = {};
        ULONG fetched = 0;
        if (FAILED(ctx->GetSelection(ec, TF_DEFAULT_SELECTION, 1, &sel, &fetched)) || fetched == 0 || !sel.range) {
            return;
        }
        BOOL isEmpty = FALSE;
        if (SUCCEEDED(sel.range->IsEmpty(ec, &isEmpty)) && isEmpty) {
            const LONG targetLen = static_cast<LONG>(m_lastUndo.updated.size());
            LONG shifted = 0;
            sel.range->ShiftStart(ec, -targetLen, &shifted, nullptr);
            if (shifted == -targetLen) {
                std::wstring actual(static_cast<std::size_t>(targetLen), L'\0');
                ULONG got = 0;
                if (SUCCEEDED(sel.range->GetText(ec, 0, &actual[0], static_cast<ULONG>(targetLen), &got)) &&
                    got == static_cast<ULONG>(targetLen) &&
                    actual == m_lastUndo.updated) {
                    sel.range->SetText(
                        ec, 0, m_lastUndo.original.c_str(), static_cast<LONG>(m_lastUndo.original.size()));
                    MoveSelectionToRangeEnd(ctx, ec, sel.range);
                    sel.range->Release();
                    return;
                }
            }
        }
        sel.range->Release();
        // Caret moved away from the converted word — fall back to normal single-char backspace.
        DeleteCharsBeforeCaret(ctx, ec, 1);
    }

    LONG m_ref;
    TfClientId m_tid;
    ITfThreadMgr* m_threadMgr;
    ITfComposition* m_composition;
    std::wstring m_rawWord;
    UndoRecord m_lastUndo;
};

YangiEditSession::~YangiEditSession() {
    m_ctx->Release();
    m_service->Release();
}

STDMETHODIMP YangiEditSession::DoEditSession(TfEditCookie ec) {
    m_service->ExecuteEditAction(m_ctx, ec, m_action, m_text);
    return S_OK;
}

class YangiClassFactory : public IClassFactory {
public:
    YangiClassFactory() : m_ref(1) {}
    STDMETHODIMP QueryInterface(REFIID riid, void** ppv) override {
        if (!ppv) return E_INVALIDARG;
        if (IsEqualIID(riid, IID_IUnknown) || IsEqualIID(riid, IID_IClassFactory)) {
            *ppv = static_cast<IClassFactory*>(this);
            AddRef();
            return S_OK;
        }
        *ppv = nullptr;
        return E_NOINTERFACE;
    }
    STDMETHODIMP_(ULONG) AddRef() override { return InterlockedIncrement(&m_ref); }
    STDMETHODIMP_(ULONG) Release() override {
        ULONG r = InterlockedDecrement(&m_ref);
        if (r == 0) delete this;
        return r;
    }
    STDMETHODIMP CreateInstance(IUnknown* pUnkOuter, REFIID riid, void** ppv) override {
        if (pUnkOuter) return CLASS_E_NOAGGREGATION;
        YangiTextService* svc = new YangiTextService();
        HRESULT hr = svc->QueryInterface(riid, ppv);
        svc->Release();
        return hr;
    }
    STDMETHODIMP LockServer(BOOL fLock) override {
        if (fLock) InterlockedIncrement(&g_cRef);
        else InterlockedDecrement(&g_cRef);
        return S_OK;
    }

private:
    LONG m_ref;
};

static const GUID kSupportCategories[] = {
    GUID_TFCAT_TIP_KEYBOARD,
#ifndef YK_ENGLISH_PROBE
    GUID_TFCAT_TIPCAP_SECUREMODE,
#endif
    GUID_TFCAT_TIPCAP_UIELEMENTENABLED,
    GUID_TFCAT_TIPCAP_INPUTMODECOMPARTMENT,
    GUID_TFCAT_TIPCAP_COMLESS,
    GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT,
    GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT,
};

static HRESULT RegisterComServer() {
    wchar_t legacyPath[128];
    StringCchPrintfW(legacyPath, 128, L"CLSID\\%s", kClsidString);
    RegDeleteTreeW(HKEY_CURRENT_USER, legacyPath);

    wchar_t clsidKeyPath[128];
    StringCchPrintfW(clsidKeyPath, 128, L"SOFTWARE\\Classes\\CLSID\\%s", kClsidString);

    HKEY hKey = nullptr;
    LONG err = RegCreateKeyExW(
        HKEY_LOCAL_MACHINE, clsidKeyPath, 0, nullptr, 0, KEY_WRITE, nullptr, &hKey, nullptr);
    if (err != ERROR_SUCCESS) return HRESULT_FROM_WIN32(err);
    RegSetValueExW(
        hKey, nullptr, 0, REG_SZ,
        reinterpret_cast<const BYTE*>(kServiceName),
        static_cast<DWORD>((wcslen(kServiceName) + 1) * sizeof(wchar_t)));
    RegCloseKey(hKey);

    wchar_t inprocKeyPath[160];
    StringCchPrintfW(inprocKeyPath, 160, L"%s\\InprocServer32", clsidKeyPath);
    err = RegCreateKeyExW(
        HKEY_LOCAL_MACHINE, inprocKeyPath, 0, nullptr, 0, KEY_WRITE, nullptr, &hKey, nullptr);
    if (err != ERROR_SUCCESS) return HRESULT_FROM_WIN32(err);

    wchar_t dllPath[MAX_PATH] = {};
    if (GetModuleFileNameW(g_hModule, dllPath, MAX_PATH) == 0) {
        RegCloseKey(hKey);
        return HRESULT_FROM_WIN32(GetLastError());
    }
    RegSetValueExW(
        hKey, nullptr, 0, REG_SZ,
        reinterpret_cast<const BYTE*>(dllPath),
        static_cast<DWORD>((wcslen(dllPath) + 1) * sizeof(wchar_t)));

    const wchar_t* threading = L"Apartment";
    RegSetValueExW(
        hKey, L"ThreadingModel", 0, REG_SZ,
        reinterpret_cast<const BYTE*>(threading),
        static_cast<DWORD>((wcslen(threading) + 1) * sizeof(wchar_t)));
    RegCloseKey(hKey);
    return S_OK;
}

static void UnregisterComServer() {
    wchar_t legacyPath[128];
    StringCchPrintfW(legacyPath, 128, L"CLSID\\%s", kClsidString);
    RegDeleteTreeW(HKEY_CURRENT_USER, legacyPath);

    wchar_t clsidKeyPath[128];
    StringCchPrintfW(clsidKeyPath, 128, L"SOFTWARE\\Classes\\CLSID\\%s", kClsidString);
    RegDeleteTreeW(HKEY_LOCAL_MACHINE, clsidKeyPath);
}

extern "C" BOOL APIENTRY DllMain(HMODULE hModule, DWORD reason, LPVOID /*reserved*/) {
    if (reason == DLL_PROCESS_ATTACH) {
        g_hModule = hModule;
        DisableThreadLibraryCalls(hModule);
    }
    return TRUE;
}

extern "C" HRESULT __stdcall DllGetClassObject(REFCLSID rclsid, REFIID riid, LPVOID* ppv) {
    if (!IsEqualCLSID(rclsid, CLSID_YangiKlaviyaturaTSF)) return CLASS_E_CLASSNOTAVAILABLE;
    YangiClassFactory* cf = new YangiClassFactory();
    HRESULT hr = cf->QueryInterface(riid, ppv);
    cf->Release();
    return hr;
}

extern "C" HRESULT __stdcall DllCanUnloadNow() {
    return (g_cRef == 0) ? S_OK : S_FALSE;
}

extern "C" __declspec(dllexport) HRESULT __stdcall DllRegisterServer() {
    HRESULT hr = RegisterComServer();
    if (FAILED(hr)) return hr;

    const HRESULT hrCoInit = CoInitializeEx(nullptr, COINIT_APARTMENTTHREADED);
    const BOOL coInit = (hrCoInit == S_OK || hrCoInit == S_FALSE);

    ITfInputProcessorProfileMgr* profileMgr = nullptr;
    hr = CoCreateInstance(
        CLSID_TF_InputProcessorProfiles,
        nullptr,
        CLSCTX_INPROC_SERVER,
        IID_ITfInputProcessorProfileMgr,
        reinterpret_cast<void**>(&profileMgr));
    if (SUCCEEDED(hr) && profileMgr) {
        hr = profileMgr->RegisterProfile(
            CLSID_YangiKlaviyaturaTSF,
            kProfileLanguage,
            GUID_PROFILE_YangiKlaviyatura,
            kProfileDesc,
            static_cast<ULONG>(wcslen(kProfileDesc)),
            L"",
            0,
            0,
            nullptr,
            0,
            TRUE,
            0);
        profileMgr->Release();
    }

    if (SUCCEEDED(hr)) {
        ITfCategoryMgr* catMgr = nullptr;
        hr = CoCreateInstance(
            CLSID_TF_CategoryMgr,
            nullptr,
            CLSCTX_INPROC_SERVER,
            IID_ITfCategoryMgr,
            reinterpret_cast<void**>(&catMgr));
        if (SUCCEEDED(hr) && catMgr) {
            for (const GUID& cat : kSupportCategories) {
                HRESULT hrCat = catMgr->RegisterCategory(CLSID_YangiKlaviyaturaTSF, cat, CLSID_YangiKlaviyaturaTSF);
                if (FAILED(hrCat)) {
                    hr = hrCat;
                    break;
                }
            }
            catMgr->Release();
        }
    }

    if (coInit) CoUninitialize();
    return hr;
}

extern "C" __declspec(dllexport) HRESULT __stdcall DllUnregisterServer() {
    const HRESULT hrCoInit = CoInitializeEx(nullptr, COINIT_APARTMENTTHREADED);
    const BOOL coInit = (hrCoInit == S_OK || hrCoInit == S_FALSE);

    ITfCategoryMgr* catMgr = nullptr;
    if (SUCCEEDED(CoCreateInstance(
            CLSID_TF_CategoryMgr,
            nullptr,
            CLSCTX_INPROC_SERVER,
            IID_ITfCategoryMgr,
            reinterpret_cast<void**>(&catMgr))) && catMgr) {
        for (const GUID& cat : kSupportCategories) {
            catMgr->UnregisterCategory(CLSID_YangiKlaviyaturaTSF, cat, CLSID_YangiKlaviyaturaTSF);
        }
        catMgr->Release();
    }

    ITfInputProcessorProfileMgr* profileMgr = nullptr;
    if (SUCCEEDED(CoCreateInstance(
            CLSID_TF_InputProcessorProfiles,
            nullptr,
            CLSCTX_INPROC_SERVER,
            IID_ITfInputProcessorProfileMgr,
            reinterpret_cast<void**>(&profileMgr))) && profileMgr) {
        profileMgr->UnregisterProfile(
            CLSID_YangiKlaviyaturaTSF,
            kProfileLanguage,
            GUID_PROFILE_YangiKlaviyatura,
            0);
        profileMgr->Release();
    }

    ITfInputProcessorProfiles* profiles = nullptr;
    if (SUCCEEDED(CoCreateInstance(
            CLSID_TF_InputProcessorProfiles,
            nullptr,
            CLSCTX_INPROC_SERVER,
            IID_ITfInputProcessorProfiles,
            reinterpret_cast<void**>(&profiles))) && profiles) {
        profiles->Unregister(CLSID_YangiKlaviyaturaTSF);
        profiles->Release();
    }

    if (coInit) CoUninitialize();
    UnregisterComServer();
    return S_OK;
}
