//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The lines of the readmes that name a version name the one this package ships,
//! and a release moves each of them with the manifest.
//!
//! A reader copies the install line and the pin from one page. An install line
//! at another version installs another launcher or none, and a pin at an older
//! one runs an engine from before the launcher beside it.

use std::path::Path;

use homma_core::release::version_lines::{self, Moving};

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Each line, by its file from the repository's root and its text up to the
/// version.
const LINES: [(&str, &str); 4] = [
    ("README.md", "cargo install homma --version "),
    ("README.md", "homma_version = \""),
    ("README.md", "homma_tag     = \""),
    ("launcher/README.md", "cargo install homma --version "),
];

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the package sits under the repository's root")
}

#[test]
fn every_line_that_names_a_version_names_this_one() {
    for (file, head) in LINES {
        let text = std::fs::read_to_string(root().join(file)).unwrap();
        let named: Vec<&str> = text
            .lines()
            .filter_map(|l| l.strip_prefix(head))
            .map(|l| l.split(['"', ' ']).next().unwrap_or_default())
            .collect();
        assert_eq!(named, [VERSION], "{file}, the line `{head}`");
    }
}

#[test]
fn a_release_moves_every_one_of_them() {
    // Mutation: an entry taken out of `release.toml`, which leaves its line one behind the manifest
    // of the tag.
    let package = Moving {
        name: "homma".into(),
        dir:  "launcher".into(),
    };
    let planned = version_lines::planned(
        root(),
        &[package],
        &VERSION.parse().unwrap(),
        &"999.0.0".parse().unwrap(),
    )
    .unwrap();
    let mut moved: Vec<(String, String)> =
        planned.moved.into_iter().map(|m| (m.file, m.now)).collect();
    moved.sort();
    let mut every: Vec<(String, String)> = LINES
        .iter()
        .map(|(file, head)| {
            let close = if head.ends_with('"') { "\"" } else { "" };
            (file.to_string(), format!("{head}999.0.0{close}"))
        })
        .collect();
    every.sort();
    assert_eq!(moved, every);
}
