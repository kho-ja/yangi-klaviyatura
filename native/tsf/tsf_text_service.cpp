#include <windows.h>
#include <msctf.h>
#include <strsafe.h>
#include <cstdint>
#include <string>
#include <vector>

#include "yangi_klaviyatura_core.h"

// {A1B2C3D4-E5F6-7890-ABCD-EF1234567890}
static const CLSID CLSID_YangiKlaviyaturaTSF =
    {0xa1b2c3d4, 0xe5f6, 0x7890, {0xab, 0xcd, 0xef, 0x12, 0x34, 0x56, 0x78, 0x90}};
static const wchar_t* kClsidString = L"{A1B2C3D4-E5F6-7890-ABCD-EF1234567890}";

// {B2C3D4E5-F6A7-8901-BCDE-F12345678901}
static const GUID GUID_PROFILE_YangiKlaviyatura =
    {0xb2c3d4e5, 0xf6a7, 0x8901, {0xbc, 0xde, 0xf1, 0x23, 0x45, 0x67, 0x89, 0x01}};

static const LANGID LANGID_UZBEK = 0x0443;
static const wchar_t* kServiceName = L"Yangi O'zbek Klaviaturasi (TSF)";
static const wchar_t* kProfileDesc = L"O'zbek (Yangi)";

#pragma comment(linker, "/EXPORT:DllGetClassObject")
#pragma comment(linker, "/EXPORT:DllCanUnloadNow")
#pragma comment(linker, "/EXPORT:DllRegisterServer")
#pragma comment(linker, "/EXPORT:DllUnregisterServer")

static HMODULE g_hModule = nullptr;
static LONG g_cRef = 0;

static bool IsPendingTriggerChar(wchar_t ch) {
    return ch == L'o' || ch == L'O' || ch == L'g' || ch == L'G';
}

static std::wstring ConvertWithRustCore(const std::wstring& input) {
    if (input.empty()) return {};
    static_assert(sizeof(wchar_t) == sizeof(std::uint16_t), "Windows wchar_t must be UTF-16");
    const std::size_t needed = yangi_klaviyatura_core_process_utf16(
        reinterpret_cast<const std::uint16_t*>(input.data()),
        input.size(),
        nullptr,
        0);
    if (needed == 0) return {};
    std::wstring output(needed, L'\0');
    const std::size_t written = yangi_klaviyatura_core_process_utf16(
        reinterpret_cast<const std::uint16_t*>(input.data()),
        input.size(),
        reinterpret_cast<std::uint16_t*>(&output[0]),
        output.size());
    output.resize(written);
    return output;
}

static bool TranslateKeyToChar(WPARAM wParam, LPARAM lParam, wchar_t* outChar) {
    if ((GetKeyState(VK_CONTROL) & 0x8000) ||
        (GetKeyState(VK_MENU) & 0x8000) ||
        (GetKeyState(VK_LWIN) & 0x8000) ||
        (GetKeyState(VK_RWIN) & 0x8000)) {
        return false;
    }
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
    StartPending,      // Start composition with a new trigger char (o/O/g/G)
    CommitAndReplace,  // Replace composition text with converted text and end composition
    CommitAndStartNew, // End current composition as-is and start a new one with next trigger char
    BackspacePending,  // Clear composition text and end composition
    CancelPending,     // End composition leaving existing text as-is
};

class YangiEditSession : public ITfEditSession {
public:
    YangiEditSession(YangiTextService* service, ITfContext* ctx, EditAction action, wchar_t ch, std::wstring text)
        : m_service(service), m_ctx(ctx), m_action(action), m_char(ch), m_text(std::move(text)), m_ref(1) {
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
    wchar_t m_char;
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
          m_composition(nullptr),
          m_pendingChar(0) {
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
        m_threadMgr = pThreadMgr;
        m_threadMgr->AddRef();
        m_tid = tid;

        ITfKeystrokeMgr* ksm = nullptr;
        if (SUCCEEDED(pThreadMgr->QueryInterface(IID_ITfKeystrokeMgr, (void**)&ksm))) {
            ksm->AdviseKeyEventSink(tid, static_cast<ITfKeyEventSink*>(this), TRUE);
            ksm->Release();
        }
        return S_OK;
    }

    STDMETHODIMP Deactivate() override {
        ClearCompositionState();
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
        }
        return S_OK;
    }

    // ITfKeyEventSink
    STDMETHODIMP OnTestKeyDown(ITfContext* /*pic*/, WPARAM wParam, LPARAM lParam, BOOL* pfEaten) override {
        if (!pfEaten) return E_INVALIDARG;
        *pfEaten = FALSE;

        if (HasPendingComposition()) {
            if (wParam == VK_BACK || wParam == VK_ESCAPE) {
                *pfEaten = TRUE;
                return S_OK;
            }
            wchar_t ch = 0;
            if (TranslateKeyToChar(wParam, lParam, &ch)) {
                *pfEaten = TRUE;
            }
            return S_OK;
        }

        wchar_t ch = 0;
        if (TranslateKeyToChar(wParam, lParam, &ch) && IsPendingTriggerChar(ch)) {
            *pfEaten = TRUE;
        }
        return S_OK;
    }

    STDMETHODIMP OnKeyDown(ITfContext* pic, WPARAM wParam, LPARAM lParam, BOOL* pfEaten) override {
        if (!pfEaten) return E_INVALIDARG;
        *pfEaten = FALSE;
        if (!pic) return S_OK;

        if (HasPendingComposition()) {
            if (wParam == VK_BACK) {
                *pfEaten = TRUE;
                RequestAction(pic, EditAction::BackspacePending, 0, L"");
                return S_OK;
            }
            if (wParam == VK_ESCAPE) {
                *pfEaten = TRUE;
                RequestAction(pic, EditAction::CancelPending, 0, L"");
                return S_OK;
            }
            wchar_t ch = 0;
            if (TranslateKeyToChar(wParam, lParam, &ch)) {
                *pfEaten = TRUE;
                if (IsPendingTriggerChar(ch)) {
                    RequestAction(pic, EditAction::CommitAndStartNew, ch, std::wstring(1, ch));
                } else {
                    std::wstring pair;
                    pair.push_back(m_pendingChar);
                    pair.push_back(ch);
                    std::wstring converted = ConvertWithRustCore(pair);
                    RequestAction(pic, EditAction::CommitAndReplace, 0, std::move(converted));
                }
                return S_OK;
            }
            return S_OK;
        }

        wchar_t ch = 0;
        if (TranslateKeyToChar(wParam, lParam, &ch) && IsPendingTriggerChar(ch)) {
            *pfEaten = TRUE;
            RequestAction(pic, EditAction::StartPending, ch, std::wstring(1, ch));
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
        }
        return S_OK;
    }

    STDMETHODIMP OnPreservedKey(ITfContext*, const GUID&, BOOL* pfEaten) override {
        if (pfEaten) *pfEaten = FALSE;
        return S_OK;
    }

    void ExecuteEditAction(ITfContext* ctx, TfEditCookie ec, EditAction action, wchar_t ch, const std::wstring& text) {
        switch (action) {
            case EditAction::StartPending:
                StartCompositionWithText(ctx, ec, ch, text);
                break;

            case EditAction::CommitAndReplace:
                if (m_composition) {
                    ReplaceCompositionAndEnd(ctx, ec, text);
                } else {
                    InsertTextDirectly(ctx, ec, text);
                }
                break;

            case EditAction::CommitAndStartNew:
                if (m_composition) {
                    EndCompositionAtCaret(ctx, ec);
                }
                StartCompositionWithText(ctx, ec, ch, text);
                break;

            case EditAction::BackspacePending:
                if (m_composition) {
                    ReplaceCompositionAndEnd(ctx, ec, L"");
                }
                break;

            case EditAction::CancelPending:
                if (m_composition) {
                    EndCompositionAtCaret(ctx, ec);
                }
                break;
        }
    }

private:
    bool HasPendingComposition() const {
        return m_composition != nullptr && m_pendingChar != 0;
    }

    void ClearCompositionState() {
        if (m_composition) {
            m_composition->Release();
            m_composition = nullptr;
        }
        m_pendingChar = 0;
    }

    void RequestAction(ITfContext* pic, EditAction action, wchar_t ch, std::wstring text) {
        AddRef();
        YangiEditSession* es = new YangiEditSession(this, pic, action, ch, std::move(text));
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

    void StartCompositionWithText(ITfContext* ctx, TfEditCookie ec, wchar_t ch, const std::wstring& text) {
        ClearCompositionState();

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
                m_pendingChar = ch;
            } else {
                // Fallback if host refuses composition: just insert the character directly.
                insertRange->SetText(ec, 0, text.c_str(), static_cast<LONG>(text.size()));
                MoveSelectionToRangeEnd(ctx, ec, insertRange);
            }
            insertRange->Release();
        }

        cc->Release();
        ias->Release();
    }

    void ReplaceCompositionAndEnd(ITfContext* ctx, TfEditCookie ec, const std::wstring& text) {
        ITfComposition* comp = m_composition;
        m_composition = nullptr;
        m_pendingChar = 0;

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
        m_pendingChar = 0;

        ITfRange* range = nullptr;
        if (SUCCEEDED(comp->GetRange(&range)) && range) {
            MoveSelectionToRangeEnd(ctx, ec, range);
            range->Release();
        }
        comp->EndComposition(ec);
        comp->Release();
    }

    LONG m_ref;
    TfClientId m_tid;
    ITfThreadMgr* m_threadMgr;
    ITfComposition* m_composition;
    wchar_t m_pendingChar;
};

YangiEditSession::~YangiEditSession() {
    m_ctx->Release();
    m_service->Release();
}

STDMETHODIMP YangiEditSession::DoEditSession(TfEditCookie ec) {
    m_service->ExecuteEditAction(m_ctx, ec, m_action, m_char, m_text);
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
    GUID_TFCAT_TIPCAP_SECUREMODE,
    GUID_TFCAT_TIPCAP_UIELEMENTENABLED,
    GUID_TFCAT_TIPCAP_INPUTMODECOMPARTMENT,
    GUID_TFCAT_TIPCAP_COMLESS,
    GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT,
    GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT,
};

static HRESULT RegisterComServer() {
    // Clean up any legacy wrong HKCU\CLSID entry from earlier prototypes.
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
            LANGID_UZBEK,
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
            LANGID_UZBEK,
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
