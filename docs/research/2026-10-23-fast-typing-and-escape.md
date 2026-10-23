# Research: tez harf yozish mexanizmlari va escape hatch usullari

**Date:** 2026-10-23
**Sources:** primary only — learn.microsoft.com (KBD tables, Win32 docs), autohotkey.com/docs, espanso.org/docs, help.keyman.com, github.com/rime/home wiki, help.libreoffice.org, open-source repos (README/source). Barcha dalillar ushbu sahifalardan olingan; primary manba bilan to'liq tasdiqlanmagan holatlar **UNVERIFIED**. Iqtiboslar asl tilda (English) beriladi, izohlar o'zbekcha.

## 1. Savol va kontekst

- **Tezlik:** `ö/ş/ç/ğ` hozir 2-3 bosish (`o` keyin `'`). Apostrof harfdan keyin kelishi shart. Ctrl+Alt+harf rad etilgan.
- **Escape hatch:** foydalanuvchi `o'clock` yozsa — mexanik qoida uni `öclock` qilib qo'yadi
  (`o'` juftligi darhol `ö`ga almashadi). Mavjud vositalar «raw, konvertatsiya qilma»
  ishorasini qanday beradi?

Har bir mexanizm uchun: (a) gesture, (b) LL-hook daemon bilan mosligi, (c) manba URL.

---

## 2. Usul 1 — maxsus harflarni tez yozish

### 2.1. Turkish Q — direct keys (Windows rasmiy layout)

Base layer KBD table manbasi: `ğ` = US `[` o'rnida, `ü` = US `]` o'rnida, `ş` = US `;` o'rnida, `ö` = US `,` o'rnida, `ç` = US `.` o'rnida. Shift kapital versiyasini beradi. AltGr qatamida faqat belgilar va dead keys (`^ ¨ ´ ` ~`).

- **Bizga moslik:** yangi o'zbek harflari turkchadan olingani uchun to'liq mos. Bunday layout **optional yordamchi mahsulot** bo'lib o'rnatiladi: layout harfni chiqaradi, daemon faqat konvertatsiyani bajaradi. Zaif tomoni: foydalanuvchi fizik joyni qayta o'rganish kerak (inglizcha `,`/`.`/`;`/`[` o'rinlari o'zgaradi).
- **Manba:** https://learn.microsoft.com/en-us/globalization/keyboards/kbdtuq.html

### 2.2. Turkish F — direct keys, boshqa joylar

Xuddi shu harflar **boshqa fizik joylarda**: `ğ` (G dan keyin), `ü` (A dan keyin), `ö` (J dan keyin), `ş` (Y dan keyin), `ç` (C dan keyin). Shift bilan kapital. AltGr qatamida dead keys.

- **Manba:** https://learn.microsoft.com/en-us/globalization/keyboards/kbdtuf.html

### 2.3. Romanian (Standard) — SR 13392: direct + dead key kombinatsiyasi

Ruminiyaning rasmiy layouti (SR 13392-2). Direct tugmalar: `ă` = US `[` o'rnida, `î` = US `]` o'rnida, `â` = US `\` o'rnida, `ș` = US `;` o'rnida, `ț` = US `'` o'rnida. Shift bilan barchasi kapital. AltGr qatamida **12 ta dead key** bor.

Ikkita yo'l bir layoutda:

- Tez yo'l = **direct tugma** bosish.
- Universal yo'l = **dead key + harf** (har qanday harf-diakritik kombinatsiyasi yoziladi).

- **Bizga moslik:** eng yaxshi model. Bizning 4 harf (ö/ş/ç/ğ) to'liq qoplanadi.
- **Manba:** https://learn.microsoft.com/en-us/globalization/keyboards/kbdrost.html

### 2.4. Windows dead key API darajasi (`WM_DEADCHAR`, `ToUnicodeEx`)

learn.microsoft.com «Keyboard Input Overview» hujjatida dead key oqimi tavsiflangan: ketma-ket `WM_KEYDOWN → WM_DEADCHAR → WM_KEYUP → WM_KEYDOWN(letter) → WM_CHAR`. Agar keyin harf diakritik bilan birlashmasa, **ikkita `WM_CHAR`** chiqariladi (birinchisi diakritik, ikkinchisi harf) — ya'ni dead key «o'zini» (diakritikani) chiqarib qo'yadi.

`ToUnicodeEx` hujjatida:

- Return value `< 0` — bu **dead key** belgisi (LL hook'da aniqlash uchun foydali).
- Muhim ogohlantirish: `ToUnicodeEx` **kernel-mode keyboard buffer holatini o'zgartiradi** — «This state-change affects dead keys, ligatures, Alt+Numeric keypad key entry». Bizda uni faqat o'qish uchun ishlatsak, layoutning dead key holatini tasodifan buzish mumkin — bu allaqachon repo'da ma'lum risk.

- **Bizga moslik (emulyatsiya variantida):** LL hook bilan «apostrof = dead key» modelini emulyatsiya qilish mumkin. Holat mashinasi 2.5-bo'limdagi Keyman modeliga o'xshaydi.
- **Manbalar:** https://learn.microsoft.com/en-us/windows/win32/inputdev/about-keyboard-input ; https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-tounicodeex

### 2.5. Keyman `deadkey()` — invisible placeholder

Keyman klaviatura tili hujjatidan:

> «The **deadkey()** or **dk()** statement lets you program an invisible placeholder variable into the output of a rule, which can then be matched by future rules. ... While Keyman deadkeys arose from the concept of deadkeys in Windows, they are considerably more flexible.»

Muhim davranish:

> «Deadkeys are however **ephemeral**. When the user moves to another text field or uses the mouse or cursor keys to navigate in the current text field, the deadkey buffer will be reset.»

Backspace bilan juftlikni o'chirish ham rasmiy qoidada:

```
dk()* any(char) dk()* + [K_BKSP] > nul
```

- **Bizga moslik:** algoritmik model (layoutga bog'lanmagan): `o` bosilganda **invisible state** saqlash, keyingi `'` kelganda `ö` chiqarish; boshqa tugma kelganda `o` ni chiqarib ketish (Windows'ning ikkita `WM_CHAR` modeli bilan aynan). Backspace harf+diakritik juftlikni birga o'chiradi.
- **Manba:** https://help.keyman.com/developer/language/reference/deadkey

---

## 3. Usul 2 — konvertatsiyani bostirish (escape hatch)

### 3.1. AutoHotkey v2: `Suspend` + `#SuspendExempt` + `#HotIf`

- **Toggle gesture:** `Suspend` ON bo'lganda hotkey/hotstring o'chiriladi, lekin **exempt** hotkey ochiq qoladi:

  > «An exempt hotkey/hotstring will remain enabled even while suspension is ON. This allows suspension to be turned off via a hotkey.»

  Rasmiy misol (aynan `Ctrl+Alt+S`):

  ```ahk
  #SuspendExempt
  ^!s::Suspend  ; Ctrl+Alt+S
  #SuspendExempt False
  ```

- **Per-app:** `#HotIf WinActive(...)` — hotkey faqat belgilangan oynada ishlaydi:

  > «When a mouse or keyboard hotkey is disabled via #HotIf, it performs its native function; that is, it passes through to the active window as though there is no such hotkey.»

- **Bizga moslik:** juda yaxshi. LL hook'da bu (a) global mode flag; (b) oyna (title/exe) filtri bilan per-app; (c) o'chirilgan holatda ham toggle hotkey **ishlashi kerak** — bu kafolat AHK'nin `#SuspendExempt` mexanizmidan olingan.
- **Manbalar:** https://www.autohotkey.com/docs/v2/lib/Suspend.htm ; https://www.autohotkey.com/docs/v2/lib/_HotIf.htm

### 3.2. Espanso: `toggle_key` double-press, `filter_exec/filter_title`, `undo_backspace`

- **Double-press toggle:** rasmiy hujjatdan:

  > «When double pressed, the Toggle Key disables Espanso, preventing any expansion. Double-pressing Alt again will re-enable it.»

  2.1.2 dan boshlab default `toggle_key: OFF`.
- **App-specific config (regex filtri):** oyna / process nomi / class bo'yicha regex — rasmiy misol:

  ```yaml
  # config/telegram.yml
  filter_exec: Telegram
  enable: false
  ```

  `filter_title` bilan browserdagi sayt darajasida ham filtrlanadi (misolda `YouTube` sarlavhali oynada `enable: false`).

- **Backspace escape:** `undo_backspace` (default **true**):

  > «When enabled, espanso automatically "reverts" an expansion if the user presses the Backspace key afterwards.»

  `backspace_limit` (default 5) — kengaytma orqaga qaytarilganda espanso nechta belgi o'chirishini belgilaydi.

- **Bizga moslik:** uchala mexanism mos: (a) double-tap modifikator toggle — oson; (b) per-app `enable: false` filtri — oson; (c) `undo_backspace` bizdagi backspace-undo g'oyasi bilan bir xil.
- **Manbalar:** https://espanso.org/docs/configuration/options/ ; https://espanso.org/docs/configuration/app-specific-configurations/

### 3.3. Microsoft Pinyin IME: Shift = Chinese/English mode switch

learn.microsoft.com «Simplified Chinese IME» hujjatidan:

> «You can switch between Chinese and English input modes by selecting the **Shift key** or selecting the input mode icon in the tray. The icon changes to 中 for Chinese input and 英 for English input.»

Qo'shimcha rasmiy sahifalar: **Key configuration** (barcha shortcut'lar sozlanadi), **IME default modes** (har app uchun default rejim eslab qolinishi). Wubi IME'da ham xuddi shu Shift mexanizmi bor.

- **Gesture:** **Shift tap** (bosilgan + qo'yilgan, hech qanday boshqa tugma aralashmasdan) — butun rejim almashadi.
- **Bizga moslik:** o'rta. LL hook'da uni emulyatsiya qilish mumkin, lekin Shift harf katta-kichigini almashtiradigan tugma: tap va Shift+harf kombinatsiyasini ajratish kerak — tap vaqtini kuzatish + tabiiy tap ekanini (keyin boshqa tugma bosilmagani) tekshirish.
- **Manba:** https://learn.microsoft.com/en-us/globalization/input/simplified-chinese-ime

### 3.4. Rime (Weasel / Squirrel): per-gesture switch + per-app + regex

Rasmiy CustomizationGuide'dan uch mexanizm:

- **Per-gesture (`ascii_composer/switch_key`):** `Caps_Lock / Shift_L / Shift_R / Control_L / Control_R` uchun qiymatlar:
  - `commit_code`: hozirgacha kiritilgan **kod** commit qilinib, ascii (inglizcha) rejimga o'tadi;
  - `commit_text`: hozirgi **tanlangan matn** commit qilinib, ascii rejimga o'tadi;
  - `inline_ascii`: vaqtinchalik ascii rejim, Enter bilan qaytadi;
  - `noop`: o'sha kalit rejimni o'zgartirmaydi.
- **Per-app (`app_options`):** rasmiy misol (Weasel 0.9.16+ / Squirrel 0.9.9+):

  ```yaml
  app_options/gvim.exe:
    ascii_mode: true
  ```

- **Regex auto-recognize (`recognizer/patterns`):** rasmiy misol:

  ```yaml
  recognizer/patterns/rime123: "^rime[0-9]+$"
  ```

  Bu patternga mos kiritilgan matn **avtomatik ascii** rejimda qoladi — ya'ni matn shabloni «bu raw bo'lsin» degan ishora bo'la oladi.
- **Bizga moslik:** o'rta. Per-app bizda oyna filtri bilan allaqachon bor. `recognizer/patterns` g'oyasi qiziqarli: bizda `o'` keyin inglizcha harf/pattern kelsa konvertatsiya qilmaslik mumkin — bu implementation darajasida limit bo'la oladi.
- **Manba:** https://github.com/rime/home/wiki/CustomizationGuide

### 3.5. Keyman: `if()/set()/save()/reset()` variable stores

Keyman klaviatura tilida **variable store** orqali hotkey bilan konvertatsiyani darhol o'zgartirish mumkin. Rasmiy misol (aynan Ctrl+Alt+\\):

```
store(opt3) '0'
if(opt3='1') + [CTRL ALT "\"] > set(opt3='0')
if(opt3!='1') + [CTRL ALT "\"] > set(opt3='1')
```

Hujjatdan:

- `set()`: dinamik o'tkazuvchi; `save()`: **«becomes the default value for future use»** (keyingi sessiyalar uchun saqlanadi); `reset()`: default qiymatga qaytaradi.
- Hujjatdagi misolda hotkey **faqat bitta qoidani** o'zgartiradi: `if(opt1='1') + '$' > '£'`.

- **Bizga moslik:** juda yaxshi. LL hook'da bir global flag emas, **bir necha alohida flag**: masalan `o'→ö` o'chirilgan, `sh→ş` ishlaydi — har conversion alohida state machine bilan.
- **Manba:** https://help.keyman.com/developer/language/guide/variable-stores

### 3.6. LibreOffice Writer: `Ctrl+Z` istisno listesiga qo'shadi (`AutoInclude`)

Rasmiy help hujjatidan (**Exceptions tab**):

> «AutoInclude: Adds autocorrected abbreviations or autocorrected words that start with two capital letters to the corresponding list of exceptions, **if the autocorrection is immediately undone by pressing CommandCtrl+Z**.»

Bu juda muhim mexanizm: **Ctrl+Z** konvertatsiyadan keyin **darhol** bosilsa — so'z istisno listesiga qo'shiladi. Ya'ni undo bir so'z uchun emas, undan keyin ham istisno ishlaydi.

Boshqa istisno mexanizmlari o'sha sahifada:

- **Abbreviations** (keyin kapital kelmagan) — qisqartma istisnolari.
- **Words with TWo INitial CApitals or sMALL iNITIAL** — maxsus harf naqshlari istisnolari (PC, eBook misollari).
- **Options tab:** «No corrections are made to entries found in an applicable spelling dictionary.» — lug'atda bor so'zlar **umuman** qayta ishlanmaydi. Ya'ni «istisno = lug'at» modeli.

- **Bizga moslik:** juda yaxshi. Bizda allaqachon backspace-undo bor. Keyingi qadam: undan keyin so'z **istisno listiga** (user whitelist) qo'shiladi — aynan AutoInclude uslubi.
- **Manba:** https://help.libreoffice.org/latest/en-US/text/shared/01/06040300.html

### 3.7. Word: AutoCorrect istisno mexanizmlari

- Word AutoCorrect Options: File > Options > Proofing > **AutoCorrect Options** (rasmiy maqola: «Turn AutoCorrect on or off in Word»).
- Rasmiy maqolada tablari tavsiflangan: **AutoCorrect tab** (exceptions, first-letter, «Replace text as you type»).
- Ctrl+Z «Stop Automatically Correcting» mexanizmi **UNVERIFIED** (bloglardagi eslatma kelib, MS primary hujjatda topilmadi).
- **Manba:** https://support.microsoft.com/en-us/word/turn-autocorrect-on-or-off-in-word

### 3.8. YangiAlifbo — o'zbekcha konvertor (MIT)

Rasmiy repo README'dan: https://github.com/BilolbekYoldoshxojayev/yangicha-alifbo

- **Toggle:** `Ctrl+Shift+U` yoqish/o'chirish.
- **Rejim:** **Qat'iy** (faqat lug'at/morfologiya tasdiqlagan so'z o'zgaradi) va **Aggressiv** (filtrdan o'tgan har qanday so'z).
- **User listlari:** `%AppData%\YangiAlifbo\user_whitelist.txt` / `user_blacklist.txt` (har qatorda bir so'z).
- **Ingliz filtri:** 10 057 ta so'z (`show`, `push`, `switch`, `catch`) lug'ati — ularga konvertatsiya qilinmaydi.
- **Apostrof-holat:** «Tutuq belgisi ajratgan `s'h` / `c'h` (Is'hoq, mus'haf, as'hob) hisobga olinmaydi.» — so'z ichidagi apostrof = old-orthography marker.
- **Per-program o'chirish:** terminal/IDE (cmd, PowerShell, Windows Terminal, VS Code, VS, Git Bash, WSL) va parol maydonlarida konvertatsiya o'chirilgan (ES_PASSWORD, UI Automation IsPassword). Admin prosesslarida UIPI limiti bor.
- **Bizga moslik:** aynan bizdagi daemon vazifasiga o'xshaydi; bir nechta escape hatch usuli birlashtirilgan (toggle + per-app + filtrlar).
- **Manba:** https://github.com/BilolbekYoldoshxojayev/yangicha-alifbo (README.md)

---

## 4. LL-hook daemon engine'iga mos mexanizmlar (qiyinlik bahosi)

Bizdagi engine: `WH_KEYBOARD_LL` + `SendInput`. Repoda **allaqachon bor** bo'lgan mexanizmlar belgilangan.

| # | Mexanizm | Gesture | Moslik | Qiyinlik |
|---|----------|---------|--------|---------|
| 1 | Global raw mode toggle hotkey (`#SuspendExempt` modeli: toggle hotkey o'chirilganda ham ishlaydi) | Ctrl+Alt+S / Ctrl+Shift+U | juda yaxshi; repoda bor (YangiAlifbo ham) | **oson** |
| 2 | Per-app oyna filtri (`#HotIf` / espanso `filter_exec` / Rime `app_options` modeli) | — (avtomatik) | juda yaxshi; repoda bor | **oson** |
| 3 | Ingliz so'z filtri + `s'h`/`c'h` apostrof ichida blokirovka (YangiAlifbo modeli) | — (avtomatik) | juda yaxshi; repoda bor | **oson** |
| 4 | **Shift-tap** vaqtinchalik raw mode (MS Pinyin modeli) | Shift tap | juda yaxshi UX; tap aniqlash diqqat talab qiladi | **oson/o'rta** |
| 5 | **Double-tap modifikator** toggle (espanso `toggle_key` modeli) | Shift×2 / Alt×2 | yaxshi; double-tap aniqlash kerak | **oson/o'rta** |
| 6 | Backspace-undo → **istisno listiga qo'shish** (LibreOffice AutoInclude modeli) | Backspace konvertdan keyin | juda yaxshi; istisno = user whitelist | **o'rta** |
| 7 | Regex «avtomatik raw» shabloni (Rime `recognizer/patterns` modeli) | — (avtomatik) | yaxshi; limit sifatida; false positive ehtimol | **o'rta** |
| 8 | Invisible placeholder state machine (Keyman `deadkey()` modeli): `o` hold state, `'` → ö, boshqa key → `o` pass | tabiiy yozish | juda yaxshi; apostrof qaerda bo'lsa ham ishlaydi | **o'rta/qiyin** |
| 9 | Apostrof-dead-key emulyatsiyasi (`WM_DEADCHAR` 2×WM_CHAR modeli, `ToUnicodeEx` bilan aniqlash) | tabiiy yozish | yaxshi; `ToUnicodeEx` buffer state riski | **qiyin** |
| 10 | Direct-key layout mahsuloti (Turkish Q / Romanian SR 13392 modeli, MSKLC) | 1 bosish | daemon bilan parallel; foydalanuvchi o'rganish kerak | **qiyin** (alohida mahsulot sifatida o'rta) |

Izohlar:

- 1–3 repoda allaqachon bor: bajarish kam resurs talab qiladi. Toggle hotkey'ning **o'chirilganda ham ishlashi** tekshirilishi kerak (AHK `#SuspendExempt` invarianti).
- 8-mexanizm LL hook'da state machine sifatida yoziladi: `o` down → state; keyingi `'` → `SendInput(ö)`, boshqa tugma → `o` o'zi yuboriladi. Keyman `deadkey()` ning **ephemeral** xususiyatini ham olamiz: focus/cursor harakatida state reset bo'ladi.
- 9-mexanizm: `ToUnicodeEx` qaytish qiymati `< 0` ni dead-key sifatida aniqlash mumkin. Biroq «This state-change affects dead keys» ogohlantirish bor: real layoutda dead key bo'lsa, uni buzib qo'ymaslik kerak. Xavfsiz variant: o'z emulyatsiyamiz ishlatsak, real layout dead key holatiga tegmaymiz.

---

## 5. Tavsiya — eng yaxshi 2 kombinatsiya

### Tavsiya 1 (asosiy): Shift-tap raw mode + backspace-undo istisno + ingliz filtr

- **Shift tap** → keyingi kirish bir muncha vaqt (masalan N sekund yoki gap tugaguniga qadar) **raw** rejimda (Mexanizm 4, MS Pinyin modeli).
- Backspace-undo yangi so'zni **istisno listiga** qo'shadi — repodagi user_whitelist modelini kengaytirish (Mexanizm 6, LibreOffice AutoInclude modeli).
- Ingliz so'z filtri + `s'h` blokirovka **har doim** faol qoladi (Mexanizm 3, repoda bor).

Uch qatlam bir-birini to'ldiradi: tezlik uchun tap, doimiy xotira uchun istisno, avtomatik himoya uchun filtr. UX: `o'clock` — Shift tap → raw, apostrofda `o` qoladi.

### Tavsiya 2 (keyingi bosqich): «apostrof = invisible dead key» state machine + double-tap toggle

- `o + '` → ö, boshqa har key → `o` o'tadi (Mexanizm 8, Keyman `deadkey()` + Windows 2×WM_CHAR modeli). Yozish tabiiylashadi: apostrof faqat `o` dan keyin kelishi sharti yo'qoladi, xato holatlar kamayadi.
- `Shift×2` (double-tap) → global raw toggle (Mexanizm 5, espanso modeli). `#SuspendExempt` kabi toggle hotkey o'chirilganda ham ishlaydi.
- Fokus o'zgarganda state reset — ephemeral (Keyman atributi).
- Risk: state machine'da maxsus tugmalar (Shift/Backspace/Ctrl kombinatsiyalari) to'g'ri uzatilishi kerak; unit testlar bilan yopiladi.

Umumiy tavsiya: **Tavsiya 1 ni darhol** joriy qilish (repodagi mexanizmlar kengaytiriladi), **Tavsiya 2 ni** alohida branch'da prototype qilib keyin birlashtiriladi. Kelgusida: direct-key layout (2.1/2.3) alohida optional mahsulot sifatida keyinroq.
