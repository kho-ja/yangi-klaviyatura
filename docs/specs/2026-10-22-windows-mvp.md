# Windows: to'liq ishlaydigan klaviatura yordamchisi

**Sana:** 2026-10-22 · **Holat:** `ready-for-agent` · **Platforma:** faqat Windows (qolganlari keyin)

## Problem Statement

2027-yil 22-apreldan o'zbek lotin yozuvida `o'` → `ö`, `g'` → `ğ`, `sh` → `ş`, `ch` → `ç`
qo'llaniladi. Foydalanuvchi eski yozuvda yozishni davom ettirmoqchi (tezroq, tabiiyroq),
lekin yangi alifbo talab qiladi.

Mavjud yechimlar yetishmaydi:

- **yangicha-alifbo** — faqat Windows, konvertatsiya faqat probel (so'z chegarasi)dan keyin
  ko'rinadi, yoqish/o'chirish qiyin, lug'ati litsenziyasiz manbadan olingan.
- **Savodxon** — alohida dastur, Windows'da o'rnatish xavfsizlik ogohlantirishlari bilan.
- **Espanso** — ko'p sozlash, o'z tili hissi yo'q, bir tugma bilan yoqib-o'chirilmaydi.
- **TSF/IME** — ko'pchilikda yo'q.

Foydalanuvchining ehtiyojlari: **darhol** konvertatsiya (kechikishsiz), **qaytarish**
(natija yoqsa — bir bosishda bekor qilish), **qo'lda kiritilgan matnni himoya qilish**
(foydalanuvchi o'zi apostrof qo'ygan bo'lsa, vosita uni tegmasin), **bir tugma bilan
yoqish/o'chirish**, **OS til ro'yxatida ko'rinish**, va **antivirus ogohlantirmasdan
o'rnatilish**.

## Solution

Windows uchun fon dasturi (daemon), u:

1. **Aniq qoidalarni darhol** qo'llaydi: `o'` → `ö`, `g'` → `ğ` (mexanik, istisnosiz —
   qonun OʻRQ-1184 va ADR-0003 bo'yicha).
2. **Qaror qatlamini so'z chegarasida** ishlatadi: tashlab yozilgan tutuq belgisini tiklaydi
   (`ozbek` → `özbek`) va `sh`/`ch` → `ş`/`ç` qarorini qabul qiladi (faqat lug'atda tanilgan
   so'zlarda, xorijiy so'zlarga tegmaydi). Qaror kichik bigram model + lug'at asosida.
3. **Har bir avtomatik tahdirni qaytarishga imkon beradi**: `backspace` avtomatik to'g'rilgan
   so'zni asl holatga qaytaradi.
4. **Foydalanuvchi qo'lda tegilgan matnni himoya qiladi**: kursor bilan orqaga borib
   kiritilgan belgilar qayta konvertatsiya qilinmaydi.
5. **Bir tugma bilan yoqiladi** (`Ctrl+Alt+Y`) va tray ikonkasi orqali boshqariladi.
6. **OS til ro'yxatida ko'rinadi** — Windows Text Services (TSF) orqali ro'yxatdan
   "O'zbek (Yangi)" tanlanadi.
7. **Antivirus ogohlantirmaydi** — imzolangan binary, to'liq versiya ma'lumotlari, kod
   imzosi (code signing) va ochiq kod.

## User Stories

### Konvertatsiya

1. As an o'zbek tilida yozuvchi, I want `o'` yozganimda `ö` darhol paydo bo'lishini, so that I
   yangi alifboga o'tishda oniylikni yo'qotmayman.
2. As an o'zbek tilida yozuvchi, I want `g'` yozganimda `ğ` darhol paydo bo'lishini, so that
   men to'g'rilashni kutib turmayman.
3. As an o'zbek tilida yozuvchi, I want apostrofni tushib qoldirsam, so that so'z oxirida
   `ozbek` → `özbek` ko'rinishini avtomatik to'g'rilsin.
4. As an o'zbek tilida yozuvchi, I want apostrofni tushib qoldirishda to'g'rilangan so'z
   bosh harf bilan yozilgan bo'lsa ham, so that jumlaning boshi ham to'g'ri chiqsin.
5. As an o'zbek tilida yozuvchi, I want `sh`/`ch` so'z oxirida `ş`/`ç` ga aylansin, so that
   `shahar` → `şahar` bo'lsin.
6. As an o'zbek tilida yozuvchi, I want `sh`/`ch` faqat so'z oxirida aylansin, so that
   `shell` `şell` bo'lib qolmasin.
7. As an dasturchi, I want inglizcha so'zlar tegilmagan holda qolishini, so that kod yozishim
   buzilmasin.
8. As an o'zbek tilida yozuvchi, I want qisqa so'zlar (`o'z`, `g'oya`) ham to'g'rilsin, so that
   ular ham yangi yozuvda bo'lsin.
9. As an o'zbek tilida yozuvchi, I want uzun so'zlar (`to'g'rilashining`) ham to'g'rilsin, so
   that so'z uzunligi natijaga ta'sir qilmasin.
10. As an o'zbek tilida yozuvchi, I want so'z oxiridagi tinq belgisi (`?`, `.`, `!`) ham so'zni
    yakunlashi, so that konvertatsiya kechikmasin.
11. As an o'zbek tilida yozuvchi, I want boshqa tillardagi apostrof (`‘`, `’`, `ʻ`, `ʼ`)
    ham tan olinishi, so that boshqa dasturlardan ko'chirilgan matn ham to'g'rilsin.
12. As an o'zbek tilida yozuvchi, I want natija hech qachon oraliq eski yozuvni ko'rsatmasin
    (`o'zbek` emas, to'g'ridan-to'g'ri `özbek`), so that matn ko'zga tekkislamasin.

### Qaytarish va qo'lda kiritilgan matnni himoya qilish

13. As an o'zbek tilida yozuvchi, I want avtomatik to'g'rilgan so'zni `backspace` bosib
    asl holatga qaytara olsam, so that xatoni darhol tuzatay.
14. As an o'zbek tilida yozuvchi, I want `backspace` qaytarishdan keyin ham oddiy o'chirish
    vazifasini bajarsin, so that men odatdagidek ishlayveray.
15. As an o'zbek tilida yozuvchi, I want kursor bilan orqaga borib qo'ygan apostrof
    avtomatik `ö` ga aylantirilmasin, so that men o'z xohishimni belgilay olay
    (masalan `yo'l`).
16. As an o'zbek tilida yozuvchi, I want kursor bilan orqaga borib yozgan matn qayta
    konvertatsiya qilinmasin, so that men o'z yozuvimni nazorat qilay.
17. As an o'zbek tilida yozuvchi, I want boshqa dasturda (chat, terminal, IDE) yozganim ham
    bir xil ishlasin, so that men dasturdan o'tmay turib to'g'rtay.
18. As an dasturchi, I want `Ctrl`/`Alt` bilan birgalikda bosilgan tugmalar konvertatsiyaga
    tegilmasin, so that ilova shortcut'lari buzilmasin.

### Boshqaruv (yoqish/o'chirish)

19. As an foydalanuvchi, I want `Ctrl+Alt+Y` bosib vositani bir zumda o'chirsa va yana bosib
    yoqsa, so that boshqa ishlarda xalq bo'lmasin.
20. As an foydalanuvchi, I want tray ikonkasi ko'rinib tursin, so that vosita holatini
    ko'rib turishim mumkin bo'lsin.
21. As an foydalanuvchi, I want tray menyusidan konvertatsiyani o'chirish (faqat aniq
    qoidalar qolsa), so that model yoqsa faqat asosiy qoidalar ishlaydi.
22. As an foydalanuvchi, I want tray menyusidan vositani to'liq o'chirish, so that u
    kompyuterdan to'liq chiqib ketsin.
23. As an foydalanuvchi, I want vosita Windows bilan birga ishga tushsin, so that uni
    qo'lda yoqishim kerak bo'lmasin.

### OS bilan integratsiya

24. As an o'zbek tilida yozuvchi, I want `Win+Space` ro'yxatida "O'zbek (Yangi)" ni ko'rsam,
    so that men klaviatura tilini taniyotgandek boshqaray.
25. As an o'zbek tilida yozuvchi, I want boshqa klaviatura tiliga o'tsam, o'zbek tilim
    saqlanib qolsin, so that har gal qayta ulashmasin.
26. As an dasturchi, I want vosita Windows til ro'yxatida **rasmiy** ko'rinishini, so that
    antivirus uni klavlogger deb gumon qilmasin.

### Ishonch va tarqatish

27. As an foydalanuvchi, I want o'rnatishda antivirus ogohlantirmasin, so that men
    o'rnatishdan qo'tmayman.
28. As an foydalanuvchi, I want dastur haqida ochiq ma'lumot bo'lsin (koding, litsenziya,
    nima qiladi), so that men ishonchli yondashay.
29. As an foydalanuvchi, I want dastur faqat klaviatura bilan ishlasin (tarmoq, fayl tizimi
    yo'q), so that maxfiylik buzilmasin.
30. As an foydalanuvchi, I want dastur tarmoqqa ulanmasin, so that u yashirin faoliyat
    ko'rsatmasin.

### Sifat va tezlik

31. As an foydalanuvchi, I want konvertatsiya sezilmaydigan tezlikda bo'lsin (belgi bosilgan
    zahoti), so that yozish sekinlashmasin.
32. As an foydalanuvchi, I want so'z oxiridagi to'g'rilash model hisobiga 1 ms dan tez
    bo'lsin, so that bo'shliq bosilganda kutilish bo'lmasin.
33. As an foydalanuvchi, I want eski kompyuterda ham ishlasin, so that model kichik bo'lsin
    (10 MB dan kichik).
34. As an foydalanuvchi, I want vosita xotirada kam joy olsin, so that boshqa dasturlar
    sekinlashmasin.

### Ma'lumot va litsenziya

35. As an foydalanuvchi, I want lug'at va model faqat o'zbekcha ochiq manbalardan yig'ilsin
    (CC BY-SA), so that dastur huquqiy toza bo'lsin.
36. As an foydalanuvchi, I want dastur manbalari ochiq bo'lsin, so that men va boshqalar
    tekshirishim mumkin bo'lsin.
37. As an foydalanuvchi, I want o'zbek tilidagi ogohlantish va sozlamalar, so that men
    dasturni o'z tilimda boshqaray.

## Implementation Decisions

### Qatlamlar

- **`core`** — aniq qoidalar. Tashqi bog'liqliksiz, OS'ga bog'liq emas. Qoida **mexanik va
  istisnosiz**: har qanday `o'`/`g'` → `ö`/`ğ`. Kirishdagi 9 ta apostrof variantining barchasi
  qabul qilinadi. Chiqishda apostrof **saqlanadi** (o'g' holatidan tashqari belgilar uchun) —
  masalan `ma'lum` o'zgarmaydi.
- **`engine`** — qaror qatlami (OS'ga bog'liq emas). Joriy so'z holati, nomzodlar, model
  balli, minimal tahrir, qaytarish (undo), qo'lda kiritilgan matnni himoya qilish.
- **`daemon-windows`** — platforma qatlami. **Qaror qabul qilmaydi**: belgarni yig'adi va
  `Output` buyruqlarini bajaradi. `unsafe` faqat shu yerda.
- **`spike`** — o'lchash vositasi (throwaway). Mahsulotga bog'liq emas: o'lchov **jo'natiladigan**
  engine qarorini o'lchashi kerak (hozirgi holatda — o'z qarorini o'lchaydi, bu tuzatiladi).

### Konvertatsiya qoidalari

- **Mexanik qoida** darhol: `o'` → `ö`, `g'` → `ğ`. ADR-0003. Bu qatlam model yoki lug'at
  talab qilmaydi, shuning uchun kechikish yo'q va xato chiqmaydi.
- **So'z chegarasidagi qaror** faqat ikki holatda: (a) tutuq belgisi tushib qoldirilgan
  (`ozbek` → `özbek`), (b) `sh`/`ch` → `ş`/`ç`. Ikkalasi ham lug'at + bigram model bilan
  hal qilinadi; qaror **lug'atda tanilgan so'zlarda** qabul qilinadi, xorijiy so'zlarga
  tegilmaydi.
- **Katta harf** qarorni buzmaydi: nomzodlar kichik harfda yaratiladi, natija kirishdagi
  katta-kichik harfga qaytariladi (`O'zbek` → `Özbek`, `Shahar` → `Şahar`).
- **So'z tanib olish** hosilalarni ham qamrab oladi: suffix qoidalari orqali asos topiladi
  (`töğrilashining` → asos `töğrilash` lug'atda). Bu uzoq so'zlardagi xatolarni kamaytiradi.

### Qaytarish va qo'lda kiritilgan matnni himoya qilish

- Engine avtomatik tahdirni **tahrirlar ro'yxati** ko'rinishida saqlaydi: asl matn, yangi
  matn va undan keyingi chegara belgisi.
- `backspace` avtomatik tahdirga tegsa (va undan keyin boshqa tugma bosilmagan bo'lsa) —
  asl holat **qaytariladi**, chegara belgisi ham saqlanadi.
- **Kursor harakati** (chap/o'ngga, Home/End) va **`Delete`** joriy so'zni to'xtatadi va
  qoidalar holatini tozalaydi — aks holda eski `o`/`g` eslab qolib, keyingi apostrof
  noto'g'ri joyda konvertatsiya qiladi.
- **Qo'lda kiritilgan apostrof** avtomatik konvertatsiya qilinmaydi: agar belgi kursor
  harakati orqali kiritilgan bo'lsa, qoidalar holati tozalangan bo'ladi va mexanik qoida
  ishlamaydi.

### Boshqaruv

- `Ctrl+Alt+Y` — yoqish/o'chirish (bitta bosilish bitta almashuv; klaviatura takrori
  almashuvni takrorlamasin). *O'zgarish: 2026-10-23 — avval `Alt+Shift` edi, Windows'ning
  til almashtirgichi bilan to'qnashuvi tufayli o'zgartirildi (ADR-0004).*
- Yangi harflarni yozish: `o'` → `ö`, `O'` → `Ö`, `g'` → `ğ`, `G'` → `Ğ` (katta harflar
  Shift bilan yoziladi), `sh`/`ch` → `ş`/`ç` so'z chegarasida. *Qaror ADR-0005: Ctrl+Alt+harf
  kombinatsiyalari ishlatilmaydi (dastur hotkeylari bilan to'qnashuv xavfi); avtomatik bosh
  harf — foydali topildi, kelajakda ixtiyoriy funksiya (T11, standart o'chirilgan).*
- Tray ikonkasi: holat, model yoqish/o'chirish, vositani to'liq to'xtatish.
- Windows bilan birga ishga tushish (autostart).

### OS integratsiyasi

- Asosiy yo'l: **Windows Text Services (TSF)** matn xizmati — til ro'yxatida ko'rinadi va
  antivirustik gumon qilinmaydi. TSF — COM/C++ API, shuning uchun qobiq C++ da, konvertatsiya
  yadrosi esa Rust da (C-ABI orqali chaqiriladi) yoziladi.
- Hook (pastki darajali) qatlami **saqlanadi**: u Windows'da ishlash uchun, TSF
  muvaffaqiyatsiz bo'lsa zaxira sifatida, va Linux/macOS uchun asos sifatida.

### Ma'lumot va litsenziya

- **Lug'at korpusdan quriladi** (O'zbekcha Vikipediya + yangiliklar), chastota ≥ 5
  (`spike build-lexicon` → `lexicon.txt`, 428 368 so'z); bu CC BY-SA 4.0 hosilasi —
  atribut qo'shiladi. Tayyor lug'atdagi iflos kiruvchilar (masalan `oziz`) shu sababdan
  chiqib ketadi; eski yozuv qoldiqlari (`o'`, `g'`) lug'atda uchramaydi.
- **Suffix qoidalari** GPL-3.0 (hunspell `.aff`) faylidan emas, **korpusdan o'zimiz
  hisoblaymiz** (`spike build-suffixes` → `suffixes.txt`, 250 qo'shimcha) — shunda GPL
  majburiyati yo'q. Faqat statistika ishlatiladi: lug'atdagi so'zlarning asos + qo'shimcha
  bo'linishlari.
- **Model** (bigram chastotalari) korpusdan o'qitilgan; CC BY-SA hosilasi sifatida
  hujjatlangan.
- Manbalar, litsenziya, atribut matni va takrorlanuvchi qurish qadamlari: `docs/data.md`.
  Jo'natilmaydi: `uz_UZ.aff`/`.dic` (GPL), litsenziyasiz `uzbek_words.txt`.
- **Zaxira yozish (T6)**: `Shift+X` → `ş`, `Shift+V` → `ç`; `%APPDATA%\YangiKlaviyatura\settings.txt`
  orqali `Shift+A..Z` → `ö/ğ/ş/ç` qilib o'zgartiriladi. Ctrl/Alt bilan ishlamaydi va
  avtomatik so'z-chegarasi qoidasi bilan bir hodisada to'qnashmaydi (ADR-0007).
- **Tray (T7)**: ikonka vosita yoqilganida oddiy, o'chirilganida ogohlantirish ko'rinishida
  yangilanadi. O'ng tugma menyusi o'zbekcha: model qatlamini yoqish/o'chirish va `Chiqish`.
  `Chiqish` hook hamda tray ikonkasini tartibli to'xtatadi.
- **O'rnatish (T8)**: `scripts/install-windows.ps1` administrator talab qilmasdan exe va
  `data/`ni `%LOCALAPPDATA%\YangiKlaviyatura`ga nusxalaydi hamda HKCU `Run` autostart
  yozuvini yaratadi. `scripts/uninstall-windows.ps1` daemon, Run yozuvi, fayllar va
  `%APPDATA%` sozlamalarini tozalaydi. `--pasport` versiya/tuzilishni ko'rsatadi;
  to'liq yo'riqnoma: `docs/install-windows.md`.
- **Imzo (T10)**: EXE pasporti va SHA-256/timestamp/Authenticode tekshiruvli
  `scripts/sign-windows.ps1` tayyor. Ishlab chiqarish sertifikati, publisher reputatsiyasi va
  AV false-positive arizalari infratuzilma ishi; yo'riqnoma/shablon: `docs/signing-windows.md`.
- **Avtomatik bosh harf (T11)**: `%APPDATA%\YangiKlaviyatura\settings.txt` ichidagi
  `auto_capitalize=true` rejimni yoqadi. Standart `false`; yoqilganda faqat boshlang'ich va
  `.`, `!`, `?`, newline'dan keyingi so'z katta qilinadi. Alohida integration test yoqilgan
  rejimda ham oltin misollarni tekshiradi.

### Ishonch va tarqatish

- **Kod imzosi** (code signing) — tarqatishning asosiy omili; imzalanmagan binary AV da
  "klavlogger" gumoni bilan ogohlantiriladi.
- **Versiya ma'lumotlari** (kompaniya, tavsif, versiya) exe ichida — AV shularni tekshiradi.
- Hook qatlamida **faqat** pastki darajali klaviatura hook, sun'iy tugma yuborish, mutex va
  fayl o'qish ishlatiladi — boshqa shubhali API'lar (jarayon o'qish, xotira yozish,
  registry o'zgartirish) **yo'q**.

## Testing Decisions

### Seam'lar

Ikki seam. Kamida bitta bo'lishi yaxshi, lekin platforma qatlamida hozir **0 ta test**
bor va aynan u yerda (injected filtr, modifier gate, kursor, backspace) kuzatilgan
buzilishlar kelib chiqqan.

1. **Engine seam (asosiy)** — `engine` moduli: hodisa ketma-ketligi → `Output` buyruqlari →
   yakuniy ekran matni. Barcha qaror mantiqi shu yerda; platformasiz, oddiy Rust
   testida tekshiriladi. *Mavjud prior art:* 26 ta test allaqachon shu seam'da
   (`crates/engine/src/lib.rs`).
2. **Platform seam (ikkinchi)** — `daemon-windows` dagi **soff funksiya**: klaviatura
   hodisasi → harakat (o'tkazish / yutish / konvertatsiya qilish / tiklash). Win32 API'si
   chaqirilmaydi, shuning uchun Windows'siz test qilinadi.

### Nima qanday tekshiriladi

- **Faqat tashqi xatti-harakat**: ekranda matn qanday ko'rinadi, qanday buyruqlar
  chiqadi. Ichki maydonlarga (holat tuzilmasi, ballar) murojaat qilinmaydi.
- **Ekran simulyatsiyasi** yordamchi: buyruqlarni ekranga qo'llab, natijani matn bilan
  taqqoslash (masalan, "ozbek " → "özbek ", `backspace` → "ozbek ").
- **Oltin ssenariy**: bir jumla kirish → kutilgan yakuniy matn (fayldan o'qiladi — konsol
  kod sahifasi belgilarni buzadi).
- **Qaror matritsasi**: har bir qoida (`o'`, `g'`, `sh`, `ch`) uchun alohida hollar:
  to'g'ri, noto'g'ri, xorijiy so'z, katta harf, apostrof variantlari.
- **Platform seam testlari**: injected event filtrlanadi; `Ctrl`/`Alt` bilan tugma
  konvertatsiyalanmaydi; navigatsiya tugmalari so'zni to'xtatadi; `backspace` avval
  so'zdan keyingi probelni (chegara belgisini) o'chiradi, keyin so'zni qaytaradi
  (undo), keyin oddiy o'chirishga o'tadi; `Ctrl+Alt+Y` bir bosilishga bitta marta almashadi.
- **Sifat mezoni** (olchov jo'natiladigan engine ustida): precision ≥ 98 % — yangiliklar
  korpusida, mustaqil holda o'lchanadigan (treyningdan ajratilgan) to'plamda. Recall
  kuzatuv uchun. **O'lchov qaysi kodni o'lchashi tekshiriladi** — spike o'z qarorini emas,
  **jo'natiladigan engine** qarorini o'lchashi kerak.
- **Reproduksibilitet**: bir xil kirish → bir xil natija; tasodifiy son ishlatilmaydi.

## Out of Scope

- **macOS, Linux, Android, iOS** — keyingi bosqich (foydalanuvchi qarori: birinchi
  Windows mukammal bo'lsin). Core va engine o'zgarmaydi — faqat yangi platforma qatlami
  qo'shiladi.
- **Rasmiy texnik standart** (Vazirlar Mahkamasi, ~2026-12-21) — tayyor bo'lgach, unga
  moslashuv. Standart `yo'l`/`yo'q` uchun apostrofni saqlashni talab qilsa, qoida
  switch orqali o'zgaradi.
- **`c` harfi** — yangi alifboda `c` yo'q (faqat `ç`); xorijiy so'zlardagi `c` ning
  taqdiri rasmiy standartga bog'liq.
- **To'liq IME tajribasi** (avtomatik to'ldirish, tanlov ro'yxati) — bu konvertatsiya
  vositasi, IME emas.
- **Kod imzosining o'zi** (sertifikat xarid qilish) — infratuzilma ishi; kod tayyor
  bo'ladi, imzolash jarayoni keyin.
- **Mobil IME va iOS klaviatura extension** — 2027+.

## Further Notes

- **Tadqiqot natijalari** `docs/research/` da: til tanlovi (Rust), mavjud yechimlar
  tahlili, korpuslar, qonun tahlili, model bahosi.
- **Qarorlar** `docs/adr/` da: daemon+tray, `sh`/`ch` avtomatik, mexanik qoida.
- **Terminlar** `GLOSSARY.md` da.
- **Model o'lchov natijalari** (spike): apostrof 99.50 %, `sh`/`ch` ≈100 %, 10 030 ingliz
  so'zida 0 xato; model 4.53 MiB, qaror 5 µs/so'z.
- **Qaytarish (undo)** ishlaydi: `o'zbek ` da 1-backspace faqat probelni o'chiradi,
  2-backspace so'zni asl holatiga qaytaradi. T3 (#6) yopildi; sifat o'lchovi —
  `docs/eval/2026-10-26-t4.md` (68 misol, 98% bar test sifatida).
- **Antivirus**: `SetWindowsHookEx` + `SendInput` klavlogger imzosiga o'xshaydi; TSF
  qatlami bu muammoni yechadi, imzo esa vaqtincha yechim.
- **Kod imzosi** uchun sertifikat — tarqatishdan oldin.
