// C++ TSF qobig'i uchun to'liq Rust engine (`yangi-klaviyatura-engine`) C-ABI.
#pragma once

#include <cstddef>
#include <cstdint>

extern "C" {
std::uint8_t yangi_engine_has_model(const std::uint16_t* dir_utf16, std::size_t dir_len);
void yangi_engine_init_data_dir(const std::uint16_t* dir_utf16, std::size_t dir_len);
std::uint8_t yangi_engine_init_data_dir_sync(const std::uint16_t* dir_utf16, std::size_t dir_len);
std::uint8_t yangi_engine_is_word_char(std::uint16_t ch);

std::size_t yangi_engine_convert_live_utf16(
    const std::uint16_t* input,
    std::size_t input_len,
    std::uint16_t* output,
    std::size_t output_capacity);

std::size_t yangi_engine_preview_word_utf16(
    const std::uint16_t* input,
    std::size_t input_len,
    std::uint16_t* output,
    std::size_t output_capacity);

std::size_t yangi_engine_commit_word_utf16(
    const std::uint16_t* input,
    std::size_t input_len,
    std::uint16_t* output,
    std::size_t output_capacity);

void yangi_engine_reset_context();
}
