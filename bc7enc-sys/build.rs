extern crate bindgen;
extern crate cmake;

use std::env;
use std::path::PathBuf;

fn target_isa() -> Option<&'static str> {
    let cfg_target_feature = env::var("CARGO_CFG_TARGET_FEATURE").unwrap();
    let target_features = cfg_target_feature.split(",").collect::<Vec<&str>>();
    if target_features.contains(&"avx2") {
        Some("avx2")
    } else if target_features.contains(&"avx") {
        Some("avx")
    } else if target_features.contains(&"sse4.1") || target_features.contains(&"sse4.2") {
        Some("sse4")
    } else if target_features.contains(&"sse2") {
        Some("sse2")
    } else if target_features.contains(&"neon") {
        Some("neon")
    } else {
        None
    }
}

fn main() {
    let isa = target_isa();

    let dst = cmake::Config::new("vendor")
        .build_target("bc7enc-static")
        .define("SIMD", isa.unwrap_or_default())
        .define("SUPPORT_BC7E", if isa.is_some() { "ON" } else { "OFF" })
        .define("CLI", "OFF")
        .build();
    let mut lib_dir = dst.clone();
    lib_dir.push("build");
    lib_dir.push(".");
    println!("cargo:rustc-link-search=native={}", lib_dir.display());
    println!("cargo:rustc-link-lib=static=bc7enc-static");

    // Link to libstdc++ on GNU
    let target = env::var("TARGET").unwrap();
    println!("TARGET={}", target);
    if target.contains("gnu") {
        println!("cargo:rustc-link-lib=stdc++");
    } else if target.contains("apple") {
        println!("APPLE");
        println!("cargo:rustc-link-lib=c++");
    }

    let bindings = bindgen::Builder::default()
        .clang_arg("-xc++")
        .clang_arg("-std=c++11")
        .header("wrapper.h")
        .allowlist_type("ispc.*")
        .allowlist_function("ispc.*")
        .allowlist_type("rgbcx.*")
        .allowlist_function("rgbcx.*")
        .allowlist_var("rgbcx.*")
        .allowlist_recursively(true)
        .parse_callbacks(Box::new(bindgen::CargoCallbacks))
        .generate()
        .expect("Unable to generate bindings");

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Could not write bindings");

    println!("cargo:rerun-if-changed=wrapper.h");
    println!("cargo:rerun-if-changed=build.rs");
}
