# Windows’da taklif oynasini matn kursori yoniga joylash

2026-12-24. API hujjatlari va manba kodi tahlili. Ilovalarda hali sinalmagan.

**Tavsiya.** Windows Desktop Preview avval fokusdagi maydonda taklif berish mumkinligini tekshirsin, keyin ko‘rinib turgan kursor chegarasini topsin. Barcha ilovalarda aniq koordinata beradigan yagona API yo‘q. Joy noaniq bo‘lsa, oynani yashirish kerak.

Hozir [popup.rs](../../crates/daemon-windows/src/popup.rs) sinf nomida `edit` borligini va parol uslubini tekshiradi. [composer.rs](../../crates/daemon-windows/src/composer.rs) UIA va MSAA ni faqat T3 Code’dagi `composer-tiptap` uchun ishlatadi. Natija 450 ms davomida oldingi oyna identifikatori bo‘yicha olinadi. Shu oynaning o‘zida boshqa maydonga o‘tilsa, eski joy qayta ishlatilishi mumkin.

## Fokus va maxfiylik

- Taklif uchun prefiks yig‘ish, qidirish va o‘rganishdan oldin fokus, faol holat va tahrirlash imkonini tasdiqlash kerak. Taniqli Win32 Edit/RichEdit sinflarida [ES_PASSWORD va ES_READONLY](https://learn.microsoft.com/en-us/windows/win32/controls/about-edit-controls) bo‘lsa, to‘xtash kerak. Begona sinfdagi bir xil bitga ishonib bo‘lmaydi.
- UIA da [IsPassword](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-automation-element-propids) qiymatini [GetCurrentPropertyValueEx](https://learn.microsoft.com/en-us/windows/win32/api/uiautomationclient/nf-uiautomationclient-iuiautomationelement-getcurrentpropertyvalueex) orqali standart qiymatsiz so‘rash kerak. Parol, maxfiy [InputScope](https://learn.microsoft.com/en-us/windows/win32/api/inputscope/ne-inputscope-inputscope), o‘chirilgan yoki faqat o‘qiladigan maydonni rad etish kerak. Oddiy sahifada ham matn tanlash mumkin. Tahrirlanadigan maydon yoki hujjat ichida ekanini va aynan kursor joyida yozish mumkinligini tekshirish lozim. [IsReadOnly](https://learn.microsoft.com/en-us/dotnet/api/system.windows.automation.textpatternidentifiers.isreadonlyattribute) uchun standart false yetarli dalil emas.
- Maxfiylik yoki tahrirlash holati noma’lum bo‘lsa, ro‘yxatni yopish, prefiksni tozalash va kechikkan javobni tashlash kerak. Boshqa API orqali bu cheklovni chetlab o‘tmaslik kerak. `GetText`, `Value`, sahifa matni va clipboard kerak emas.

## Kursorni topish tartibi

1. **Win32.** [GetGUIThreadInfo](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getguithreadinfo) muvaffaqiyatli bo‘lsa, `hwndCaret` fokusdagi maydonga tegishli va balandligi musbat ekanini tekshirish kerak. `rcCaret` maydonning ichki mantiqiy koordinatalarida keladi. Edit’da yo‘nalish va chet bo‘shlig‘i sabab chap chegara kiritish nuqtasidan siljishi mumkin.
2. **UI Automation.** [TextPattern2.GetCaretRange](https://learn.microsoft.com/en-us/windows/win32/api/uiautomationclient/nf-uiautomationclient-iuiautomationtextpattern2-getcaretrange) faol kursorning matndagi o‘rnini beradi. `isActive=false` bo‘lsa, natijani bekor qilish kerak. TextPattern2 yo‘q bo‘lsa, [TextPattern.GetSelection](https://learn.microsoft.com/en-us/windows/win32/api/uiautomationclient/nf-uiautomationclient-iuiautomationtextpattern-getselection) dan yagona, boshi va oxiri teng oraliqni olish mumkin. Har ikki yo‘lda ham tanlangan matn yoki bir nechta oraliq bo‘lsa, taklifni yashirish kerak.
3. **Geometriya.** [GetBoundingRectangles](https://learn.microsoft.com/en-us/windows/win32/api/uiautomationclient/nf-uiautomationclient-iuiautomationtextrange-getboundingrectangles) bo‘sh yoki ko‘rinmaydigan oraliqda bo‘sh massiv qaytarishi hujjatlashtirilgan. Provayder bevosita chegara bersa, balandligi musbat, koordinatalari chekli va maydon ichida bo‘lgan bitta to‘rtburchakni qabul qilish mumkin. Kenglik nol bo‘lishi mumkin.
4. **MSAA.** Fokusdagi HWND uchun [OBJID_CARET](https://learn.microsoft.com/en-us/windows/win32/winauto/object-identifiers) obyektini olib, [accLocation(CHILDID_SELF)](https://learn.microsoft.com/en-us/windows/win32/api/oleacc/nf-oleacc-iaccessible-acclocation) orqali ekran chegarasini tekshirish mumkin. Yuqori oynadan olingan kursor aynan shu maydonniki ekanini tasdiqlab bo‘lmasa, ishlatmaslik kerak.
5. **Taxminiy joy.** Aniq chegara yo‘q bo‘lsa, bir xil oraliqning ikki nusxasida [MoveEndpointByUnit](https://learn.microsoft.com/en-us/windows/win32/api/uiautomationcore/nf-uiautomationcore-itextrangeprovider-moveendpointbyunit) bilan oxirini bir belgi oldinga, boshini bir belgi orqaga alohida surish mumkin. Haqiqiy siljishni tekshirish kerak. Chapdan o‘ngga yozuvda keyingi belgining chap va oldingi belgining o‘ng cheti mos kelishi kerak. Matn boshida yoki oxirida faqat mavjud tomondan foydalaniladi. Satr o‘ralishi, bo‘sh satr, aralash yo‘nalish yoki bir nechta to‘rtburchak sabab joy noaniq bo‘lsa, taxmin qilmaslik kerak.

**TSF.** Faol matn xizmati o‘z kontekstida o‘qish huquqiga ega tahrir sessiyasida [GetTextExt](https://learn.microsoft.com/en-us/windows/win32/api/msctf/nf-msctf-itfcontextview-gettextext) orqali ekran chegarasini olishi mumkin. `TS_E_NOLAYOUT`, kesilgan yoki bo‘sh chegara bo‘lsa, yangi joylashuvni kutish kerak. Desktop Preview tashqi ilovaning TSF kontekstiga tayanmasin.

## Ilovalar orasidagi farqlar

- [Chromium 138](https://developer.chrome.com/blog/windows-uia-support-update) dan Windows’da mahalliy UIA odatda yoqilgan. Chrome va Edge’da har bir maydonning imkoniyatini alohida tekshirish kerak. [Electron](https://www.electronjs.org/docs/latest/api/app#appsetaccessibilitysupportenabledenabled-macos-windows) da maxsus imkoniyatlar daraxti faollashishi ilovaga ham bog‘liq. T3 sinf nomini boshqa muharrirlarga shart qilib qo‘ymaslik kerak.
- [Firefox kodi](https://github.com/mozilla-firefox/firefox/blob/main/accessible/windows/uia/UiaText.cpp#L175-L198) kursor topilmaganda ham `S_OK` va null oraliq qaytarishi mumkin. Natija ko‘rsatkichini tekshirish shart.
- Word va Outlook’da butun hujjat chegarasini kursor o‘rnida ishlatmaslik kerak. [UIA hujjat ichidagi obyektlarni](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-textpattern-and-embedded-objects-overview) alohida ifodalashi mumkin. Jadval, himoyalangan bo‘lim va xat yozish oynasini alohida sinash kerak.

## DPI va kechikish

[UIA fizik ekran koordinatalarini](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-screenscaling) beradi. Ikkala oqimda Per-Monitor V2 saqlansin. Win32 uchun `rcCaret` burchaklarini maydon DPI kontekstida `ClientToScreen` bilan ekranga o‘tkazib, zarur bo‘lsa fizik pikselga bir marta aylantirish kerak. [GetDpiForWindow](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getdpiforwindow) DPI’dan bexabar ilova uchun 96 beradi. Taklif oynasining o‘lchamini kursor monitoridagi o‘z DPI qiymatiga moslash kerak. Avval pastga, joy yetmasa tepaga chiqarib, ikkala o‘q bo‘yicha monitor ish maydoniga sig‘dirish lozim.

[UIA chaqiruvlari alohida MTA oqimida](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-threading) qolsin. Butun daraxtni davriy qidirish o‘rniga fokusdagi elementdan boshlash, takroriy so‘rovlarni birlashtirish va faqat eng yangisini saqlash kerak. So‘rov boshida oyna, fokusdagi element va so‘rov tartib raqamini qayd etish lozim. Natijani chiqarish va taklifni qabul qilish oldidan ularni qayta tekshirish kerak. Fokus o‘zgarsa yoki javob kechiksa, hook kutmasin va eski taklif tugmani tutib qolmasin.

## Sinov jadvali

| Muhit | Holat | Kutilgan natija |
|---|---|---|
| Win32 Edit, RichEdit, Notepad | Satr boshi, o‘rtasi, oxiri, bo‘sh satr | Oyna kursor yonida, noaniqlikda yopiq |
| Chrome, Edge, Firefox | input, textarea, contenteditable, sahifadagi oddiy matn | Faqat tahrirlanadigan maydonda taklif |
| Electron, T3 Code | TipTap, tez yozish, shu oynada maydon almashtirish | Eski taklif yo‘q, fokus saqlanadi |
| Word, Outlook | Jadval, xat yozish, himoyalangan bo‘lim, o‘qish oynasi | Faqat yozish mumkin bo‘lgan joyda taklif |
| Barcha muhitlar | Parol, read-only, tanlov, Alt+Tab, sekin provayder | Ro‘yxat yopiq, Tab ilovaga o‘tadi, maxfiy prefiks yig‘ilmaydi |
| Ikki monitor | 100/125/150/200%, manfiy X, oynani ko‘chirish, zoom, RTL, emoji, satr o‘ralishi | Ikki marta masshtablash va boshqa satrga sakrash yo‘q |

Sun’iy matn bilan ilova versiyasi, API, joylashuv xatosi (piksel), javob vaqti (p50/p95) va tashlangan javoblar sonini o‘lchash kerak. Matn, oyna sarlavhasi va URL jurnalga yozilmasin.
