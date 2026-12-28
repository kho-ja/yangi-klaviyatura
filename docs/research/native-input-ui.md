# Matn kursori yonidagi indikator va taklif oynasi

[Desktop arxitekturasi](../../.issues/12.md) uchun API tahlili. Quyidagi tavsiyalar hali ilovalarda sinalmagan.

**Tavsiya.** Rejim indikatori faqat ON/OFF holatini ko'rsatsin. Matn kursori joyi noma'lum bo'lsa, holat tizim menyusida qolsin, taklif oynasi ochilmasin. Maydon maxfiy yoki noma'lum bo'lsa, qidiruv va o'rganishni boshlamaslik, ochiq ro'yxatni yopish va kechikkan natijani tashlash kerak. Parol belgisi yo'qligining o'zi maydon xavfsizligini tasdiqlamaydi. Bu [#12 dagi ehtiyot chorasi](../../.issues/12.md).

## Windows

- Tray uchun [Shell_NotifyIconW](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shell_notifyiconw), indikator va daemon taklif oynasi uchun [WS_EX_NOACTIVATE](https://learn.microsoft.com/en-us/windows/win32/winmsg/extended-window-styles) mos. Bu uslub oynani bosganda uni oldingi faol oynaga aylantirmaydi.
- [GetGUIThreadInfo](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getguithreadinfo) bergan [rcCaret](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-guithreadinfo) qiymatini hwndCaret oynasining ichki koordinatalaridan ekranga o'tkazish kerak. [GetCursorPos](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getcursorpos) sichqoncha joyini beradi.
- TSF faol bo'lsa, takliflarni ham TSF boshqarsin. [GetTextExt](https://learn.microsoft.com/en-us/windows/win32/api/msctf/nf-msctf-itfcontextview-gettextext) matn oralig'ining ekrandagi chegarasini beradi. Joylashuv tayyor bo'lmasa yoki to'rtburchak bo'sh bo'lsa, oynani ko'rsatmaslik kerak. [BeginUIElement](https://learn.microsoft.com/en-us/windows/win32/api/msctf/nf-msctf-itfuielementmgr-beginuielement) orqali ilova chizishni o'z zimmasiga olsa (pbShow = FALSE), ikkinchi oyna ochilmasin.
- Maxfiylik signallari — [UI Automation CurrentIsPassword](https://learn.microsoft.com/en-us/windows/win32/api/uiautomationclient/nf-uiautomationclient-iuiautomationelement-get_currentispassword) va [InputScope](https://learn.microsoft.com/en-us/windows/win32/api/inputscope/ne-inputscope-inputscope) dagi IS_PASSWORD, IS_PRIVATE.

## macOS

- [NSStatusBar](https://developer.apple.com/documentation/appkit/nsstatusbar) tizim menyusiga belgi qo'shadi. Indikator uchun [nonactivatingPanel](https://developer.apple.com/documentation/appkit/nswindow/stylemask-swift.struct/nonactivatingpanel) ilovani faollashtirmaydi. Panel klaviatura fokusini ham olmasligi uchun [canBecomeKey](https://developer.apple.com/documentation/appkit/nswindow/canbecomekey) qiymati false bo'lsin.
- Daemon Accessibility orqali [matn oralig'i chegarasini](https://developer.apple.com/documentation/applicationservices/kaxboundsforrangeparameterizedattribute) so'rashi va [maxfiy maydonni](https://developer.apple.com/documentation/applicationservices/kaxsecuretextfieldsubrole) tekshirishi mumkin. Bo'sh tanlov uchun koordinata qaytishini har bir ilovada sinash kerak.
- InputMethodKit yo'li tanlansa, [IMKCandidates](https://developer.apple.com/documentation/inputmethodkit/imkcandidates) takliflarni ko'rsatadi va tanlovni kontrollerga bildiradi. [NSTextInputClient.firstRect](https://developer.apple.com/documentation/appkit/nstextinputclient/firstrect%28forcharacterrange%3Aactualrange%3A%29) matn oralig'ining birinchi to'rtburchagini beradi.

## Linux

Tray uchun [StatusNotifierItem](https://specifications.freedesktop.org/status-notifier-item/latest-single/) ishlatilsa, avval StatusNotifierHost ro'yxatdan o'tganini tekshirish kerak. Host bo'lmasa, sozlamalarni ilova menyusidan ochish yo'li qolsin.

- **X11.** Indikator va taklif oynasiga [ICCCM §4.1.7 No Input](https://www.x.org/docs/ICCCM/icccm.pdf) modeli mos (WM_HINTS.input = False, WM_TAKE_FOCUS e'lon qilinmaydi). AT-SPI [kursor indeksini](https://gnome.pages.gitlab.gnome.org/gtk/atspi2/method.Text.get_caret_offset.html) va [belgi chegarasini](https://gnome.pages.gitlab.gnome.org/gtk/atspi2/method.Text.get_character_extents.html) beradi. Satr oxirida indeksga mos belgi bo'lmasligi mumkin. [PASSWORD_TEXT](https://gnome.pages.gitlab.gnome.org/at-spi2-core/libatspi/enum.Role.html) maxfiy maydon belgisi.
- **Wayland.** [Layer shell](https://github.com/swaywm/wlr-protocols/blob/master/unstable/wlr-layer-shell-unstable-v1.xml) mavjud bo'lsa, keyboard_interactivity = none indikatorga klaviatura fokusi berilishini to'sadi. Bu protokol matn kursori joyini bermaydi.
- Mijoz [text-input-v3](https://github.com/wayland-mirror/wayland-protocols/blob/main/unstable/text-input/text-input-unstable-v3.xml) orqali kursor to'rtburchagini o'z yuzasiga nisbatan bildiradi. password, pin, hidden_text yoki sensitive_data bo'lsa takliflar o'chirilsin. [input-method-v2](https://github.com/swaywm/wlroots/blob/master/protocol/input-method-unstable-v2.xml) orqali faol kiritish usuli content_type oladi va get_input_popup_surface bilan taklif oynasini yaratadi. Protokol yo'q yoki unavailable kelsa, shu yo'lga tayanib oyna ochib bo'lmaydi.

**Sinov mezoni.** [Desktop arxitekturasi](../../.issues/12.md) uchun oddiy maydondan parol maydoniga o'tishda eski natija chiqmasligini, indikator paydo bo'lganda keyingi harf o'sha ilovaga tushishini, bo'sh satr va ikki monitorda taklif joyini tekshirish tavsiya etiladi.
