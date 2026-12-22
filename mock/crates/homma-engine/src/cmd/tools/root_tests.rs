//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The workspace root, and the refusal the targets without renki answer with: the parts of the tools
//! module that every target has.

use std::path::Path;

use super::{root, unix_only};

#[test]
fn what_a_target_without_renki_is_told_names_renki_and_unix() {
    let e = unix_only().to_string();
    assert!(e.contains("renki") && e.contains("unix only"), "{e}");
}

#[test]
fn the_root_is_the_manifests_directory_made_absolute() {
    assert_eq!(root(Path::new("/ws/homma.toml")), Path::new("/ws"));
    assert!(root(Path::new("homma.toml")).is_absolute());
}
