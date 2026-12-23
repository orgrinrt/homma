//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The call an answer is said to: the root whose store keeps a rest, and the manifest the lines of
//! the answer are to name, so that each reads the workspace the call read.

use std::path::{Path, PathBuf};

use super::line::{Above, Word};
use crate::cli::values::named;
use crate::cli::{Config, Homma};
use crate::cmd::manifest_path;

/// The call an answer is said to.
pub struct Caller<'a> {
    pub(super) root:     &'a Path,
    /// The flag its lines carry, where they are to name the workspace.
    pub(super) manifest: Option<Above>,
}

impl<'a> Caller<'a> {
    /// The call over `root` whose line was read on this thread, made in the working directory.
    pub fn here(root: &'a Path) -> Self {
        let (config, dir) = named();
        let cwd = std::env::current_dir().ok();
        let manifest = unfound(config, dir.as_deref(), cwd.as_deref())
            .and_then(|path| Word::read(path.to_str()?).ok())
            .map(|path| Above::of::<Homma, Config, _>(&path));
        Self {
            root,
            manifest,
        }
    }
}

/// The manifest a line typed in `cwd` is to name: `config` as it was given, and that of `dir` where it
/// is there and there is none at or above `cwd`, or the nearest lies in another directory. A workspace is
/// a directory, so two that share a manifest by a link are two.
fn unfound(config: Option<PathBuf>, dir: Option<&Path>, cwd: Option<&Path>) -> Option<PathBuf> {
    if config.is_some() {
        return config;
    }
    let dir = dir?;
    let holds = |at: &Path| manifest_path(None, Some(at)).is_file();
    if !holds(dir) {
        return None;
    }
    let found = cwd.and_then(|cwd| cwd.ancestors().find(|at| holds(at)));
    let same = found
        .zip(dir.canonicalize().ok())
        .is_some_and(|(at, dir)| at.canonicalize().is_ok_and(|at| at == dir));
    (!same).then(|| manifest_path(None, Some(dir)))
}
