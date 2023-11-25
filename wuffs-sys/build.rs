use std::env;
use std::path::PathBuf;

fn main() {
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let mut cc_builder = cc::Build::new();

    cc_builder.flag_if_supported("/arch:AVX");

    cc_builder
        .define("WUFFS_IMPLEMENTATION", None)
        .include("vendor/release/c")
        .file("src/lib.c")
        .static_crt(true)
        .out_dir(out.clone())
        .compile("libwuffs");

    let bindings = bindgen::Builder::default()
        .header("wrapper.h")
        .allowlist_var("WUFFS_VERSION.*")
        .allowlist_type("wuffs_(base|png)__.*")
        .allowlist_function("wuffs_(base|png)__.*")
        .allowlist_var("WUFFS_(BASE|PNG)__.*")
        .allowlist_recursively(true)
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("Failed to generate bindings");

    bindings
        .write_to_file(out.join("bindings.rs"))
        .expect("Failed to write bindings");

    println!("cargo:rerun-if-changed=wrapper.h");
    println!("cargo:rerun-if-changed=vendor/release/c/wuffs-v0.4.c");
    println!("cargo:rerun-if-changed=src/lib.c");
    println!("cargo:rerun-if-changed=build.rs");
}
