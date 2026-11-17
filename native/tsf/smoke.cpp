// Build-only proof that MSVC can link the Rust UTF-16 C ABI.
// This is deliberately not a TSF text service and must not be registered.
#include "include/yangi_klaviyatura_core.h"

#include <windows.h>

extern "C" __declspec(dllexport) std::size_t WINAPI
yangi_klaviyatura_tsf_abi_smoke(const std::uint16_t* input,
                               std::size_t input_len,
                               std::uint16_t* output,
                               std::size_t output_capacity) {
    return yangi_klaviyatura_core_process_utf16(
        input, input_len, output, output_capacity);
}

BOOL WINAPI DllMain(HINSTANCE, DWORD, LPVOID) {
    return TRUE;
}
