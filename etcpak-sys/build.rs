use std::env;
use std::path::PathBuf;

fn is_target_feature_supported(feature: &str) -> bool {
    if let Ok(cfg_target_feature) = env::var("CARGO_CFG_TARGET_FEATURE") {
        return cfg_target_feature.split(',').any(|x| x == feature);
    }
    false
}

fn main() {
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap();
    let target_vendor = env::var("CARGO_CFG_TARGET_VENDOR").unwrap();

    let mut cc_builder = cc::Build::new();
    cc_builder
        .cpp(true)
        .include("vendor/")
        .files(&[
            "vendor/Dither.cpp",
            "vendor/ProcessRGB.cpp",
            "vendor/Tables.cpp",
        ])
        .warnings(false);
    if target_env == "msvc" {
        cc_builder
            .static_crt(true)
            .define("_CRT_SECURE_NO_DEPRECATE", None)
            .define("_CRT_NONSTDC_NO_DEPRECATE", None)
            .define("WIN32_LEAN_AND_MEAN", None)
            .define("NOMINMAX", None)
            .define("_USE_MATH_DEFINES", None);
        if is_target_feature_supported("fma") {
            cc_builder.flag("/fp:fast");
        }
        if is_target_feature_supported("sse4.1") {
            cc_builder.define("__SSE4_1__", None);
        }
        if is_target_feature_supported("avx2") {
            cc_builder.flag("/arch:AVX2");
        }
    } else {
        cc_builder
            .flag("-std=c++14")
            .flag("-Wno-logical-not-parentheses")
            .flag("-Wno-shift-overflow");
        if is_target_feature_supported("bmi1") {
            cc_builder.flag("-mbmi");
        }
        if is_target_feature_supported("fma") {
            cc_builder.flag("-mfma");
        }
        if is_target_feature_supported("sse4.1") {
            cc_builder.flag("-msse4.1");
        }
        if is_target_feature_supported("avx2") {
            cc_builder.flag("-mavx2");
        }
    }
    if target_env == "gnu" {
        cc_builder.cpp_link_stdlib("stdc++");
    } else if target_vendor == "apple" {
        cc_builder.cpp_link_stdlib("c++");
    }
    cc_builder.compile("etcpak");

    let bindings = bindgen::Builder::default()
        .clang_arg("-xc++")
        .clang_arg("-std=c++14")
        .header("wrapper.h")
        .allowlist_function("CompressEtc[12].*")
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
