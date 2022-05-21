use std::env;
use std::path::PathBuf;

fn main() {
    let target = env::var("TARGET").unwrap();
    let stdlib: Option<&str> = if target.contains("gnu") {
        Some("stdc++")
    } else if target.contains("apple") {
        Some("c++")
    } else {
        None
    };

    cc::Build::new()
        .cpp(true)
        .flag_if_supported("-std=c++11")
        .include("vendor/")
        .files(&[
            // "vendor/bc7enc.cpp",
            // "vendor/bc7decomp.cpp",
            // "vendor/bc7decomp_ref.cpp",
            "vendor/rgbcx.cpp",
            // "vendor/ert.cpp",
        ])
        .cpp_link_stdlib(stdlib)
        .warnings(false)
        .compile("bc7enc");

    let bindings = bindgen::Builder::default()
        .clang_arg("-xc++")
        .clang_arg("-std=c++11")
        .header("wrapper.h")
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
