extern crate bindgen;
extern crate cmake;

use std::env;
use std::path::PathBuf;

fn main() {
    let dst = cmake::Config::new("vendor")
        .build_target("astcenc-avx2-static")
        .define("CLI", "OFF")
        .define("ISA_AVX2", "ON")
        .build();
    let mut lib_dir = dst.clone();
    lib_dir.push("build");
    lib_dir.push("source");
    println!("cargo:rustc-link-search=native={}", lib_dir.display());
    println!("cargo:rustc-link-lib=static=astcenc-avx2-static");

    // Link to libstdc++ on GNU
    let target = env::var("TARGET").unwrap();
    println!("TARGET={}", target);
    if target.contains("gnu") {
        println!("cargo:rustc-link-lib=stdc++");
    } else if target.contains("apple") {
        println!("APPLE");
        println!("cargo:rustc-link-lib=c++");
    }

    println!("cargo:rerun-if-changed=wrapper.h");

    let bindings = bindgen::Builder::default()
        .clang_arg("-xc++")
        .clang_arg("-std=c++14")
        .header("wrapper.h")
        .allowlist_function("astcenc_.*")
        .allowlist_type("astcenc_.*")
        .allowlist_recursively(true)
        .parse_callbacks(Box::new(bindgen::CargoCallbacks))
        .generate()
        .expect("Unable to generate bindings");

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Could not write bindings");

    println!("cargo:rerun-if-changed=build.rs");
}
