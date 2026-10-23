# ADR-0004: Yoqish/o'chirish tugmasi `Ctrl+Alt+Y`

Sana: 2026-10-23
Holat: qabul qilindi
Aloqa: ADR-0001 qarorining faqat tugma (hotkey) qismi bekor qilinadi; g'olib qolgan daemon
arxitekturasi o'z tizimida qoladi.

## Kontekst

ADR-0001 da yoqish/o'chirish tugmasi `Alt+Shift` deb qaror qilingandi. Bu qarorda ikkita
muammo paydo bo'ldi:

1. **Windows'ning o'z til almashtirgichi bilan to'qnashuv.** Windows (Win 10/11) da
   `Alt+Shift` odatda kirish tili (keyboard layout) almashtiruvchi kombinatsiya — vosita
   holatini almashtirishi bilan birga Windows ham o'z layoutini almashtiradi. Ikki xil
   "til almashtirish" bitta kombinatsiyada birlashib ketadi.
2. **Harf yozish bilan kelishmaydi.** Windows'da `Alt` bosilib turganda harf generatori
   ishlamaydi (Alt — dastur menyu va qisqa yo'llar modifikatori), shuning uchun
   `Alt+Shift+harf` hech qanday harf ham yozmaydi. Harf yozishni modifikatorlar bilan
   kutish — bu kombinatsiyada bajarilmaydi.

`Shift` yolg'iz bosilib turishida esa konvertatsiya to'silmaydi — katta harflar
(`O'` → `Ö`, `G'` → `Ğ`) vositada ishlaydi. Konvertatsiyani faqat `Ctrl` yoki `Alt` to'sadi.

## Qaror

Yoqish/o'chirish tugmasi — endi **`Ctrl+Alt+Y`**, bir bosilishga bitta marta almashadi.

Semantika:

- Bitta bosilish (`Y` bosilishi) bitta almashuv beradi — "bir bosish bilan almashtirish"
  qulayligi saqlanadi.
- `Y` qo'yilmasdan takror bosilsa (klaviatura takrori / autorepeat) almashuv
  **takrorlanmaydi**. Bu mantiq T1 testlari Alt+Shift tasodifiy juft almashuv xatosini
  topgan prinsip bilan bir xil.
- `Y` qo'yilganda qayta bosilish uchun holat tozalanadi.
- Kombinatsiya bosilganda tugma **yutilmaydi** (`PassThrough`) — bu usulda OS uni
  imkon qadar o'ziga qoldiradi.

## Oqibatlar

- `Alt+Shift` endi Windows'ning o'z til almashtirgichi bo'lib qoladi — vosita bilan to'qnashmaydi.
- `Ctrl+Alt` jismoniy signal ayrim til layoutlarida `AltGr` bilan bir xil (masalan turk
  layoutlarida). Bu layoutlarda `AltGr+Y` harfi bilan vosita tugmasi bitta hodisadan
  kelishi mumkin — bu kam ehtimollikli xavf sifatida hujjatlashtiriladi; keyingi qadamda
  hotkey config orqali sozlanishi rejalashtirilgan.
- Dastur ochilganda foydalanuvchiga konsolda tugma `Ctrl+Alt+Y` sifatida ko'rsatiladi
  (tray menyusi — T7 da shu tugma orqali ishlaydi).

## Muqobillar

- **`Alt+Shift` saqlash**: to'qnashuv foydalanuvchi his qiladigan darajada haqiqiy.
- **`Ctrl+Shift+U`** (boshqa o'zbek vositalari uslubi): `Ctrl+Shift` ham ko'p joylarda
  layout almashtirgich — xuddi shu xavf.
- **`Scroll Lock`**: ko'p zamonaviy klaviaturada yo'q.

`Ctrl+Alt+Y` tanlandi, chunki u Windows'da tizim darajasida biriktirilmagan kombinatsiya va
yodlash qulay.
