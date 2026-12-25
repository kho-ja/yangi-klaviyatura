#include <windows.h>
#include <msctf.h>
#include <richedit.h>
#include <wrl/client.h>
#include <cstdio>
#include <string>
#include "english_ids.h"
using Microsoft::WRL::ComPtr;
static void pump() {
    MSG m{};
    for(int i=0;i<30;i++){
        while(PeekMessageW(&m,nullptr,0,0,PM_REMOVE)){TranslateMessage(&m);DispatchMessageW(&m);}
        Sleep(4);
    }
}
static int run(){
    SetEnvironmentVariableW(L"YK_TSF_TEST_HOST",L"1");
    SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    ComPtr<ITfThreadMgr> tm;
    if(FAILED(CoCreateInstance(CLSID_TF_ThreadMgr,nullptr,CLSCTX_INPROC_SERVER,IID_PPV_ARGS(&tm))))return 1;
    TfClientId client{};
    if(FAILED(tm->Activate(&client)))return 2;
    LoadLibraryW(L"msftedit.dll");
    HWND host=CreateWindowExW(0,L"STATIC",L"YK TSF test",WS_OVERLAPPEDWINDOW|WS_VISIBLE,
        140,350,520,200,nullptr,nullptr,nullptr,nullptr);
    HWND edit=CreateWindowExW(0,MSFTEDIT_CLASS,L"",WS_CHILD|WS_VISIBLE|ES_MULTILINE,
        10,10,450,100,host,nullptr,nullptr,nullptr);
    if(!edit)return 3;
    SendMessageW(edit,EM_SETEDITSTYLE,SES_USECTF,SES_USECTF);
    SetForegroundWindow(host);
    SetFocus(edit);
    pump();
    ComPtr<ITfDocumentMgr> doc;
    ComPtr<ITfContext> ctx;
    if(FAILED(tm->GetFocus(&doc))||!doc||FAILED(doc->GetTop(&ctx))||!ctx)return 4;
    HMODULE module=LoadLibraryW(L"yk_en_test.dll");
    auto factoryFn=reinterpret_cast<decltype(&DllGetClassObject)>(GetProcAddress(module,"DllGetClassObject"));
    ComPtr<IClassFactory> factory;
    ComPtr<ITfTextInputProcessor> tip;
    ComPtr<ITfKeyEventSink> sink;
    if(!factoryFn || FAILED(factoryFn(CLSID_YangiKlaviyaturaTSF,IID_PPV_ARGS(&factory)))||
       FAILED(factory->CreateInstance(nullptr,IID_PPV_ARGS(&tip)))||
       FAILED(tip->Activate(tm.Get(),client))||FAILED(tip.As(&sink)))return 5;
    int result=0;
    const int keys[]={'O','Z','B','E','K',VK_DOWN,VK_UP,VK_TAB}; for(int key : keys){
        if(GetForegroundWindow()!=host || GetFocus()!=edit){result=9;break;}
        // Sinov tugmalari faqat shu oqimda modifikatorsiz yuboriladi.
        BYTE saved[256]{}, clean[256]{};
        if(!GetKeyboardState(saved) || !SetKeyboardState(clean)){result=10;break;}
        BOOL eaten=FALSE;
        LPARAM scan=MapVirtualKeyW(key,MAPVK_VK_TO_VSC)<<16;
        sink->OnTestKeyDown(ctx.Get(),key,scan,&eaten);
        if(eaten)sink->OnKeyDown(ctx.Get(),key,scan,&eaten);
        SetKeyboardState(saved);
        pump();
        wchar_t text[100]{};
        GetWindowTextW(edit,text,100);
        printf("key=%d accepted=%d length=%zu\n",key,eaten,wcslen(text));
        if(!eaten){result=6;break;}
        if(key==VK_TAB && wcscmp(text,L"\x00f6zbek "))result=7;
    }
    tip->Deactivate();
    DestroyWindow(host);
    tm->Deactivate();
    return result;
}
int main(){
    if(FAILED(OleInitialize(nullptr)))return 8;
    int result=run();
    printf("TSF edit test result=%d\n",result);
    OleUninitialize();
    return result;
}
