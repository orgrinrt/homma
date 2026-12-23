//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! A merge of two commits made without the working tree, and what is open in one.

use std::path::Path;

use super::paths::fields;
use super::{GitError, named, sha, trimmed};

/// What two commits make merged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Merged {
    /// The tree of the merge.
    Tree(String),
    /// The files they conflict at.
    Conflicts(Vec<String>),
}

/// What `ours` and `theirs` make merged, without touching the working tree.
///
/// # Errors
/// git found no commit the two share, or could not merge them for a cause of its own.
pub fn merged(cwd: &Path, ours: &str, theirs: &str) -> Result<Merged, GitError> {
    let args = ["merge-tree", "--write-tree", "--name-only", "--no-messages", "-z", ours, theirs];
    let out = named(cwd, &args, &[], None)?;
    // the tree comes first, whether or not it holds conflicts, then a file a field
    let mut found = fields(&out.stdout);
    match out.status {
        Some(0) if found.len() == 1 => Ok(Merged::Tree(found.remove(0))),
        Some(1) if !found.is_empty() => Ok(Merged::Conflicts(found.split_off(1))),
        _ => {
            Err(GitError::Failed {
                command: out.command_line(),
                stderr:  out.stderr,
            })
        },
    }
}

/// The commit of `tree` on `ours` and `theirs`, on no branch.
pub fn merge_commit(
    cwd: &Path,
    tree: &str,
    ours: &str,
    theirs: &str,
    subject: &str,
) -> Result<String, GitError> {
    trimmed(cwd, &[
        "commit-tree",
        tree,
        "-p",
        ours,
        "-p",
        theirs,
        "-m",
        subject,
    ])
}

/// What is begun in the working tree at `cwd` and not ended, in git's word for it.
#[must_use]
pub fn under_way(cwd: &Path) -> Option<&'static str> {
    [
        ("MERGE_HEAD", "merge"),
        ("CHERRY_PICK_HEAD", "cherry-pick"),
        ("REVERT_HEAD", "revert"),
    ]
    .into_iter()
    .find_map(|(head, what)| sha(cwd, head).is_ok().then_some(what))
}

/// How many commits `head` holds that `over` does not, or, with no `over`, that no branch of
/// `remote` the clone knows of does.
pub fn gained(cwd: &Path, head: &str, over: Option<&str>, remote: &str) -> Result<usize, GitError> {
    let known = over.map_or_else(|| format!("--remotes={remote}"), str::to_string);
    let count = trimmed(cwd, &["rev-list", "--count", head, "--not", &known])?;
    Ok(count.parse().unwrap_or(0))
}

/// Whether the history of the clone at `cwd` is cut short.
pub fn is_shallow(cwd: &Path) -> Result<bool, GitError> {
    Ok(trimmed(cwd, &["rev-parse", "--is-shallow-repository"])? == "true")
}
