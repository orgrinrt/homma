//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The git work tree a directory lies in.

use std::path::{Path, PathBuf};

use super::{GitError, trimmed};

/// The root of the innermost git work tree `dir` lies in, as git resolves it from that directory:
/// a linked worktree inside another tree's directory is the tree of what lies under it, and the
/// outer tree's of the rest.
///
/// # Errors
/// `dir` lies in no git work tree, or git could not be started.
pub fn toplevel(dir: &Path) -> Result<PathBuf, GitError> {
    Ok(trimmed(dir, &["rev-parse", "--show-toplevel"])?.into())
}
