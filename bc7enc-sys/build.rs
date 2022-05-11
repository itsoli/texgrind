extern crate bindgen;
extern crate cmake;

use std::env;
use std::path::PathBuf;

fn main() {
    let dst = cmake::Config::new("vendor")
        .build_target("bc7enc-static")
        .define("SIMD", "avx2")
        .define("SUPPORT_BC7E", "ON")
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
