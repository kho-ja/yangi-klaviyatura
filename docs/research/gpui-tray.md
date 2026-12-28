# GPUI va tizim panelidagi belgi

**Tray belgisi va menyusi daemon’da qolsin.** [Desktop arxitekturasi](../../.issues/12.md) bo‘yicha Sozlamalar alohida jarayonda ochiladi. Windows’da [mavjud kod](../../crates/daemon-windows/src/tray.rs) belgini `Shell_NotifyIconW` bilan boshqaradi va menyuni `TrackPopupMenu` bilan ochadi. Menyudagi «Sozlamalar» buyrug‘i oynani talab bo‘yicha ochsin. Oyna yopilganda ham belgi va ON/OFF buyrug‘i ishlashda davom etsin.

## GPUI imkoniyatlari

GPUI 0.3.0 da [`App::set_menus` va `set_dock_menu`](https://docs.rs/gpui/0.3.0/gpui/struct.App.html#method.set_menus) ilova va Dock menyularini boshqaradi. [Ommaviy API ro‘yxati](https://docs.rs/gpui/0.3.0/gpui/all.html) va [mustaqil GPUI loyihasining App kodida](https://github.com/zed-industries/gpui/blob/main/crates/gpui/src/app.rs) tizim paneliga belgi va unga bog‘langan menyu qo‘shish uchun tayyor tray API topilmadi.

Oxirgi oyna yopilganda GPUI odatda Windows va Linux’da chiqadi, macOS’da ishlashda davom etadi. [`cx.set_quit_mode(QuitMode::Explicit)`](https://docs.rs/gpui/0.3.0/gpui/enum.QuitMode.html) orqali ochiq oynasiz ham hodisalar siklini saqlash mumkin. Bu sozlama o‘zi tray belgisini yaratmaydi. Bizda Sozlamalar jarayonini shu maqsadda ochiq saqlashga ehtiyoj yo‘q.

## Boshqa platformalar

Alohida [`tray-icon` 0.29.0 kutubxonasi](https://docs.rs/tray-icon/0.29.0/tray_icon/) orqali `TrayIconBuilder::with_menu` bilan menyu biriktirish va `MenuEvent::receiver` orqali buyruqlarni olish mumkin. Uni daemon’ga ulashda quyidagi [hodisalar sikli talablari](https://docs.rs/tray-icon/0.29.0/tray_icon/#platform-specific-notes) muhim.

- Windows’da belgi yaratilgan oqimda xabarlar sikli ishlashi kerak.
- macOS’da belgi asosiy oqimda, hodisalar sikli ishga tushgach yaratiladi.
- Linux’da AppIndicator uchun o‘sha oqimda GTK sikli kerak. `ksni` D-Bus xizmatini alohida oqimda yuritadi. Linux daemon’ida avval shu variantni sinashni tavsiya qilaman.

Xulosalar kod va hujjatlarga asoslangan. GPUI bilan tray integratsiyasi amalda sinalmadi.
