#include <windows.h>
#include <msctf.h>
#include <strsafe.h>

// {A1B2C3D4-E5F6-7890-ABCD-EF1234567890}
static const CLSID CLSID_YangiKlaviyaturaTSF =
    {0xa1b2c3d4, 0xe5f6, 0x7890, {0xab, 0xcd, 0xef, 0x12, 0x34, 0x56, 0x78, 0x90}};
// {B2C3D4E5-F6A7-8901-BCDE-F12345678901}
static const GUID GUID_PROFILE_YangiKlaviyatura =
    {0xb2c3d4e5, 0xf6a7, 0x8901, {0xbc, 0xde, 0xf1, 0x23, 0x45, 0x67, 0x89, 0x01}};
static const LANGID LANGID_UZBEK = 0x0443;

static HMODULE g_hModule = nullptr;
static LONG g_cRef = 0;

class YangiTextService : public ITfTextInputProcessor {
public:
    YangiTextService() : m_ref(1) { InterlockedIncrement(&g_cRef); }
    ~YangiTextService() { InterlockedDecrement(&g_cRef); }

    // IUnknown
    STDMETHODIMP QueryInterface(REFIID riid, void** ppv) {
        if (!ppv) return E_INVALIDARG;
        if (IsEqualIID(riid, IID_IUnknown) || IsEqualIID(riid, IID_ITfTextInputProcessor)) {
            *ppv = static_cast<ITfTextInputProcessor*>(this);
            AddRef();
            return S_OK;
        }
        *ppv = nullptr;
        return E_NOINTERFACE;
    }
    STDMETHODIMP_(ULONG) AddRef() { return InterlockedIncrement(&m_ref); }
    STDMETHODIMP_(ULONG) Release() {
        ULONG r = InterlockedDecrement(&m_ref);
        if (r == 0) delete this;
        return r;
    }

    // ITfTextInputProcessor
    STDMETHODIMP Activate(ITfThreadMgr* /*pThreadMgr*/, TfClientId /*tid*/) {
        return S_OK;
    }
    STDMETHODIMP Deactivate() {
        return S_OK;
    }

private:
    LONG m_ref;
};

class YangiClassFactory : public IClassFactory {
public:
    YangiClassFactory() : m_ref(1) {}
    STDMETHODIMP QueryInterface(REFIID riid, void** ppv) {
        if (!ppv) return E_INVALIDARG;
        if (IsEqualIID(riid, IID_IUnknown) || IsEqualIID(riid, IID_IClassFactory)) {
            *ppv = this;
            AddRef();
            return S_OK;
        }
        *ppv = nullptr;
        return E_NOINTERFACE;
    }
    STDMETHODIMP_(ULONG) AddRef() { return InterlockedIncrement(&m_ref); }
    STDMETHODIMP_(ULONG) Release() {
        ULONG r = InterlockedDecrement(&m_ref);
        if (r == 0) delete this;
        return r;
    }
    STDMETHODIMP CreateInstance(IUnknown* pUnkOuter, REFIID riid, void** ppv) {
        if (pUnkOuter) return CLASS_E_NOAGGREGATION;
        YangiTextService* svc = new YangiTextService();
        HRESULT hr = svc->QueryInterface(riid, ppv);
        svc->Release();
        return hr;
    }
    STDMETHODIMP LockServer(BOOL fLock) {
        if (fLock) InterlockedIncrement(&g_cRef);
        else InterlockedDecrement(&g_cRef);
        return S_OK;
    }
private:
    LONG m_ref;
};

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

extern "C" HRESULT __stdcall DllRegisterServer() {
    // Register CLSID under HKCU (per-user).
    wchar_t path[MAX_PATH];
    StringCchPrintfW(path, MAX_PATH, L"CLSID\\{A1B2C3D4-E5F6-7890-ABCD-EF1234567890}");
    HKEY hKey = nullptr;
    if (RegCreateKeyExW(HKEY_CURRENT_USER, path, 0, nullptr, 0, KEY_WRITE, nullptr, &hKey, nullptr) != ERROR_SUCCESS)
        return E_FAIL;
    const wchar_t* name = L"Yangi O'zbek Klaviaturasi (TSF)";
    RegSetValueExW(hKey, nullptr, 0, REG_SZ, (const BYTE*)name, (DWORD)((wcslen(name) + 1) * sizeof(wchar_t)));
    RegCloseKey(hKey);
    // InprocServer32
    StringCchPrintfW(path, MAX_PATH, L"CLSID\\{A1B2C3D4-E5F6-7890-ABCD-EF1234567890}\\InprocServer32");
    if (RegCreateKeyExW(HKEY_CURRENT_USER, path, 0, nullptr, 0, KEY_WRITE, nullptr, &hKey, nullptr) != ERROR_SUCCESS)
        return E_FAIL;
    wchar_t dllPath[MAX_PATH];
    GetModuleFileNameW(g_hModule, dllPath, MAX_PATH);
    RegSetValueExW(hKey, nullptr, 0, REG_SZ, (const BYTE*)dllPath, (DWORD)((wcslen(dllPath) + 1) * sizeof(wchar_t)));
    const wchar_t* threading = L"Apartment";
    RegSetValueExW(hKey, L"ThreadingModel", 0, REG_SZ, (const BYTE*)threading, (DWORD)((wcslen(threading) + 1) * sizeof(wchar_t)));
    RegCloseKey(hKey);

    // Register the TSF language profile (per-user via COM, Uzbek 0x0443).
    HRESULT hr = CoInitializeEx(nullptr, COINIT_APARTMENTTHREADED);
    const BOOL coInit = (hr == S_OK);
    ITfInputProcessorProfiles* profiles = nullptr;
    hr = CoCreateInstance(CLSID_TF_InputProcessorProfiles, nullptr, CLSCTX_INPROC_SERVER,
                          IID_ITfInputProcessorProfiles, (void**)&profiles);
    if (FAILED(hr) || !profiles) {
        if (coInit) CoUninitialize();
        return FAILED(hr) ? hr : E_FAIL;
    }
    hr = profiles->Register(CLSID_YangiKlaviyaturaTSF);
    if (SUCCEEDED(hr)) {
        hr = profiles->AddLanguageProfile(CLSID_YangiKlaviyaturaTSF, LANGID_UZBEK, GUID_PROFILE_YangiKlaviyatura,
            (WCHAR*)L"O'zbek (Yangi)", (ULONG)wcslen(L"O'zbek (Yangi)"),
            (WCHAR*)L"", 0, 0);
    }
    profiles->Release();
    if (coInit) CoUninitialize();
    return hr;
}

extern "C" HRESULT __stdcall DllUnregisterServer() {
    HRESULT hr = CoInitializeEx(nullptr, COINIT_APARTMENTTHREADED);
    const BOOL coInit = (hr == S_OK);
    ITfInputProcessorProfiles* profiles = nullptr;
    hr = CoCreateInstance(CLSID_TF_InputProcessorProfiles, nullptr, CLSCTX_INPROC_SERVER,
                          IID_ITfInputProcessorProfiles, (void**)&profiles);
    if (SUCCEEDED(hr) && profiles) {
        profiles->RemoveLanguageProfile(CLSID_YangiKlaviyaturaTSF, LANGID_UZBEK, GUID_PROFILE_YangiKlaviyatura);
        profiles->Unregister(CLSID_YangiKlaviyaturaTSF);
        profiles->Release();
    }
    if (coInit) CoUninitialize();
    RegDeleteTreeW(HKEY_CURRENT_USER, L"CLSID\\{A1B2C3D4-E5F6-7890-ABCD-EF1234567890}");
    return S_OK;
}
