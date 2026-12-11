use std::env;
use std::fs;
use std::path::PathBuf;

#[path = "../silabs-csdk/ble-link.rs"]
mod ble_link;

fn main() {
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    // Remove stale custom defmt.x if present (breaks _defmt_timestamp linking).
    let stale_defmt = out.join("defmt.x");
    if stale_defmt.exists() {
        fs::remove_file(&stale_defmt).unwrap();
    }
    fs::copy("memory.x", out.join("memory.x")).unwrap();
    println!("cargo:rustc-link-search={}", out.display());

    println!("cargo:rustc-link-arg-bins=--nmagic");
    println!("cargo:rustc-link-arg-bins=-Tlink.x");
    println!("cargo:rustc-link-arg-bins=-Tdefmt.x");

    if env::var("CARGO_FEATURE_BLE_EMPTY").is_ok() {
        ble_link::link_ble_runtime();
    }

    println!("cargo:rerun-if-changed=memory.x");
    println!("cargo:rerun-if-changed=../silabs-csdk/ble-link.rs");
}
