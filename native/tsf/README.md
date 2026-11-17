# T9 — Windows Text Services Framework (TSF) qobig'i

## Maqsad

`O'zbek (Yangi)` Windows'ning Win+Space til ro'yxatida ko'rinadigan COM Text
Service bo'ladi. Qobiq **C++**da, til qoidalari esa Rust'da qoladi.

## Tayyor qism: Rust ↔ C++ ABI smoke build

`native/tsf/build.ps1` Rust yadrosini `x86_64-pc-windows-msvc` uchun quradi,
MSVC bilan wrapper DLLni linklaydi va eksportni runtime test qiladi:

```powershell
pwsh -NoProfile -ExecutionPolicy Bypass -File native/tsf/build.ps1
```

Test `o'g'il` matnining UTF-16 ABI orqali `öğil` bo'lishini tekshiradi.
Natija `out-msvc/Release/` ichida qoladi. Bu **faqat ABI smoke test**: DLL
TSF COM service emas, profil ro'yxatdan o'tkazmaydi va klaviatura sifatida
sinab bo'lmaydi.

`include/yangi_klaviyatura_core.h` Rust `staticlib` eksportini beradi:

```cpp
// ikki o'tishda UTF-16 natijani olish
auto n = yangi_klaviyatura_core_process_utf16(in, in_len, nullptr, 0);
std::vector<std::uint16_t> out(n);
yangi_klaviyatura_core_process_utf16(in, in_len, out.data(), out.size());
```

Bu funksiya aynan Rust `core::process`ni chaqiradi (`o'→ö`, `g'→ğ`); C++ qobig'i
qoidalarni takrorlamaydi. Rust unit test hamda DLLni chaqiradigan C++ runtime test
`o'g'il→öğil` natijasini tekshiradi.

## Qolgan native qobiq

Microsoft TSF bo'yicha DLL quyidagilarni implement qilishi kerak:

1. COM class factory va `ITfTextInputProcessor` (`Activate` / `Deactivate`);
2. `ITfKeyEventSink` — tugma hodisasini oladi, Rust engine ko'prigiga uzatadi;
3. edit session orqali fokusdagi `ITfContext`ga natijani yozadi;
4. `ITfInputProcessorProfiles::Register` va `AddLanguageProfile` orqali `O'zbek (Yangi)`
   profilini ro'yxatdan o'tkazadi; uninstall `RemoveLanguageProfile` + `Unregister` qiladi.

Haqiqiy COM DLL Windows SDK + MSVC talab qiladi. Toolchain hozir o'rnatilgan,
ammo COM service hali implement qilinmagan. To'liq build, profil install/uninstall
va Win+Space interaktiv sinovlarisiz uni tarqatmaymiz. Hook daemon ishchi zaxira
bo'lib qoladi.

## Manba

- Microsoft: `ITfTextInputProcessor` — TSF manager text service'ni `CoCreateInstance`
  orqali oladi va `Activate`/`Deactivate`ni chaqiradi.
- Microsoft: `ITfInputProcessorProfiles` — profilni ro'yxatdan o'tkazish,
  yoqish va til ro'yxatida ko'rsatish API'lari.

Tekshirilgan sana: 2026-10-27.
