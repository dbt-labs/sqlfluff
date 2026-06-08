//! Cargo build script for `sqlfluffrs_dialects`.
//!
//! The Rust dialect sources under `src/dialect/` are crate inputs. Downstream
//! Rust builds must not depend on SQLFluff's Python package or code-generation
//! environment.

use std::path::PathBuf;

fn main() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")
        .expect("CARGO_MANIFEST_DIR not set; this script must be run by cargo");

    let crate_root = PathBuf::from(manifest_dir);
    let mod_rs = crate_root.join("src").join("dialect").join("mod.rs");

    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={}", mod_rs.display());

    if !mod_rs.exists() {
        panic!(
            "\n\
             sqlfluffrs_dialects: generated Rust dialect sources are missing.\n\
             Expected entrypoint: {mod_rs}\n\
             This crate no longer generates dialect sources during Cargo builds; \
             use a SQLFluff revision that includes the generated Rust sources.\n",
            mod_rs = mod_rs.display()
        );
    }
}
