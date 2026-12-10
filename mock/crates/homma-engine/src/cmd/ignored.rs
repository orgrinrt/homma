//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The ask of git every writer of a path in a tree makes before it writes.
//!
//! A path git does not ignore is never written: it would show in the tree's status, or it is
//! tracked and a write would change the tree's own content. The one function here is the ask of
//! the place writer, the generation by class, the regen's wrappers and local file and `homma local
//! set`, so each refuses with the same line.

use std::path::Path;

use anyhow::{Context, Result, anyhow};
use homma_api::{ContainedPath, Root};
use homma_core::release::git;

/// Refuse where git does not ignore one of `paths`, each relative to the tree at `tree`: one line
/// a path, saying it is not ignored in this tree and that an ignore file of the tree is to name it.
/// A directory is named with a trailing slash. Nothing is asked where `tree` is no git work tree.
///
/// # Errors
/// A path is not ignored, or git could not be asked.
pub(crate) fn require(tree: &Path, paths: &[&str]) -> Result<()> {
    let left = git::not_ignored(tree, paths)
        .with_context(|| {
            format!(
                "asking git of the paths to be written in {}",
                tree.display()
            )
        })?
        .unwrap_or_default();
    if left.is_empty() {
        return Ok(());
    }
    let lines: Vec<String> = left
        .iter()
        .map(|p| {
            format!(
                "{p} is not ignored in this tree, and an ignore file of the tree is to name it \
                 before homma writes it"
            )
        })
        .collect();
    Err(anyhow!("{}", lines.join("\n")))
}

/// The same for the one file `target` that `root` proved, asked by its path under `root`.
///
/// # Errors
/// As [`require`].
pub(crate) fn require_target(root: &Root, target: &ContainedPath) -> Result<()> {
    let tree = root.as_abs().as_path();
    let Ok(rel) = target.as_path().strip_prefix(tree) else {
        return Ok(());
    };
    require(tree, &[&rel.to_string_lossy()])
}
