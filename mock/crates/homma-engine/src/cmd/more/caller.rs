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
    /// The flag its lines carry, where one typed without it would read another workspace.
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

/// The manifest that a call reads and a line typed in `cwd` with neither flag does not find:
/// `config` as it was given, and that of `dir` where it is there and is not the nearest at or above
/// `cwd`, which is the one the launcher hands on.
fn unfound(config: Option<PathBuf>, dir: Option<&Path>, cwd: Option<&Path>) -> Option<PathBuf> {
    if config.is_some() {
        return config;
    }
    let read = manifest_path(None, Some(dir?));
    let is = read.canonicalize().ok()?;
    let found = cwd?
        .ancestors()
        .map(|at| manifest_path(None, Some(at)))
        .find(|path| path.is_file());
    let finds = found.and_then(|path| path.canonicalize().ok()) == Some(is);
    (!finds).then_some(read)
}
