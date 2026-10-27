// T9: Rust aniq-qoida yadrosi uchun C++ TSF qobig'i ko'prigi.
// Rust staticlib: cargo build --release -p yangi-klaviyatura-core
#pragma once

#include <cstddef>
#include <cstdint>

extern "C" {
// `input`/`output` UTF-16. Qaytgan qiymat NULsiz kerakli `uint16_t` soni.
// `output=nullptr, capacity=0` bilan avval kerakli hajmni oling.
std::size_t yangi_klaviyatura_core_process_utf16(
    const std::uint16_t* input,
    std::size_t input_len,
    std::uint16_t* output,
    std::size_t output_capacity);
}
