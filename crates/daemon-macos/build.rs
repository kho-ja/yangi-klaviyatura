use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=src/status.m");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    if !cfg!(target_os = "macos") {
        println!("cargo:warning=AppKit requires a native Mac build for linking");
        return;
    }
    let object = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR")).join("status.o");
    let arch = if env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("aarch64") {
        "arm64"
    } else {
        "x86_64"
    };
    assert!(Command::new("xcrun")
        .args([
            "clang",
            "-arch",
            arch,
            "-fobjc-arc",
            "-fblocks",
            "-c",
            "src/status.m",
            "-o"
        ])
        .arg(&object)
        .status()
        .expect("clang")
        .success());
    println!("cargo:rustc-link-arg={}", object.display());
    for name in ["AppKit", "Carbon", "ApplicationServices"] {
        println!("cargo:rustc-link-lib=framework={name}");
    }
    println!("cargo:rustc-link-lib=objc");
}
