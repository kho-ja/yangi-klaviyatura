// Windows resursini exe ichiga joylaydi (versiya ma'lumotlari).
//
// Antiviruslar nomlanish ma'lumotlarini tekshiradi: nomi, tavsifi va
// muallifi ko'rsatilgan dastur ishonchliroq ko'rinadi.
fn main() {
    println!("cargo:rerun-if-changed=windows-resource.rc");
    println!("cargo:rerun-if-changed=active.ico");
    println!("cargo:rerun-if-changed=off.ico");
    for name in ["old", "exception", "unavailable", "error"] {
        println!("cargo:rerun-if-changed={name}.ico");
    }
    println!("cargo:rerun-if-changed=../desktop-ui/src/journey.slint");
    let version = env!("CARGO_PKG_VERSION");
    let rc = std::fs::read_to_string("windows-resource.rc")
        .unwrap()
        .replace(
            "YK_VERSION_NUM",
            &format!("{},0", version.replace('.', ",")),
        )
        .replace("YK_VERSION_STR", &format!("\"{version}\""));
    let path = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("desktop.rc");
    std::fs::write(&path, rc).unwrap();
    embed_resource::compile(path, embed_resource::NONE);
}
