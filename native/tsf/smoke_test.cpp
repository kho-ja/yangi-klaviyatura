// Runtime ABI check only. This does not activate or register a TSF service.
#include <cstddef>
#include <cstdint>
#include <iostream>
#include <string>
#include <vector>

extern "C" __declspec(dllimport) std::size_t __stdcall
yangi_klaviyatura_tsf_abi_smoke(const std::uint16_t* input,
                               std::size_t input_len,
                               std::uint16_t* output,
                               std::size_t output_capacity);

int main() {
    const std::u16string input = u"o'g'il";
    const auto needed = yangi_klaviyatura_tsf_abi_smoke(
        reinterpret_cast<const std::uint16_t*>(input.data()), input.size(), nullptr, 0);
    std::vector<std::uint16_t> output(needed);
    const auto written = yangi_klaviyatura_tsf_abi_smoke(
        reinterpret_cast<const std::uint16_t*>(input.data()), input.size(),
        output.data(), output.size());
    const std::u16string actual(reinterpret_cast<const char16_t*>(output.data()), written);
    if (written != needed || actual != u"\u00f6\u011fil") {
        std::cerr << "Rust UTF-16 ABI smoke test failed (needed=" << needed
                  << ", written=" << written << ", output=";
        for (const auto unit : actual) {
            std::cerr << std::hex << static_cast<unsigned int>(unit) << ' ';
        }
        std::cerr << ")\n";
        return 1;
    }
    std::cout << "Rust UTF-16 ABI smoke test passed\n";
    return 0;
}
