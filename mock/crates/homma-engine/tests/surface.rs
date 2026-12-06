//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface`, run over a content repository.

mod support;

use homma_org::surface_keys::{GUARDED, Guarded};

/// `homma surface <args>` over a manifest holding `extra` after the smallest
/// one.
fn surface(extra: &str, args: &[&str]) -> std::process::Output {
    let d = tempfile::tempdir().unwrap();
    let manifest = d.path().join("homma.toml");
    std::fs::write(&manifest, support::minimal_config_toml() + extra).unwrap();
    support::bin()
        .arg("--config")
        .arg(&manifest)
        .arg("surface")
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn guarded_prints_the_host_version_and_every_entry_and_every_added_one() {
    let out = surface("\n[surface]\nguarded = [[\"myTool\", \"grants\"]]\n", &[
        "guarded",
    ]);
    assert!(out.status.success(), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let version: toml::Table = toml::from_str(GUARDED).unwrap();
    let version = version["host_version"].as_str().unwrap();
    assert!(
        lines[0].contains(version),
        "the first line names the host version: {text}"
    );
    let mut entries: Vec<String> = Guarded::shipped()
        .entries()
        .iter()
        .map(|e| e.as_slice().join("."))
        .collect();
    entries.push("myTool.grants".into());
    assert_eq!(
        lines[1 ..],
        entries.iter().map(String::as_str).collect::<Vec<_>>()[..]
    );
}
