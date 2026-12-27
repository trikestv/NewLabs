use std::{env, fs, path::PathBuf};
/// Le plugin est compilé avant (`npm run build:vst3`) puis rangé dans l'application. Sans lui, elle marche pareil, mais ne propose pas de l'installer.
fn main() {
    let r = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../../packages/plugin/target"); let f = [env::var("TARGET").map(|t| r.join(t).join("release/newlabs_plugin.dll")).unwrap(), r.join("release/newlabs_plugin.dll")]; for x in &f { println!("cargo:rerun-if-changed={}", x.display()); }
    let b = f.iter().find_map(|x| fs::read(x).ok()).unwrap_or_default(); if b.is_empty() && env::var("PROFILE").as_deref() == Ok("release") && env::var("CARGO_CFG_WINDOWS").is_ok() { println!("cargo:warning=Plugin VST3 absent : lance d'abord « npm run build:vst3 »"); } fs::write(PathBuf::from(env::var("OUT_DIR").unwrap()).join("NewLabs.vst3"), b).unwrap();
    tauri_build::build()
}
