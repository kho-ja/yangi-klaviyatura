# Yangi Klaviyatura belgisi

<img src="assets/yangi-klaviyatura.svg" width="96" alt="Yangi Klaviyatura">

Ilova, hujjatlar va video uçun [yashil yuzçaning vektor nusxasini](assets/yangi-klaviyatura.svg) işlating. Ikki oq nuqta **Ö** harfini eslatadi. Belgi kvadrat şaklida qoladi. Matnni yoniga joylaştiring.

## Menyu paneli

Yuzça klaviatura holatiga qarab özgaradi. Belgining ustiga kursorni olib borsangiz, izoh çiqadi.

| Belgi | Holat | Ma’nosi |
|---|---|---|
| ![Yangi](../crates/daemon-macos/assets/tray-active.png) | Yangi alifbo | Konvertatsiya yoqilgan. |
| ![Eski](../crates/daemon-macos/assets/tray-old.png) | Eski yozuv | Klaviatura yoqilgan, eski yozuv tanlangan. |
| ![Öçirilgan](../crates/daemon-macos/assets/tray-off.png) | Öçirilgan | Klaviatura barça ilovalarda öçirilgan. |
| ![Istisno](../crates/daemon-macos/assets/tray-exception.png) | Istisno | Klaviatura joriy ilovada öçirilgan. |
| ![Mavjud emas](../crates/daemon-macos/assets/tray-unavailable.png) | Imkoniyat çeklangan | Ruxsat yoki luğat kabi zarur resursni tekşiring. |
| ![Xato](../crates/daemon-macos/assets/tray-error.png) | Xato | Sababini belgi izohidan tekşiring. |

## Tasvirlarni yangilaş

- Asosiy ranglar yashil `#08664F` va oq `#FFFFFF`. Taniştiruvda qoronği fonda yuzça yalpiz rangida körinadi.
- [Windows ICO fayllari](../crates/daemon-windows/) har bir holatning turli ölçamlarini saqlaydi. macOS’da `bash crates/daemon-macos/assets/generate_icons.sh` orqali ICNS va ikkala tizim uçun bir xil PNG fayllarni yangilang.
- Şakl özgarsa, SVG va [Slint menyusi](../crates/desktop-ui/src/lib.rs) tasvirini birga yangilang. `cargo test --locked -p yk-desktop-ui` belgini 1× va 2× masshtabda tekşiradi.
