# T9 — Windows Text Services Framework (TSF) qobig'i

## Maqsad

`O'zbek (Yangi)` Windows'ning Win+Space til ro'yxatida ko'rinadigan COM Text
Service bo'ladi. Qobiq **C++**da, til qoidalari esa Rust'da qoladi.

## Tayyor qism: Rust ↔ C++ ko'prigi

`include/yangi_klaviyatura_core.h` Rust `staticlib` eksportini beradi:

```cpp
// ikki o'tishda UTF-16 natijani olish
auto n = yangi_klaviyatura_core_process_utf16(in, in_len, nullptr, 0);
std::vector<std::uint16_t> out(n);
yangi_klaviyatura_core_process_utf16(in, in_len, out.data(), out.size());
```

Bu funksiya aynan Rust `core::process`ni chaqiradi (`o'→ö`, `g'→ğ`); C++ qobig'i
qoidalarni takrorlamaydi. Rust test bu ABI va `o'g'il→öğil` natijasini tekshiradi.

## Qolgan native qobiq

Microsoft TSF bo'yicha DLL quyidagilarni implement qilishi kerak:

1. COM class factory va `ITfTextInputProcessor` (`Activate` / `Deactivate`);
2. `ITfKeyEventSink` — tugma hodisasini oladi, Rust engine ko'prigiga uzatadi;
3. edit session orqali fokusdagi `ITfContext`ga natijani yozadi;
4. `ITfInputProcessorProfiles::Register` va `AddLanguageProfile` orqali `O'zbek (Yangi)`
   profilini ro'yxatdan o'tkazadi; uninstall `RemoveLanguageProfile` + `Unregister` qiladi.

Bu COM DLL Windows SDK + MSVC talab qiladi. Joriy muhitda Visual Studio/Windows SDK
topilmadi, shuning uchun noto'g'ri yoki sinovdan o'tmagan DLL chiqarmaymiz. Hook daemon
T9 tugamaguncha ishchi zaxira bo'lib qoladi.

## Manba

- Microsoft: `ITfTextInputProcessor` — TSF manager text service'ni `CoCreateInstance`
  orqali oladi va `Activate`/`Deactivate`ni chaqiradi.
- Microsoft: `ITfInputProcessorProfiles` — profilni ro'yxatdan o'tkazish,
  yoqish va til ro'yxatida ko'rsatish API'lari.

Tekshirilgan sana: 2026-10-27.
