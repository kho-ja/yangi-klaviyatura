#include <windows.h>
#include <msctf.h>
#include <string>
#include <cstdio>
#define YK_PANEL_TEST
static HMODULE g_hModule=GetModuleHandleW(nullptr);
static std::wstring FindDataDir(){return L"data";}
#include "candidate_panel.h"
int main(){
    SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    CandidatePanel panel;
    HWND h=GetForegroundWindow();
    if(!panel.test(h))return 1;
    auto first=panel.choice();
    panel.move(VK_DOWN);
    if(panel.choice().empty() || panel.choice()==first)return 2;
    panel.move(VK_UP);
    if(panel.choice()!=first || GetForegroundWindow()!=h)return 3;
    panel.close();
    puts("Slint + dictionary + selection OK");
}
