use ispc::{Architecture, TargetISA};
use std::env;

fn target_arch() -> Option<ispc::Architecture> {
    match env::var("CARGO_CFG_TARGET_ARCH").ok().as_deref() {
        Some("aarch64") => Some(Architecture::Aarch64),
        Some("x86_64") => Some(Architecture::X64),
        _ => None,
    }
}

fn target_isa() -> Option<ispc::TargetISA> {
    let cfg_target_feature = env::var("CARGO_CFG_TARGET_FEATURE").unwrap();
    let target_features = cfg_target_feature.split(',').collect::<Vec<&str>>();
    if target_features.contains(&"avx2") {
        Some(TargetISA::AVX2i32x16)
    } else if target_features.contains(&"avx") {
        Some(TargetISA::AVX1i32x16)
    } else if target_features.contains(&"sse4.1") || target_features.contains(&"sse4.2") {
        Some(TargetISA::SSE4i32x8)
    } else if target_features.contains(&"sse2") {
        Some(TargetISA::SSE2i32x8)
    } else if target_features.contains(&"neon") {
        Some(TargetISA::Neoni32x8)
    } else {
        None
    }
}

fn main() {
    let arch = target_arch().expect("No supported target architecture");
    let isa = target_isa().expect("No supported SIMD target ISA");

    ispc::Config::new()
        .target_arch(arch)
        .target_isa(isa)
        .file("vendor/bc7e.ispc")
        .wno_perf()
        .woff()
        .compile("bc7e");

    println!("cargo:rerun-if-changed=vendor");
    println!("cargo:rerun-if-changed=build.rs");
}
