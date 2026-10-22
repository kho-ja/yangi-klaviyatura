// Windows resursini exe ichiga joylaydi (versiya ma'lumotlari).
//
// Antiviruslar nomlanish ma'lumotlarini tekshiradi: nomi, tavsifi va
// muallifi ko'rsatilgan dastur ishonchliroq ko'rinadi.
fn main() {
    println!("cargo:rerun-if-changed=windows-resource.rc");
    embed_resource::compile("windows-resource.rc", embed_resource::NONE);
}
