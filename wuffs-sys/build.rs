use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=wrapper.h");
    println!("cargo:rerun-if-changed=vendor/release/c/wuffs-v0.3.c");
    println!("cargo:rerun-if-changed=src/lib.c");

    let mut cfg = cc::Build::new();
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());

    cfg.opt_level(3)
        .define("WUFFS_IMPLEMENTATION", None)
        .include("vendor/release/c")
        .file("src/lib.c")
        .out_dir(out.clone())
        .compile("libwuffs.a");

    let bindings = bindgen::Builder::default()
        .header("wrapper.h")
        .allowlist_var("WUFFS_VERSION.*")
        .allowlist_type("wuffs_(base|png)__.*")
        .allowlist_function("wuffs_(base|png)__.*")
        .allowlist_var("WUFFS_(BASE|PNG)__.*")
        .allowlist_recursively(true)
        .parse_callbacks(Box::new(bindgen::CargoCallbacks))
        .generate()
        .expect("Failed to generate bindings");

    bindings
        .write_to_file(out.join("bindings.rs"))
        .expect("Failed to write bindings");
}
