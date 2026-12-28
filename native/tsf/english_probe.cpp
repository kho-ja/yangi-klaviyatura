#include <windows.h>
#include <msctf.h>
#include <wrl/client.h>
#include <cstdio>
#include <string>
#include "english_ids.h"
using Microsoft::WRL::ComPtr;

static HRESULT report(const char* step, HRESULT hr) {
    printf("%s: 0x%08lX\n", step, static_cast<unsigned long>(hr));
    return hr;
}

// Faqat joriy jarayonda COM sinfini bevosita yuklaymiz.
static int probe(bool registration) {
    ComPtr<ITfThreadMgr> thread;
    if (FAILED(report("thread", CoCreateInstance(CLSID_TF_ThreadMgr, nullptr,
        CLSCTX_INPROC_SERVER, IID_PPV_ARGS(&thread))))) return 1;
    TfClientId client{};
    if (FAILED(report("thread activate", thread->Activate(&client)))) return 1;
    ComPtr<ITfInputProcessorProfileMgr> profiles;
    if (FAILED(CoCreateInstance(CLSID_TF_InputProcessorProfiles, nullptr,
        CLSCTX_INPROC_SERVER, IID_PPV_ARGS(&profiles)))) return 1;
    TF_INPUTPROCESSORPROFILE active{};
    if (SUCCEEDED(profiles->GetActiveProfile(GUID_TFCAT_TIP_KEYBOARD, &active)))
        printf("active language: %04X\n", active.langid);
    constexpr LANGID en = 0x0409;
    ComPtr<IEnumTfInputProcessorProfiles> entries;
    if (SUCCEEDED(profiles->EnumProfiles(en, &entries))) {
        TF_INPUTPROCESSORPROFILE item{};
        ULONG count = 0;
        while (entries->Next(1, &item, &count) == S_OK)
            printf("en-US type=%lu flags=%08lX\n", item.dwProfileType, item.dwFlags);
    }
    bool ok = true;
    if (registration) {
        // Sinov identifikatorlari har safar yangi. Mavjud profilga tegmaymiz.
        GUID service{}, profile{};
        if (FAILED(CoCreateGuid(&service)) || FAILED(CoCreateGuid(&profile))) return 1;
        ComPtr<ITfInputProcessorProfiles> registry;
        if (FAILED(profiles.As(&registry))) return 1;
        wchar_t sid[40]{}, pid[40]{};
        StringFromGUID2(service,sid,40);
        StringFromGUID2(profile,pid,40);
        printf("service=%ls profile=%ls\n",sid,pid);
        HRESULT registered = report("register test service",registry->Register(service));
        constexpr wchar_t name[] = L"YK English transient probe";
        HRESULT hr = report("register disabled en-US", profiles->RegisterProfile(
            service,en,profile,name,ARRAYSIZE(name)-1,L"",0,0,nullptr,0,FALSE,0));
        ok = hr == S_OK;
        if (hr == S_OK) {
            TF_INPUTPROCESSORPROFILE found{};
            ok = report("lookup",profiles->GetProfile(TF_PROFILETYPE_INPUTPROCESSOR,en,
                service,profile,nullptr,&found)) == S_OK;
            ok = report("cleanup",profiles->UnregisterProfile(service,en,profile,0)) == S_OK && ok;
        } else if (active.langid && active.langid != en) {
            HRESULT control = report("register disabled current language",profiles->RegisterProfile(
                service,active.langid,profile,name,ARRAYSIZE(name)-1,L"",0,0,nullptr,0,FALSE,0));
            if (control == S_OK) report("cleanup control",profiles->UnregisterProfile(service,active.langid,profile,0));
        }
        if (SUCCEEDED(registered)) ok = report("remove test service",registry->Unregister(service)) == S_OK && ok;
        TF_INPUTPROCESSORPROFILE check{};
        HRESULT after = report("lookup after removal",profiles->GetProfile(
            TF_PROFILETYPE_INPUTPROCESSOR,en,service,profile,nullptr,&check));
        thread->Deactivate();
        return ok && after != S_OK ? 0 : 8;
    }
    wchar_t path[MAX_PATH]{};
    GetModuleFileNameW(nullptr,path,MAX_PATH);
    std::wstring dll(path);
    dll.resize(dll.find_last_of(L'\\')+1);
    dll += L"yangi_klaviyatura_tsf.dll";
    HMODULE lib = LoadLibraryW(dll.c_str());
    if (!lib) return 3;
    auto get = reinterpret_cast<decltype(&DllGetClassObject)>(GetProcAddress(lib,"DllGetClassObject"));
    const CLSID id = {0xa1b2c3d4,0xe5f6,0x7890,{0xab,0xcd,0xef,0x12,0x34,0x56,0x78,0x90}};
    ComPtr<IClassFactory> factory;
    if (!get || FAILED(report("factory",get(id,IID_PPV_ARGS(&factory))))) return 4;
    ComPtr<ITfTextInputProcessor> tip;
    if (FAILED(report("create",factory->CreateInstance(nullptr,IID_PPV_ARGS(&tip))))) return 5;
    if (FAILED(report("manual activation",tip->Activate(thread.Get(),client)))) return 6;
    ComPtr<ITfKeystrokeMgr> keys;
    BOOL routed = FALSE;
    if (SUCCEEDED(thread.As(&keys))) {
        report("TSF test key",keys->TestKeyDown('A',MapVirtualKeyW('A',MAPVK_VK_TO_VSC)<<16,&routed));
        printf("TSF routed=%d\n",routed);
        CLSID foreground{};
        HRESULT fg = report("foreground service",keys->GetForeground(&foreground));
        printf("our service foreground=%d\n",fg == S_OK && IsEqualGUID(id,foreground));
    }
    ComPtr<ITfKeyEventSink> sink;
    BOOL eaten = FALSE;
    if (SUCCEEDED(tip.As(&sink)))
        report("synthetic A",sink->OnTestKeyDown(nullptr,'A',MapVirtualKeyW('A',MAPVK_VK_TO_VSC)<<16,&eaten));
    printf("direct key accepted=%d\n",eaten);
    report("tip deactivate",tip->Deactivate());
    report("thread deactivate",thread->Deactivate());
    return eaten ? 0 : 7;
}
static int activateEnglish(bool session, bool keep=false) {
    ComPtr<ITfThreadMgr> thread;
    if (FAILED(CoCreateInstance(CLSID_TF_ThreadMgr,nullptr,CLSCTX_INPROC_SERVER,IID_PPV_ARGS(&thread)))) return 1;
    TfClientId id{};
    if (FAILED(thread->Activate(&id))) return 2;
    ComPtr<ITfInputProcessorProfileMgr> mgr;
    if (FAILED(CoCreateInstance(CLSID_TF_InputProcessorProfiles,nullptr,CLSCTX_INPROC_SERVER,IID_PPV_ARGS(&mgr)))) return 3;
    TF_INPUTPROCESSORPROFILE before{}, after{}, info{};
    auto read = [&] {
        return mgr->GetProfile(TF_PROFILETYPE_INPUTPROCESSOR,kProfileLanguage,CLSID_YangiKlaviyaturaTSF,GUID_PROFILE_YangiKlaviyatura,nullptr,&info);
    };
    if (report("lookup",read())!=S_OK) return 4;
    if (mgr->GetActiveProfile(GUID_TFCAT_TIP_KEYBOARD,&before)!=S_OK) return 5;
    printf("before lang=%04X flags=%lx\n",before.langid,info.dwFlags);
    DWORD scope = session ? TF_IPPMF_FORSESSION : TF_IPPMF_FORPROCESS;
    report("activate",mgr->ActivateProfile(TF_PROFILETYPE_INPUTPROCESSOR,kProfileLanguage,CLSID_YangiKlaviyaturaTSF,GUID_PROFILE_YangiKlaviyatura,nullptr,scope|TF_IPPMF_ENABLEPROFILE));
    MSG m{};
    for(int i=0;i<40;i++){
        while(PeekMessageW(&m,nullptr,0,0,PM_REMOVE)){TranslateMessage(&m);DispatchMessageW(&m);}
        Sleep(20);
    }
    read();
    mgr->GetActiveProfile(GUID_TFCAT_TIP_KEYBOARD,&after);
    bool ours = IsEqualGUID(after.guidProfile,GUID_PROFILE_YangiKlaviyatura);
    printf("after lang=%04X flags=%lx ours=%d dll=%d\n",after.langid,info.dwFlags,ours,GetModuleHandleW(L"yk_en_test.dll")!=nullptr);
    if(session && ours && !keep) {printf("test window 15s\n");fflush(stdout); Sleep(15000);}
    if((ours && !keep) || (!ours && before.langid!=after.langid))
        report("restore",mgr->ActivateProfile(before.dwProfileType,before.langid,before.clsid,before.guidProfile,before.hkl,scope));
    thread->Deactivate();
    return ours ? 0 : 9;
}
static int stopEnglish() {
    ComPtr<ITfThreadMgr> thread;
    TfClientId id{};
    if(FAILED(CoCreateInstance(CLSID_TF_ThreadMgr,nullptr,CLSCTX_INPROC_SERVER,IID_PPV_ARGS(&thread))) || FAILED(thread->Activate(&id))) return 1;
    ComPtr<ITfInputProcessorProfileMgr> mgr;
    if(FAILED(CoCreateInstance(CLSID_TF_InputProcessorProfiles,nullptr,CLSCTX_INPROC_SERVER,IID_PPV_ARGS(&mgr)))) return 2;
    TF_INPUTPROCESSORPROFILE active{}, info{};
    if(mgr->GetActiveProfile(GUID_TFCAT_TIP_KEYBOARD,&active)!=S_OK) return 3;
    if(IsEqualGUID(active.guidProfile,GUID_PROFILE_YangiKlaviyatura)){
        ComPtr<ITfInputProcessorProfiles> profiles;
        CLSID cls{}; GUID guid{};
        if(FAILED(mgr.As(&profiles)) || profiles->GetDefaultLanguageProfile(0x0411,GUID_TFCAT_TIP_KEYBOARD,&cls,&guid)!=S_OK)return 4;
        report("restore Japanese",mgr->ActivateProfile(TF_PROFILETYPE_INPUTPROCESSOR,0x0411,cls,guid,nullptr,TF_IPPMF_FORSESSION));
    }
    report("disable B",mgr->DeactivateProfile(TF_PROFILETYPE_INPUTPROCESSOR,kProfileLanguage,CLSID_YangiKlaviyaturaTSF,GUID_PROFILE_YangiKlaviyatura,nullptr,TF_IPPMF_FORSESSION|TF_IPPMF_DISABLEPROFILE));
    if(mgr->GetActiveProfile(GUID_TFCAT_TIP_KEYBOARD,&active)!=S_OK)return 5;
    if(mgr->GetProfile(TF_PROFILETYPE_INPUTPROCESSOR,kProfileLanguage,CLSID_YangiKlaviyaturaTSF,GUID_PROFILE_YangiKlaviyatura,nullptr,&info)!=S_OK)return 6;
    printf("active=%04X B flags=%lu\n",active.langid,info.dwFlags);
    thread->Deactivate();
    return IsEqualGUID(active.guidProfile,GUID_PROFILE_YangiKlaviyatura) || (info.dwFlags & TF_IPP_FLAG_ACTIVE) ? 7 : 0;
}
int wmain(int argc,wchar_t** argv) {
    if (FAILED(CoInitializeEx(nullptr,COINIT_APARTMENTTHREADED))) return 1;
    int result = argc==2 && !wcscmp(argv[1],L"--stop") ? stopEnglish() : argc==2 && !wcscmp(argv[1],L"--start") ? activateEnglish(true,true) : argc==2 && !wcscmp(argv[1],L"--activate") ? activateEnglish(false) :
        argc==2 && !wcscmp(argv[1],L"--session") ? activateEnglish(true) : probe(argc==2 && !wcscmp(argv[1],L"--registration"));
    CoUninitialize();
    return result;
}
