use std::env;
use std::path::PathBuf;

fn main() {
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap();
    let target_vendor = env::var("CARGO_CFG_TARGET_VENDOR").unwrap();

    let mut cc_builder = cc::Build::new();
    cc_builder
        .cpp(true)
        .include("vendor/")
        .files(&[
            // "vendor/bc7enc.cpp",
            // "vendor/bc7decomp.cpp",
            // "vendor/bc7decomp_ref.cpp",
            "vendor/rgbcx.cpp",
            // "vendor/ert.cpp",
        ])
        .warnings(false);
    if target_env == "msvc" {
        cc_builder.static_crt(true);
    } else {
        cc_builder.flag("-std=c++14");
    }
    if target_env == "gnu" {
        cc_builder.cpp_link_stdlib("stdc++");
    } else if target_vendor == "apple" {
        cc_builder.cpp_link_stdlib("c++");
    }
    cc_builder.compile("bc7enc");

    let bindings = bindgen::Builder::default()
        .clang_arg("-xc++")
        .clang_arg("-std=c++14")
        .header("wrapper.h")
        .allowlist_type("rgbcx.*")
        .allowlist_function("rgbcx.*")
        .allowlist_var("rgbcx.*")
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
