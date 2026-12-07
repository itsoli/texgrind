extern crate bindgen;
extern crate cmake;

use std::env;
use std::path::PathBuf;

fn target_isa() -> Option<&'static str> {
    let cfg_target_feature = env::var("CARGO_CFG_TARGET_FEATURE").unwrap();
    let target_features = cfg_target_feature.split(',').collect::<Vec<&str>>();
    if target_features.contains(&"avx2") {
        Some("avx2")
    } else if target_features.contains(&"sse4.1") {
        Some("sse4.1")
    } else if target_features.contains(&"sse2") {
        Some("sse2")
    } else if target_features.contains(&"neon") {
        Some("neon")
    } else {
        None
    }
}

fn bool_str(b: bool) -> &'static str {
    if b {
        "ON"
    } else {
        "OFF"
    }
}

fn main() {
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap();
    let target_vendor = env::var("CARGO_CFG_TARGET_VENDOR").unwrap();

    let isa = target_isa().expect("No supported SIMD target ISA");
    let lib_target = &format!("astcenc-{}-static", isa);

    let mut cmake_config = cmake::Config::new("vendor");
    cmake_config
        .build_target(lib_target)
        .define("ASTCENC_ISA_AVX2", bool_str(isa == "avx2"))
        .define("ASTCENC_ISA_SSE41", bool_str(isa == "sse4.1"))
        .define("ASTCENC_ISA_SSE2", bool_str(isa == "sse2"))
        .define("ASTCENC_ISA_NEON", bool_str(isa == "neon"))
        .define("ASTCENC_ISA_NATIVE", bool_str(isa == "native"))
        .define("ASTCENC_CLI", "OFF")
        .define("ASTCENC_WERROR", "OFF");
    if target_env == "msvc" {
        cmake_config
            .static_crt(true)
            .configure_arg("-DCMAKE_MSVC_RUNTIME_LIBRARY=MultiThreaded");
    }
    let dst = cmake_config.build();

    let mut lib_dir = dst;
    lib_dir.push("build");
    lib_dir.push("Source");
    if target_env == "msvc" {
        lib_dir.push(cmake_config.get_profile());
    }
    println!("cargo:rustc-link-search=native={}", lib_dir.display());
    println!("cargo:rustc-link-lib=static={}", lib_target);

    // Link to libstdc++ on GNU
    if target_env == "gnu" {
        println!("cargo:rustc-link-lib=stdc++");
    } else if target_vendor == "apple" {
        println!("cargo:rustc-link-lib=c++");
    }

    let bindings = bindgen::Builder::default()
        .clang_arg("-xc++")
        .clang_arg("-std=c++14")
        .header("wrapper.h")
        .allowlist_function("astcenc_.*")
        .allowlist_type("astcenc_.*")
        .allowlist_recursively(true)
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("Unable to generate bindings");

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Could not write bindings");

    println!("cargo:rerun-if-changed=wrapper.h");
    println!("cargo:rerun-if-changed=vendor");
    println!("cargo:rerun-if-changed=build.rs");
}
