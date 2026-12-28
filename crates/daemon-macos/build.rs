use std::{env, fs, io::Write, path::PathBuf, process::Command};

fn write_wav_array(out: &mut impl Write, name: &str, bytes: &[u8]) {
    writeln!(out, "static const uint8_t {name}[] = {{").expect("write header");
    for chunk in bytes.chunks(16) {
        write!(out, "    ").expect("write indent");
        for b in chunk {
            write!(out, "0x{b:02x},").expect("write byte");
        }
        writeln!(out).expect("write newline");
    }
    writeln!(out, "}};").expect("write close");
    writeln!(out, "static const size_t {name}_len = {};", bytes.len()).expect("write len");
}

fn main() {
    println!("cargo:rerun-if-changed=src/status.m");
    println!("cargo:rerun-if-changed=assets/intro.wav");
    println!("cargo:rerun-if-changed=assets/tap.wav");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    if !cfg!(target_os = "macos") {
        println!("cargo:warning=AppKit requires a native Mac build for linking");
        return;
    }
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    let sounds_header = out_dir.join("sounds.h");
    let intro_bytes = fs::read("assets/intro.wav").expect("assets/intro.wav");
    let tap_bytes = fs::read("assets/tap.wav").expect("assets/tap.wav");
    {
        let mut f = fs::File::create(&sounds_header).expect("create sounds.h");
        writeln!(f, "#pragma once\n#include <stddef.h>\n#include <stdint.h>").expect("header");
        write_wav_array(&mut f, "yk_intro_wav", &intro_bytes);
        write_wav_array(&mut f, "yk_tap_wav", &tap_bytes);
    }

    let object = out_dir.join("status.o");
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
            "-I",
        ])
        .arg(&out_dir)
        .args([
            "-c",
            "src/status.m",
            "-o",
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
