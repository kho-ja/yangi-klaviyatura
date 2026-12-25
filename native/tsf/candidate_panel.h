#pragma once
#include <wrl/client.h>
#include <initguid.h>
#include <inputscope.h>
extern "C" size_t yk_candidates(const wchar_t*,size_t,const wchar_t*,size_t,wchar_t*);
extern "C" bool yk_frame(const wchar_t*,size_t,size_t,int,int,int,void*);

class CandidatePanel {
    HWND window{};
    HBITMAP bitmap{};
    wchar_t rows[480]{};
    size_t count{}, selected{};
    RECT caret{};
    HWND owner{};
    Microsoft::WRL::ComPtr<ITfContext> context;
public:
    ~CandidatePanel(){ close(); }
    void close(){
        count = selected = 0;
        context.Reset();
        if(window) DestroyWindow(window);
        if(bitmap) DeleteObject(bitmap);
        window = nullptr;
        bitmap = nullptr;
    }
    bool handles(ITfContext* ctx, WPARAM key) const {
        return count && ctx == context.Get() && owner == GetForegroundWindow()
            && IsWindowVisible(window) && (key == VK_TAB || key == VK_UP || key == VK_DOWN);
    }
    std::wstring choice() const {return count ? rows+96*selected : L"";}
    void move(WPARAM key){
        if(!count) return;
        selected=(selected+(key==VK_UP?count-1:1))%count;
        if(!draw()) close();
    }
    void update(ITfContext* ctx,TfEditCookie ec,ITfComposition* comp,const std::wstring& prefix){
        close();
        if(!comp || prefix.empty()) return;
        Microsoft::WRL::ComPtr<ITfContextView> view;
        Microsoft::WRL::ComPtr<ITfRange> range;
        BOOL clipped=FALSE;
        HWND field{};
        if(ctx->GetActiveView(&view)!=S_OK || !view || view->GetWnd(&field)!=S_OK ||
            !field || GetAncestor(field,GA_ROOT)!=GetForegroundWindow() ||
            comp->GetRange(&range)!=S_OK || !range || range->Collapse(ec,TF_ANCHOR_END)!=S_OK ||
            view->GetTextExt(ec,range.Get(),&caret,&clipped)!=S_OK || clipped || caret.bottom<=caret.top) return;
        Microsoft::WRL::ComPtr<ITfReadOnlyProperty> prop;
        if(SUCCEEDED(ctx->GetAppProperty(GUID_PROP_INPUTSCOPE,&prop)) && prop){
            VARIANT value{};
            bool sensitive=false;
            if(prop->GetValue(ec,range.Get(),&value)==S_OK && value.vt==VT_UNKNOWN && value.punkVal){
                Microsoft::WRL::ComPtr<ITfInputScope> scope;
                if(SUCCEEDED(value.punkVal->QueryInterface(IID_PPV_ARGS(&scope)))){
                    InputScope* list=nullptr;
                    UINT n=0;
                    if(SUCCEEDED(scope->GetInputScopes(&list,&n))){
                        for(UINT i=0;i<n;i++) if(list[i]==IS_PASSWORD || (list[i]>=IS_NUMERIC_PASSWORD && list[i]<=IS_ALPHANUMERIC_PIN_SET) || list[i]==IS_PRIVATE) sensitive=true;
                        CoTaskMemFree(list);
                    }
                }
            }
            VariantClear(&value);
            if(sensitive)return;
        }
        owner=GetForegroundWindow();
        context=ctx;
        if(!show(prefix)) close();
    }
    bool show(const std::wstring& prefix){
        auto dir=FindDataDir();
        if(dir.empty()) return false;
        count=yk_candidates(dir.data(),dir.size(),prefix.data(),prefix.size(),rows);
        return count && draw();
    }
#ifdef YK_PANEL_TEST
    bool test(HWND h){
        owner=h;
        caret={200,300,201,324};
        return show(L"ozbek") && choice()==L"\x00f6zbek" && IsWindowVisible(window);
    }
#endif
private:
    bool draw(){
        int dpi=GetDpiForWindow(owner);
        int w=MulDiv(282,dpi,96), h=MulDiv(10+38*static_cast<int>(count),dpi,96);
        MONITORINFO monitor{sizeof(MONITORINFO)};
        if(!dpi || !GetMonitorInfoW(MonitorFromRect(&caret,MONITOR_DEFAULTTONEAREST),&monitor))return false;
        RECT r=monitor.rcWork;
        int x=max(r.left,min(caret.left,r.right-w));
        int y=caret.top-h-6;
        if(y<r.top)y=caret.bottom+6;
        if(y+h>r.bottom || w>r.right-r.left)return false;
        if(!window)window=CreateWindowExW(WS_EX_NOACTIVATE|WS_EX_TOOLWINDOW|WS_EX_TOPMOST|WS_EX_TRANSPARENT,
            L"STATIC",L"",WS_POPUP|SS_BITMAP|SS_REALSIZECONTROL,x,y,w,h,owner,nullptr,g_hModule,nullptr);
        if(!window)return false;
        BITMAPINFO info{};
        info.bmiHeader={sizeof(BITMAPINFOHEADER),w,-h,1,32,BI_RGB};
        void* pixels=nullptr;
        auto next=CreateDIBSection(nullptr,&info,DIB_RGB_COLORS,&pixels,nullptr,0);
        if(!next)return false;
        if(!yk_frame(rows,count,selected,w,h,dpi,pixels)){DeleteObject(next);return false;}
        SendMessageW(window,STM_SETIMAGE,IMAGE_BITMAP,reinterpret_cast<LPARAM>(next));
        if(bitmap)DeleteObject(bitmap);
        bitmap=next;
        return SetWindowPos(window,HWND_TOPMOST,x,y,w,h,SWP_NOACTIVATE|SWP_SHOWWINDOW)!=FALSE;
    }
};
