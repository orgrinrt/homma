//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface` run over a content repository, the host's config directory
//! under it.

use std::path::{Path, PathBuf};

use super::bin;

/// The host's config directory of a run over `root`.
pub fn config(root: &Path) -> PathBuf {
    root.join("host-config")
}

/// `homma surface <args>` over the content repository at `root`, the host's
/// config directory under it.
pub fn over(root: &Path, args: &[&str]) -> std::process::Output {
    std::fs::create_dir_all(config(root)).unwrap();
    bin()
        .arg("--config")
        .arg(root.join("homma.toml"))
        .arg("surface")
        .args(args)
        .env("CLAUDE_CONFIG_DIR", config(root))
        .output()
        .unwrap()
}
