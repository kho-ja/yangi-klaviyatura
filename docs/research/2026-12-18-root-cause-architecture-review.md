# Research: `yangi-klaviyatura` Root-Cause Architecture Review

**Date:** 2026-12-18  
**Scope:** Birinchi tamoyillardan (first-principles) ildiz-sabab muhandislik tekshiruvi — (1) Konvertatsiya yadrosi va ma'lumotlar fayllari (`target/release/data/`), (2) Platforma arxitekturasi (Windows TSF, macOS, Linux), (3) Xotira, ishga tushish kechikishi va saqlash arxitekturasi.  
**Sources:** Faqat birlamchi manbalar — repodagi haqiqiy Rust/C++ kod va `target/release/data/` fayllarida o'tkazilgan o'lchovlar (`yangi-klaviyatura-windows.exe --selftest`, `GetProcessMemoryInfo`, `model.bin`/`lexicon.txt`/`uz_UZ.aff` inspeksiyasi) hamda rasmiy hujjatlar (`developer.apple.com`, `learn.microsoft.com`, `wayland.app`, `docs.rs/fst`, `github.com/google/mozc`, `github.com/rime/weasel`, `github.com/ahmetaa/zemberek-nlp`).

---

## 0. Qisqacha xulosa (Executive Summary)

Jonli yozishda kuzatilgan xatolar (`yozib → yözib`, `ozgar`, `ishlavotti`, `yaxshilab`/`yaxshiroq`, `oylamay`/`oyla`, `qoy`, `toöğriladi`) va Windows'dagi og'irlik tasodifiy «lug'atda 5 ta so'z yetishmaydi» muammosi **emas**. Tekshiruv uchta qatlamda **tuzilmaviy (structural) ildiz sabablarni** aniqladi:

| Qatlam | Asosiy ildiz sabablar (Root Causes) | O'lchangan ta'sir |
| :--- | :--- | :--- |
| **1. Engine & Data** | (a) `lexicon.rs` Hunspell `.aff` parseri sarlavha qatorlarini (`SFX A Y 41`), `stripping` (3,830 qoida) va `condition` (13,815 qoida) ni tashlab, 15,458 ta shartsiz suffix (jumladan bitta harf `r`, `b`, `a`, `i` va raqamlar `10`, `41`) yasaydi; (b) `lexicon.txt` chastotasiz `HashSet<String>` bo'lib, 5,476 ta `(o, ö)` to'qnashuv juftligini teng og'irlikda saqlaydi (5,053 tasi `model.bin` da OOV — doim `o` yutadi); (c) `apply_digraphs()` `sh`/`ch` ni faqat `lexicon` da topsa o'giradi (hatto `model.bin` 1,701 marta ko'rgan `özgartirish` ni ham tashlab ketadi); (d) `prev_word_id` `ş`/`ç` ga o'girilgan so'z bilan qidiriladi, `model.bin` esa 97% `sh`/`ch` da — har `ş`/`ç` so'zidan keyin bigram konteksti `None` bo'lib uziladi; (e) `LEXICON_BONUS = 6.0` matematik jihatdan `unigram - oov_floor` (~10.2) dan kichik; (f) bitta-suffixli yechish o'zbek tilining ko'p-qo'shimchali agglyutinatsiyasini (`ish+la+vot+ti`, `yaxshi+la+b`) va og'zaki shakllarni (`-votti`, `-vor`, `-aver`) ko'tara olmaydi. | `ozgar` → `ozgar` (`ozga+r` soxta mosligi), `ozgartirish` → `özgartirish` (`sh` qolib ketadi), `ishlavotti` → `ishlavotti`, `bolyapti` → `bolyapti`, `qoyaver` → `qoyaver`. |
| **2. Platform (macOS / Linux)** | (a) macOS `tap.rs` `KCG_ANNOTATED_SESSION_EVENT_TAP = 1` (aslida `kCGAnnotatedSessionEventTap = 2`, `1` esa `kCGSessionEventTap`), `CGEventPost` ni callback ichidan 0 µs pauzasiz yuboradi, sichqoncha bosishi (`kCGEventLeftMouseDown`) va ilova almashishida `word` holatini tozalamaydi, single-instance lock yo'q — shu sabab Electron/brauzerlarda `KVK_DELETE` + Unicode poygasi va ikki daemon ziddiyati `toöğriladi` kabi dublikat harf hamda `yaxshilab`/`oyla` ni o'tkazib yuborishni keltirib chiqaradi; (b) Linux `evdev + uinput` qattiq US-QWERTY faraz qiladi va `Ctrl+Shift+U` faqat GTK/IBus/Qt da ishlaydi. | `toöğriladi` (poyga / dublikat daemon), fokus/kursor desinxronizatsiyasi sababli jonli yozishda so'zlar o'tkazib yuborilishi, Accessibility/Input Monitoring ishqalanishi. |
| **3. Memory & Startup** | (a) `lexicon.rs:19` `HashSet::with_capacity(1 << 21)` (4,194,304 bucket ≈ 105 MB) ni **ikki marta** — 947k `lexicon.txt` uchun ham, 10k `english_reject.txt` uchun ham ajratadi; (b) `ngram.rs:183` barcha 237,585 `vocab` satrini `word_id` ga qayta `clone()` qiladi; (c) Windows TSF in-proc COM DLL har bir ilova jarayonida (Chrome, VS Code, Notepad, Telegram...) buni alohida yuklaydi va 1.8–2.4 soniya davomida `LOADED_ENGINE = None` bo'lib model o'chiq turadi. | **221.39 MB** Peak Working Set, **282.90 MB** Peak Commit, **1.8–2.4 s** startup — **har bir Windows jarayonida** (10 ta ilova ≈ ~1.8 GB RAM). |

---

## 1-ustun: Konvertatsiya yadrosi ildiz sabablari (Engine & Data Forensics)

### 1.1. Haqiqiy `target/release/data/` ko'rsatkichlari

Tekshirilgan fayllar (`target/release/data/`):
- `lexicon.txt`: **14,114,648 bayt** (13.46 MB), **947,967** unikal so'z (`sh`/`ch` li: 223,789; `ş`/`ç` li: 221,908; `ö` li: 74,207; `ğ` li: 53,613).
- `model.bin`: **4,746,566 bayt** (4.53 MB), `YKNG v1`, `total = 31,503,411`, `min_uni = 5`, `min_bi = 5`, **237,585** unigram (`sh`/`ch` li: 35,855; `ş`/`ç` li: 1,131; `ö` li: 8,930; `ğ` li: 3,866), **628,859** bigram.
- `uz_UZ.aff`: **546,258 bayt**, 19,507 ta `SFX` qatori → `parse_suffixes()` **15,458** ta unikal suffix chiqaradi.
- `english_reject.txt`: **86,354 bayt**, **10,057** ta so'z.

`yangi-klaviyatura-windows.exe --data target/release/data --selftest` natijasi (50 ta kundalik o'zbek so'zi ustida):
- **Xato qolganlar:** `ozgar → ozgar`, `ozgartir → ozgartir`, `ozgartirish → özgartirish` (`sh` o'girilmagan!), `oylavotti → oylavotti`, `qoyaver → qoyaver`, `qoyvor → qoyvor`, `ishlavotti → ishlavotti`, `bolyapti → bolyapti`, `bolvotti → bolvotti`.

### 1.2. 7 ta tuzilmaviy ildiz sabab (aniq kod satrlari bilan)

#### Ildiz sabab #1 — Hunspell `.aff` parserining buzilishi (`crates/engine/src/lexicon.rs:81-122, 139-151`)
`parse_suffixes()` `SFX ` bilan boshlanuvchi **barcha** satrlardan 4-ustunni oladi:
1. Hunspell sarlavha qatorlari (`SFX A Y 41`, `SFX B Y 10`) filtrlashsiz o'tadi → `self.suffixes` ichiga **`"10"`, `"11"`, `"2"`, `"23"`, `"30"`, `"41"`, `"96"` kabi raqamlar** tushadi.
2. `uz_UZ.aff` dagi 19,507 ta qoidadan **3,830 tasi `stripping != 0`** (asos oxiridan harf olib tashlash qoidasi) va **13,815 tasi `condition != .`** (qaysi harfdan keyin qo'shilish sharti) ga ega, barchasi `flag` (qaysi so'z turkumiga tegishli ekani) bilan bog'langan. `lexicon.rs` **uchalasini ham tashlab yuboradi** va 15,458 ta shartsiz qo'shimchani istalgan 3+ harfli so'zga yopishtiradi (`a`, `b`, `i`, `m`, `n`, `r`, `u`, `ar`, `ib`, `oq`, `ri`, ...).
3. **To'g'ridan-to'g'ri oqibat (`ozgar`, `qoyaver`):**
   - `ozgar` `lexicon.txt` da **yo'q**, `özgar` esa **bor** (`EXACT(özgar)`). Lekin `ozga` (korpusdagi `o'zga` xato yozuvi!) `lexicon.txt` da bor va `"r"` `suffixes` ro'yxatida bor → `contains_form("ozgar")` **`SUFFIX(ozga + r) = true`** qaytaradi! Ikkalasi ham `model.bin` da OOV (`None`) bo'lgani uchun ball tenglashadi (`6.0 + (-21.40)`), `task1_candidates()` esa kam apostrofli nomzodni birinchi qo'ygani (`candidate.rs:43`) va `lib.rs:511` qat'iy `score > *bs` ishlatgani uchun **`ozgar` yutadi**.
   - Xuddi shu mexanizm `qoyaver` ni buzadi: `qöyaver` `EXACT`, `qoyaver` esa `SUFFIX(qoy + aver)` → durang → `qoyaver` yutadi.
4. **Ishlash tezligi (CPU):** `contains_form()` har bir lug'atda yo'q nomzod uchun **15,458 ta suffixni chiziqli skanerlaydi**. 4 ta `o`/`g` li so'zda 16 ta nomzod = **247,328 ta `strip_suffix` + `HashSet` tekshiruvi** bitta so'z chegarasida (bu macOS `CGEventTap` 500 ms timeout chegarasiga ham xavf tug'diradi).

#### Ildiz sabab #2 — Chastotasiz (frequency-blind) va shovqinli `lexicon.txt` (`crates/engine/src/lexicon.rs:125-129`, `lib.rs:502-506`)
`lexicon.txt` da **5,476 ta `(o, ö)` to'qnashuv juftligi** mavjud (masalan: `boladi`/`böladi`, `boldi`/`böldi`, `bolgan`/`bölgan`, `bolyapti`/`bölyapti`, `ozga`/`özga`, `qoy`/`qöy`, `soz`/`söz`). Korpusda foydalanuvchilar apostrofni tashlab yozgan (`bolyapti`, `ozga`, `oylab`, `qoy`) xato tokenlar hech qanday chastota chegarasisiz yoki nisbat filtrisiz `HashSet<String>` ga kiritilgan:
- **5,053 ta juftlikda** ham `o`-shakl, ham `ö`-shakl `lexicon.txt` da bor, **ikkalasi ham `model.bin` da OOV**. Har birida natija avtomatik durang → **`o`-shakl (xato) doim yutadi** (`bolyapti`, `bopti`, `boqça`, `biryola`, `boraver*`).
- Yana **36 ta yuqori chastotali so'zda** `ö`-shakl `lexicon.txt` da bor, oddiy `o`-shakl esa faqat `model.bin` da (`organi`=972 vs `örgani`, `joniga`=931 vs `jöniga`, `hop`=447 vs `höp`, `oksidi`=212 vs `öksidi`).

#### Ildiz sabab #3 — `LEXICON_BONUS = 6.0` va `oov_floor` orasidagi matematik nomuvofiqlik (`crates/engine/src/lib.rs:34-39`, `ngram.rs:248-255`)
`lib.rs:36-38` dagi izoh: *«6.0 yetarli: lug'atda topilgan so'z har doim lug'atda yo'q so'zdan ustun bo'ladi»*. Haqiqiy matematika esa boshqacha (`total = 31,503,411`, `BACKOFF = 0.4`):
- `oov_floor() = ln(0.16 / 315,034,110) = -21.4008`
- Eng kichik in-vocab unigram (`count = 5`): `ln(5 / 31,503,411) = -15.6562` (farq = `5.74`)
- `count = 7` bo'lgandayoq `ln(7 / 31,503,411) = -15.3198 > 6.0 + (-21.4008) = -15.4008`!
Ya'ni `model.bin` da atigi 7 marta uchragan (hatto noto'g'ri) so'z `lexicon.txt` dagi to'g'ri, lekin OOV bo'lgan so'zni yengib ketadi. Aksincha, ikkala nomzod ham OOV bo'lsa, `lexicon.txt` dagi bitta shovqinli yozuv +6.0 bilan mutlaq g'olib bo'ladi.

#### Ildiz sabab #4 — `apply_digraphs()` ning ortiqcha qat'iy lug'at sharti (`crates/engine/src/lib.rs:523-543`)
```rust
let known = self.lexicon.as_ref()
    .map(|lex| lex.contains_form(word) || lex.contains_form(&converted))
    .unwrap_or(false);
```
O'zbek matnida `sh` va `ch` `english_reject.txt` (10,057 ingliz so'zi) dan tashqarida deyarli hech qachon noaniq emas (`sh`/`ch` fonetik digraflar, `o`/`g` kabi apostrofli juftlik emas). Hozirgi kod:
- `ishlavotti` ni `lexicon` da topa olmaydi → `sh` o'girilmaydi (`ishlavotti` qoladi).
- Eng yomoni: `ozgartirish` ni `model.bin` (1,701 marta!) orqali **`özgartirish`** ga to'g'rilaydi, lekin `apply_digraphs()` `model.bin` ni tekshirmaydi — faqat `lexicon.contains_form()` ni tekshiradi, u esa `false` → natija **`özgartirish`** (yarim yangi, yarim eski alifbo!).

#### Ildiz sabab #5 — Bigram kontekstining `ş`/`ç` da har safar uzilishi (`crates/engine/src/lib.rs:428-431`)
`finalize_word()` (va `commit_word()`, `lib.rs:312-315`) `self.prev_word_id` ni **`chosen` (ya'ni `apply_digraphs` dan keyingi `ş`/`ç` li shakl)** bilan `model.bin` dan qidiradi:
- `model.bin` dagi 35,855 ta `sh`/`ch` so'zidan faqat 1,131 tasi `ş`/`ç` da (97% `sh`/`ch` da!).
- Masalan: `"yaxşilab"` → `m.id("yaxşilab") == None` (holbuki `m.id("yaxshilab") == Some(6644)`!).
- Oqibat: **har bir `ş` yoki `ç` bor so'zdan keyingi so'z bigram kontekstini butunlay yo'qotadi** (`prev_word_id = None`) va faqat unigramga tushib qoladi!

#### Ildiz sabab #6 — Bitta-suffixli yechish va o'zbek agglyutinatsiyasi (`crates/engine/src/lexicon.rs:143-149`)
O'zbek tili zanjirli agglyutinativ til: `ish + la + vot + ti`, `yaxshi + la + b`, `o'z + gar + tir + ish`, `o'yla + ma + y`, `qo'y + vor + di`.
- `contains_form()` faqat **bitta** qo'shimchani yechadi va og'zaki/so'zlashuv qo'shimchalari (`-votti`, `-vottim`, `-vossan`, `-yapti`, `-vor`, `-aver`) `uz_UZ.aff` (adabiy til) da yo'q.
- Bundan tashqari, `lib.rs:479, 487-488` da foydalanuvchi ikki apostrofli so'zda faqat bittasini yozsa (`tog'riladi` — `g'` bor, `o'` yo'q), `has_apostrophe == true` bo'lgani uchun `task1_candidates()` umuman chaqirilmaydi va `toğriladi` holida qoladi (`töğriladi` bo'lmaydi).

#### Ildiz sabab #7 — Jonli yozishda ko'rilgan qolgan xatolar izi (`yozib → yözib`, `yaxshilab`/`yaxshiroq`/`oylamay`/`oyla`/`qoy`, `toöğriladi`)
Haqiqiy `target/release/data/` bilan `--selftest` da:
- `yozib → yozib` (`yözib` va `yöz` joriy `lexicon.txt` da ham, `model.bin` da ham **0 marta** uchraydi; `yozib` `model.bin` da 1,434 marta). Agar jonli yozishda `yozib → yözib` kuzatilgan bo'lsa, buning ikkita ehtimoliy manbai bor: (1) avvalgi `data/` to'plami yoki foydalanuvchi tezkor yozishda `o` dan keyin tasodifiy apostrof / macOS event-queue desinxronizatsiyasi (`Converter.last = Some('o')` holati qolib ketishi), (2) `lexicon.txt` ga korpus shovqini tushgan boshqa so'zlarda (`joniga → jöniga` klassi) `LEXICON_BONUS` xatosi.
- `yaxshilab`, `yaxshiroq`, `oylamay`, `oyla`, `qoy` `--selftest` da **to'g'ri** o'giriladi (`yaxşilab`, `yaxşiroq`, `öylamay`, `öyla`, `qöy`). Ularning jonli yozishda o'girilmay qolishining **3 ta aniq platforma ildiz sababi** bor:
  1. **Windows TSF yuklanish oynasi (`crates/engine/src/ffi.rs:70-78, 133-141`):** Yangi ilova ochilganda `yangi_engine_init_data_dir()` fon oqimida 1.8–2.4 s yuklaydi; shu vaqt ichida `LOADED_ENGINE.get()` = `None` → TSF faqat `core::process()` (aniq qoidalar) bilan ishlaydi, barcha model/`sh`/`ch` so'zlari o'girilmaydi.
  2. **macOS `CGEventTap` da sichqoncha/fokus reseti yo'qligi (`crates/daemon-macos/src/tap.rs:166`):** `mask` faqat `KEY_DOWN | KEY_UP` ni eshitadi. Foydalanuvchi sichqoncha bilan boshqa joyga bosib yoki ilova almashtirib `yaxshilab ` yozsa, oldingi tugallanmagan so'z bo'lagi `self.word.raw` da qolib ketadi (masalan `"x" + "yaxshilab" = "xyaxshilab"`) → lug'atda yo'q → konvertatsiya nol!
  3. **macOS `toöğriladi` dublikat harf buzilishi (`crates/daemon-macos/src/tap.rs:18-19, 298-301, 345-375`):**
     - `tap.rs:19`: `KCG_ANNOTATED_SESSION_EVENT_TAP` qiymati **`1`** deb yozilgan — Apple `CGEventTypes.h` da `1` = `kCGSessionEventTap`, `kCGAnnotatedSessionEventTap` esa **`2`**! Natijada `CGEventPost` hodisani aynan o'z tap qatlamiga (`kCGSessionEventTap`) qayta tashlaydi.
     - `tap.rs:326-375`: `Output::Replace { delete_before: 1, text: "ö" }` uchun `KVK_DELETE` (down/up) va `unicode("ö")` (down/up) **callback ichidan sinxron, 0 µs kechikishsiz** ketma-ket `CGEventPost` qilinadi. Electron/Chromium/WebKit matn maydonlarida oldingi `PassThrough` qilingan `o` hodisasi bilan `KVK_DELETE` poyga (race) qiladi: agar `KVK_DELETE` `o` yetib borguncha yoki key-up bilan yutilib ketsa, `o` o'chmaydi va ustiga `ö` yoziladi → `t` + `o` + `ö` + `ğriladi` = **`toöğriladi`**.
     - Bundan tashqari, `crates/daemon-macos/src/main.rs` da **single-instance lock (PID/flock)** yo'q: agar `LaunchAgent` va qo'lda ishga tushirilgan (yoki eski plist) ikkita daemon bir vaqtda ishlasa, `A` instance `o'` ni yutib `INJECTED_TAG` bilan `ö` yuboradi, `B` instance esa `INJECTED_TAG` ni e'tiborsiz qoldirib (`tap.rs:237`) o'z buferida `togriladi` ni yig'adi va probelda ikkinchi marta `Replace` yuborib matnni buzadi.

### 1.3. Ishlab chiqarish (production) agglyutinativ diakritik tiklagichlar bilan taqqoslash

Turkcha (o'zbekcha bilan bir xil agglyutinativ turkiy oila) uchun sanoat standartlari:
1. **Deniz Yüret `turkish-deasciifier`** (`github.com/emres/turkish-deasciifier`): mahalliy belgi konteksti (character n-gram decision list, ±5 belgi oynasi) bilan ~96% aniqlik, bir necha o'n KB jadval, nol OOV muammosi.
2. **Zemberek NLP (`LatticeDeasciifier`)** (`github.com/ahmetaa/zemberek-nlp`) va **Kemal Oflazer ikki-darajali morfologik FST**: haqiqiy **morfotaktik FST (root + zanjirli suffix holat mashinasi)** barcha agglyutinativ shakllarni (`ish+la+vot+ti`, `yaxshi+la+b`, `o'z+gar+tir+ish`) analiz qiladi, so'ng chastota bilan og'irlashtirilgan til modeli (word/stem LM) orqali nomzodlarni reytinglaydi.
3. **Zamonaviy kichik subword/char neural modellar** (int8 kvantlangan 1–2 MB char-BiGRU / kichik Transformer, masalan Naplava et al., 2021): og'zaki shakllar (`ishlavotti`, `bolvotti`, `qoyvor`) va yangi so'zlarda ham 98–99% aniqlik, bitta CPU da <0.3 ms/so'z.

**Xulosa (`yangi-klaviyatura` uchun ideal 3-qatlamli yadro):**
1. **Qoida + morfologik FST + chastotali asos lug'ati (`fst::Map<Mmap>`, qiymat = `u32` chastota/log-prob):** `HashSet` o'rniga har bir so'zning chastotasi saqlanadi; korpus shovqini (masalan `count(o) / count(ö) < 0.05` bo'lgan `bolyapti`, `ozga`) qurilish vaqtida tozalanadi; ko'p-bosqichli (recursive, max 3–4 qatlam) toza o'zbek morfologik suffix zanjiri (adabiy + og'zaki `-votti`, `-yapti`, `-vor`, `-aver`, `-roq`, `-lab`).
2. **`sh`/`ch` → `ş`/`ç` strategiyasini teskarisiga aylantirish (allow-by-default, reject-by-exception):** `english_reject.txt` + URL/kod/fayl-nomi heuristikasi (`http`, `.com`, `_`, camelCase, raqam aralash) dan tashqari barcha o'zbek fonotaktikasiga mos so'zlarda `sh`/`ch` → `ş`/`ç` (xususan `ishlavotti`, `özgartirish`, `yaxşilab` 100% ishlaydi, inglizcha `shell`, `search`, `push`, `check` esa tegilmaydi).
3. **Yagona kanonik alifbo fazosi:** `model.bin` ham, `prev_word_id` ham bir xil kanonik shaklda (yoki `ö`/`ğ`/`ş`/`ç` to'liq yangi alifboda) bo'lishi shart — bigram konteksti hech qachon `ş`/`ç` da uzilmasligi uchun.

---

## 2-ustun: Platforma arxitekturasi ildiz sabablari (Windows TSF, macOS, Linux)

### 2.1. macOS: `CGEventTap` vs Native `InputMethodKit` (`IMKInputController`)

| Mezon | Hozirgi `CGEventTap` (`crates/daemon-macos/src/tap.rs`) | Native `InputMethodKit` (`IMKInputController`) |
| :--- | :--- | :--- |
| **OS integratsiyasi** | Yashirin fon jarayoni (`LSUIElement=true`), til almashtirgichda ko'rinmaydi, menu bar indikatori yo'q. | macOS tizim til menyusida (`Ctrl+Space` / Globe tugmasi) rasmiy **O'zbek (Yangi)** klaviaturasi sifatida chiqadi (xuddi Windows TSF kabi). |
| **Matn tahrirlash mexanizmi** | `KVK_DELETE` + `CGEventKeyboardSetUnicodeString` — **ko'r-ko'rona (blind)** injeksiya. Composition underline yo'q; Electron/Chrome/Slack da Backspace+Unicode poygasi (`toöğriladi`). | `setMarkedText(_:selectionRange:replacementRange:)` (jonli chiziqli preedit) + `insertText(_:replacementRange:)` (atomik commit). **0 ta Backspace, 0 ta poyga.** |
| **Ruxsatlar (Privacy/UX)** | **Accessibility** + **Input Monitoring** ruxsatlari + unsigned binary uchun Gatekeeper ogohlantirishi. | **Hech qanday Accessibility / Input Monitoring ruxsati kerak emas!** `/Library/Input Methods/` (yoki `~/Library/Input Methods/`) ga `.app` o'rnatiladi. |
| **Fokus va kursor** | Sichqoncha bosishi, oyna almashishi, parol maydonlari (Secure Input — `CGEventTap` jim to'xtaydi!) ko'rinmaydi. | `IMKStateSetting` (`activateServer`, `deactivateServer`, `commitComposition`) har bir matn sessiyasi uchun OS tomonidan kafolatlangan lifecycle beradi; parol maydonlarida OS o'zi xavfsiz o'chiradi. |
| **Timeout xavfi** | Callback >500 ms bo'lsa Quartz tapni `kCGEventTapDisabledByTimeout` bilan o'chiradi (`developer.apple.com`). | XPC asosidagi ajratilgan input method server jarayoni — tizim input oqimini bloklamaydi. |

**Birlamchi manbalar:**
- Apple Developer Documentation — `IMKInputController` & `IMKServer`: https://developer.apple.com/documentation/inputmethodkit/imkinputcontroller
- Apple Developer Documentation — `CGEventTapCreate` / `CGEventTapLocation` (`kCGHIDEventTap = 0`, `kCGSessionEventTap = 1`, `kCGAnnotatedSessionEventTap = 2`) / `kCGEventTapDisabledByTimeout`: https://developer.apple.com/documentation/coregraphics/cgeventtaplocation

### 2.2. Linux: `evdev + uinput` (`Ctrl+Shift+U`) vs Native `IBus` / `Fcitx5`

`crates/daemon-linux/src/uinput_loop.rs` va `keymap.rs` tahlili:
1. **Qattiq US-QWERTY farazi (`keymap.rs`):** `evdev_code_to_char()` xom kernel scancode (`KEY_O`, `KEY_APOSTROPHE`) ni to'g'ridan-to'g'ri US-QWERTY harfiga o'giradi. Foydalanuvchi Rus (Kirill), Dvorak, Colemak, ISO-DE yoki boshqa layoutga o'tsa, daemon buni bilmaydi va noto'g'ri harflarni konvertatsiya qiladi.
2. **`Ctrl+Shift+U` mo'rtligi (`uinput_loop.rs:317-328`):** Unicode (`ö`, `ğ`, `ş`, `ç`) yuborish uchun `Ctrl+Shift+U <hex> Enter` + `sleep(2ms)` ishlatiladi. Bu ketma-ketlik **faqat GTK/IBus/Qt** ning ayrim konfiguratsiyalarida ishlaydi; ko'plab terminal emulyatorlarida (Alacritty, Kitty, Foot, tmux), Electron/Wine/Java ilovalarida, X11 non-IBus muhitlarida yoki `Ctrl+Shift+U` shortcuti band ilovalarda (masalan VS Code / IntelliJ) **butunlay buziladi yoki tasodifiy buyruqlar bajaradi**.
3. **Xavfsizlik va ruxsat ishqalanishi:** foydalanuvchini `input` guruhiga qo'shish (`/dev/input/event*` — butun tizimdagi parollarni o'qish huquqi!) va `/dev/uinput` uchun `udev` qoidasi + qayta login talab qilinadi.
4. **Native Linux IME (IBus / Fcitx5):**
   - **IBus (`IBusEngine`):** GNOME (Ubuntu, Fedora default) da qutidan chiqiboq ishlaydi; `update_preedit_text` (composition underline) + `commit_text` (to'g'ridan-to'g'ri UTF-8, `Ctrl+Shift+U` yo'q, root/`input` guruhi yo'q, barcha layoutlar bilan mos).
   - **Fcitx5 (`InputMethodEngineV2`):** KDE Plasma va Wayland (`wlroots`: Sway, Hyprland) da `zwp_input_method_v2` + `text-input-v3` orqali eng zamonaviy va past kechikishli standart.
   - **Birlamchi manbalar:** Wayland `input-method-unstable-v2` & `text-input-unstable-v3` (https://wayland.app/protocols/input-method-unstable-v2, https://wayland.app/protocols/text-input-unstable-v3); IBus / Fcitx5 arxitekturasi (https://github.com/ibus/ibus, https://github.com/fcitx/fcitx5).

### 2.3. Bosqichli muhandislik tavsiyasi (Honest Staged Plan)

- **Darhol (1–2 kun, mavjud daemonlarni tuzatish — foydalanuvchilarni to'xtatmaslik uchun):**
  - macOS `tap.rs`: (1) `KCG_ANNOTATED_SESSION_EVENT_TAP = 2` ga to'g'rilash; (2) `flock` PID lock qo'shib dublikat daemonni qat'iy taqiqlash; (3) `kCGEventLeftMouseDown` / `kCGEventRightMouseDown` ni ham tinglab `reset_word()` chaqirish; (4) `KVK_DELETE` va `send_unicode_string` orasiga qisqa yield/pacing yoki `CGEventTapPostEvent(proxy, ev)` ishlatish (Apple hujjatida `CGEventPost` o'rniga callback ichida tartibni saqlash uchun tavsiya etiladi).
- **O'rta muddat (1–2 hafta, haqiqiy yechim):**
  - **macOS uchun `InputMethodKit` (`.app` bundle, Swift/ObjC ~300 qator + Rust `engine` staticlib FFI):** Windows TSF bilan **100% bir xil UX** (`preview_word` / `commit_word` / `reset_context` FFI tayyor!). Accessibility/Input Monitoring muammosi, `toöğriladi` poygasi va menu bar indikatori bir zarbada yo'qoladi.
  - **Linux uchun `IBus` engine** (birinchi navbatda — Ubuntu/Fedora/GNOME 80%+ ulush, Rust `zbus` yoki `ibus-1.0` C-FFI bilan ~400 qator), keyin **Fcitx5** addon (KDE/Wayland foydalanuvchilari uchun). `evdev+uinput` ni faqat fallback/legacy rejim sifatida qoldirish.

---

## 3-ustun: Xotira, ishga tushish kechikishi va saqlash arxitekturasi

### 3.1. Haqiqiy o'lchovlar va bayt-darajali tahlil

`target/release/yangi-klaviyatura-windows.exe --data target/release/data --selftest ozbek` ustida Windows `GetProcessMemoryInfo` bilan o'lchangan natija:

| Ko'rsatkich | O'lchangan qiymat | Izoh |
| :--- | ---: | :--- |
| **Startup + load wall time** | **1,795 – 2,427 ms** | Har bir yangi Windows ilovasida TSF fon oqimi yuklaguncha ~2 soniya model o'chiq turadi (`ffi.rs:70-78`). |
| **Peak Working Set (RAM)** | **221.39 MB** | **Har bir jarayon (process) uchun alohida!** |
| **Peak Pagefile Usage (Private Commit)** | **282.90 MB** | 10 ta ilova (Chrome, Edge, VS Code, Notepad, Word, Telegram, Slack, Explorer, Terminal, PowerToys) ≈ **~1.8–2.2 GB RAM**. |
| **Page Faults** | **63,581** | Har safar 14 MB matnni satrma-satr parse + 1.2M+ heap `String` alloc. |

**Nega 14 MB fayl 282.90 MB commitga aylanib ketdi? (Aniq kod sabablari):**
1. **`crates/engine/src/lexicon.rs:19` — `HashSet::with_capacity(1 << 21)` fojiasi:**
   - `1 << 21 = 2,097,152` element uchun Rust `hashbrown` 7/8 load factor bilan **`4,194,304` (`2^22`) bucket** ajratadi: `4,194,304 × (24 B String + 1 B ctrl) ≈ 104.86 MB` faqat jadvalning o'zi!
   - 947,967 ta `String` ning heap buferlari (Windows Heap 16–32 B granulyarlik bilan): `~30 MB`.
   - **Ikkinchi zarba (`crates/engine/src/lib.rs:205`):** `english_reject.txt` (atigi **10,057** so'z!) ham aynan `load_word_list()` orqali yuklanadi → `lexicon` allaqachon xotirada turgan paytda **yana 104.86 MB bo'sh HashSet** ajratiladi va darhol tashlab yuboriladi! Aynan shu `PeakPagefileUsage` ni **282.90 MB** ga chiqaradi.
2. **`crates/engine/src/ngram.rs:174-188` — dublikat `String` klonlash:**
   - `vocab: Vec<String>` (237,585 ta) va `word_id: HashMap<String, u32>` har bir so'zni **`s.clone()`** bilan ikki marta heap'ga ajratadi (~28 MB), `bi: HashMap<(u32, u32), u32>` esa 628,859 ta juftlik uchun ~20 MB oladi.
3. **Windows TSF in-proc COM modeli (`native/tsf/tsf_text_service.cpp:715`):**
   - Microsoft TSF hujjatiga ko'ra (`learn.microsoft.com`), `ITfTextInputProcessor` `InprocServer32` COM DLL sifatida **matn kiritiladigan har bir jarayonning o'z manzil fazosiga** `CoCreateInstance` orqali yuklanadi. Shuning uchun bu 180–283 MB har bir ilovada qayta ko'payadi.

### 3.2. Arxitektura taqqoslash: Memory-Mapped Compact FST (`mmap`) vs Local IPC Server (Mozc / Weasel)

| Mezon | Variant A: Memory-Mapped Compact Binary (`fst` + `mmap`) | Variant B: Shared Local IPC Server (Mozc / Rime Weasel) |
| :--- | :--- | :--- |
| **Birlamchi manba / pretsedent** | Rust `fst` crate (`docs.rs/fst`, Andrew Gallant) + Windows `CreateFileMapping`/`MapViewOfFile` (`memmap2`). | Google Mozc (`mozc_server.exe` + Named Pipes, `github.com/google/mozc`), Rime Weasel (`WeaselServer.exe` + `WeaselIPC`, `github.com/rime/weasel`). |
| **Fizik RAM (10 ta Windows ilovasida)** | **~6–10 MB JAMI (butun tizimda!)** — read-only `mmap` sahifalari OS page cache tomonidan barcha jarayonlar orasida **nol nusxa (zero-copy)** bilan ulashiladi! Har bir jarayonning private RAM i **< 0.5 MB**. | **~15–25 MB JAMI** (bitta `yangi-server.exe` jarayoni), TSF DLL private RAM i **< 0.5 MB**. |
| **Startup kechikishi (har bir yangi ilovada)** | **< 1 ms** (`CreateFileMapping` + `MapViewOfFile` — nol parsing, nol heap alloc, OS sahifalarni talab bo'yicha yuklaydi). **TSF 2 soniyalik «o'chiq oyna» butunlay yo'qoladi!** | Server allaqachon ishlayotgan bo'lsa ~1–2 ms (pipe ulanishi); server o'chiq bo'lsa cold-start kerak. |
| **Keystroke latency** | **~0.01–0.05 ms** (in-process to'g'ridan-to'g'ri xotira o'qish, 0 IPC roundtrip). | **~0.2–0.8 ms** (Windows Named Pipe / macOS Unix socket serialization + context switch). |
| **Murakkablik va ishonchlilik** | **Juda sodda va ishonchli:** qo'shimcha fon jarayoni yo'q, Windows UWP/AppContainer sandbox (Edge, Store apps, Lock Screen) da read-only fayl `mmap` muammosiz ishlaydi, crash/restart/pipe-ACL bosh og'rig'i yo'q. | **Yuqori murakkablik:** AppContainer/Low-Integrity jarayonlar (Edge/Chrome sandbox) uchun Named Pipe DACL (`S:(ML;;NW;;;LW)`) sozlash, server crash recovery, versiya handshake (Weasel'da alohida buglar manbai). |
| **Ma'lumot formati** | 1) `lexicon.fst` (`fst::Map<Mmap>`, so'z → `u64` chastota + flaglar): 947k so'z ~**3–5 MB** diskda; 2) `model.ykng2` (sorted flat arrays + `mmap`, `vocab` FST + sorted `(prev_id, cur_id) -> log_prob` slice binary search): ~**3–4 MB** diskda. | Istalgan in-memory tuzilma (lekin baribir `fst`/`mmap` bilan birlashtirilsa yaxshi). |
| **Foydalanuvchi o'rganishi (user dict)** | Keyinchalik kerak bo'lsa kichik local SQLite/append-log yoki IPC qo'shish mumkin. | Bir nechta ilovadan yagona user dictionary ga yozish uchun tabiiy. |

**Aniq arxitektura qarori:** `yangi-klaviyatura` uchun **Variant A (`fst::Map` + flat sorted `mmap` binary)** eng to'g'ri birinchi-tamoyil tanlovdir:
- Bizda Mozc/Rime dagidek og'ir foydalanuvchi-o'rganish bazasi, Lua skriptlari yoki 500 MB CJK lattice yo'q — ma'lumotlarimiz **100% read-only** (~7–9 MB jami).
- Read-only `mmap` barcha Windows TSF jarayonlari orasida **OS kernel darajasida bitta fizik RAM nusxasini ulashadi** (221 MB × 10 → **~8 MB jami**, 200x+ tejash!), startup **2,400 ms → < 1 ms**, va Windows AppContainer sandbox / Named Pipe ACL murakkabligini umuman kiritmaydi.
- Qolaversa, aynan shu `mmap` engine macOS `IMKInputController` da ham, Linux `IBus`/`Fcitx5` da ham **bir xil nol-kechikish** bilan ishlaydi.

---

## 4. Ustuvorlik tartibidagi muhandislik rejasi (Priority-Ordered Engineering Plan)

### P0 — Darhol tuzatish (1–2 kun, nol arxitektura xavfi, eng katta foyda)
1. **`crates/engine/src/lexicon.rs`:**
   - `HashSet::with_capacity(1 << 21)` ni fayl hajmiga mutanosib sig'imga (`file_len / 14`) o'zgartirish — `english_reject.txt` ning 105 MB bo'sh ajratishini darhol yo'qotadi.
   - `parse_suffixes()` da Hunspell `.aff` sarlavha qatorlarini (`SFX <flag> Y|N <count>`) va 1-harfli shartsiz suffixlarni (`r`, `a`, `b`, `i`, `m`, `n`, `u`) chiqarib tashlash; ideal holda `uz_UZ.aff` o'rniga toza, qo'lda tekshirilgan o'zbek morfologik qo'shimchalar jadvalini (adabiy + og'zaki `-votti`, `-yapti`, `-vor`, `-aver`, `-roq`, `-lab`) ishlatish.
2. **`crates/engine/src/lib.rs`:**
   - `prev_word_id` ni `apply_digraphs()` dan **oldin** (kanonik `model.bin` alifbosida) qidirish — bigram kontekstining har `ş`/`ç` so'zida uzilishini darhol tuzatadi.
   - `apply_digraphs()` ni **allow-by-default (reject-by-exception)** ga o'tkazish (`english_reject.txt` + URL/kod heuristikasi bo'lmasa `sh`/`ch` → `ş`/`ç`) — `ishlavotti`, `özgartirish`, `yaxşilab` kabi barcha OOV/agglyutinativ so'zlarda `ş`/`ç` 100% ishlaydi.
   - `has_apostrophe == true` holatda ham qolgan apostrofsiz `o`/`g` pozitsiyalari uchun nomzod yaratish (`tog'riladi → töğriladi`).
3. **`crates/daemon-macos/src/tap.rs` & `main.rs`:**
   - `KCG_ANNOTATED_SESSION_EVENT_TAP = 2` ga tuzatish (hozir `1`).
   - `flock` single-instance lock qo'shish (dublikat daemonni bloklash).
   - `kCGEventLeftMouseDown | kCGEventRightMouseDown` ni tinglab `reset_word()` chaqirish.
   - `inject_outputs()` da `CGEventPost` o'rniga tartibli yuborish / qisqa pacing bilan `toöğriladi` poygasini kamaytirish.

### P1 — Yadro va saqlash qayta arxitekturasi (1 hafta)
1. **Chastotali, tozalangan lug'at + `fst` + `mmap` (`yangi.ykdata`):**
   - `lexicon.txt` ni korpus chastotasi bilan qayta qurish: `(o, ö)` va `(g, ğ)` to'qnashuv juftliklarida past nisbatli korpus xatolarini (`bolyapti`, `ozga`, `oylab`, `qoy` kabi <5% shovqin) kesib tashlash; `fst::Map<Mmap>` ga kompilyatsiya qilish (~3–5 MB).
   - `model.bin` ni `mmap`-do'st flat binary (`YKNG v2`: FST vocab + sorted `(u32, u32, f32)` bigram slice) ga o'tkazish; `LEXICON_BONUS` o'rniga yagona log-ehtimollik (chastotali lug'at + bigram + morfologik stem backoff) ballash.
   - **Kutilgan natija:** Windows TSF RAM **221 MB/process → < 1 MB private + ~8 MB shared**, startup **2,400 ms → < 1 ms**.
2. **Ko'p-bosqichli o'zbek morfologik stemmer (recursive, 3–4 qatlam):**
   - O'zbek agglyutinatsiyasini (`ish + la + vot + ti`, `o'z + gar + tir + ish`, `o'yla + ma + y`) qoida-asosli morfotaktika bilan tahlil qilish va asos chastotasi orqali baholash.

### P2 — Native OS Input Methods (2–3 hafta)
1. **macOS `InputMethodKit` (`IMKInputController`) ilovasi:** Mavjud `crates/engine/src/ffi.rs` C-ABI ustiga yengil Swift/ObjC IMK bundle. Accessibility/Input Monitoring ruxsati yo'qoladi, `toöğriladi` poygasi strukturaviy ravishda imkonsiz bo'ladi, macOS til menyusida rasmiy `O'zbek (Yangi)` paydo bo'ladi.
2. **Linux `IBus` engine (so'ngra `Fcitx5`):** `Ctrl+Shift+U` va US-QWERTY cheklovini, shuningdek `input` guruhi talabini butunlay yo'q qiladi; Wayland + X11 barcha ilovalarida native preedit/commit ishlaydi.
