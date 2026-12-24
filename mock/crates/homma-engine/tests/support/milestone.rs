//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A workspace with one repository, as the tests of `homma milestone` read it.

use std::path::Path;

use super::{committed_crate, git, git_in, minimal_config_toml};

/// A workspace with the repo `x` on `main`, one commit in, and the manifest.
pub fn workspace() -> (tempfile::TempDir, String) {
    let dir = tempfile::tempdir().unwrap();
    let cfg = dir.path().join("homma.toml");
    std::fs::write(&cfg, minimal_config_toml()).unwrap();
    committed_crate(dir.path(), "x");
    let cfg = cfg.to_str().unwrap().to_string();
    (dir, cfg)
}

pub fn commit_file(root: &Path, path: &str, content: &str) -> String {
    let full = root.join(path);
    std::fs::create_dir_all(full.parent().unwrap()).unwrap();
    std::fs::write(&full, content).unwrap();
    git_in(root, &["add", path]);
    git_in(root, &["commit", "-qm", &format!("test: edit {path}")]);
    let out = git()
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "HEAD"])
        .output()
        .unwrap();
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}
