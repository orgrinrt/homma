//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The key the launcher reads a built file's rows under is the key the release
//! writes them for.
//!
//! The repository declares its engine as a built file in its root manifest, and
//! the declaration's `pin_key` is the table a pinning repository's manifest
//! takes the file's rows under. The launcher reads that table by the key its
//! descriptor holds. The two live in different crates and nothing links them: a
//! rename in one compiles, ships, and leaves every release writing rows that no
//! launcher reads.
//!
//! The engine's own side, that `homma_built` is a key its manifest accepts, is
//! `the_pin_survives_the_engine.rs`'s.

use std::path::{Path, PathBuf};

/// The `pin_key` of every built file the manifest text declares for `package`,
/// in the order declared, from `[[workspace.metadata.homma.built]]` at a virtual
/// root and `[[package.metadata.homma.built]]` at a root package.
///
/// A parse and not a scan, so a declaration spelt another way TOML allows is
/// still read.
fn pin_keys_declared_for(manifest: &str, package: &str) -> Vec<String> {
    let doc: toml::Value = toml::from_str(manifest).expect("the manifest does not parse");
    ["workspace", "package"]
        .iter()
        .filter_map(|table| doc.get(table))
        .filter_map(|t| t.get("metadata"))
        .filter_map(|m| m.get("homma"))
        .filter_map(|h| h.get("built"))
        .filter_map(toml::Value::as_array)
        .flatten()
        .filter(|d| d.get("package").and_then(toml::Value::as_str) == Some(package))
        .filter_map(|d| d.get("pin_key").and_then(toml::Value::as_str))
        .map(str::to_owned)
        .collect()
}

/// The repository root, from this crate's manifest directory.
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the launcher sits one directory under the repo root")
        .to_path_buf()
}

#[test]
fn the_built_key_of_the_descriptor_is_the_pin_key_the_root_manifest_declares() {
    let at = repo_root().join("Cargo.toml");
    let manifest = std::fs::read_to_string(&at).expect("the root manifest");
    assert_eq!(
        pin_keys_declared_for(&manifest, homma::TOOL.engine_crate),
        vec![homma::TOOL.pin_keys.built.to_owned()],
        "the declaration of `{}` in {} does not give the key the launcher reads rows under",
        homma::TOOL.engine_crate,
        at.display()
    );
}

#[test]
fn the_declaration_read_above_can_differ_from_the_descriptor() {
    // Each way the check above fails, so a reader that answered the descriptor's
    // own key whatever it was given, or read nothing and compared nothing, is
    // caught here and not by the test that reads the real manifest.
    let declared = |key: &str| {
        format!(
            "[workspace]\nmembers = []\n\n[[workspace.metadata.homma.built]]\ndir = \"mock\"\n\
             package = \"{}\"\nbin = \"{}\"\npin_key = \"{key}\"\n",
            homma::TOOL.engine_crate,
            homma::TOOL.engine_crate
        )
    };
    let want = vec![homma::TOOL.pin_keys.built.to_owned()];

    assert_eq!(
        pin_keys_declared_for(
            &declared(homma::TOOL.pin_keys.built),
            homma::TOOL.engine_crate
        ),
        want,
        "the control: a declaration with the descriptor's key is read as it"
    );
    assert_ne!(
        pin_keys_declared_for(&declared("homma_built_x"), homma::TOOL.engine_crate),
        want,
        "a declaration with another key reads as the descriptor's"
    );
    assert_ne!(
        pin_keys_declared_for("[workspace]\nmembers = []\n", homma::TOOL.engine_crate),
        want,
        "a manifest declaring nothing reads as the descriptor's key"
    );
    assert_ne!(
        pin_keys_declared_for(&declared(homma::TOOL.pin_keys.built), "another-package"),
        want,
        "a declaration for another package reads as the engine's"
    );
}

#[test]
fn a_root_package_declares_under_package_and_is_read_too() {
    let manifest = format!(
        "[package]\nname = \"p\"\nversion = \"0.1.0\"\n\n[[package.metadata.homma.built]]\n\
         dir = \".\"\npackage = \"{}\"\nbin = \"b\"\npin_key = \"homma_built\"\n",
        homma::TOOL.engine_crate
    );
    assert_eq!(
        pin_keys_declared_for(&manifest, homma::TOOL.engine_crate),
        vec!["homma_built".to_owned()]
    );
}
