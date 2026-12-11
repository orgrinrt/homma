//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What git says of paths a writer would create or change in a work tree: which of them it does
//! not ignore.

use std::path::Path;

use super::{GitError, named};

/// Which of `paths`, relative to the work tree at `cwd`, git does not ignore, in the order given;
/// none where git answers that `cwd` lies in no work tree, which has nothing to ask, as
/// [`super::work_tree::locate`] tells it from git failing.
///
/// The paths go to one run of `git check-ignore` with the index read, so a tracked path is
/// answered as not ignored whatever pattern names it, and every ignore source git reads for the tree
/// answers: the tree's own ignore files, the clone's exclude file and the user's own excludes file.
/// A path need not exist, and a directory is named with a trailing slash.
///
/// # Errors
/// git could not be started, failed for a cause of its own, or `check-ignore` refused the paths.
pub fn not_ignored(cwd: &Path, paths: &[&str]) -> Result<Option<Vec<String>>, GitError> {
    if super::work_tree::locate(cwd)?.is_none() {
        return Ok(None);
    }
    if paths.is_empty() {
        return Ok(Some(Vec::new()));
    }
    let given: String = paths.iter().flat_map(|p| [*p, "\0"]).collect();
    let out = named(cwd, &["check-ignore", "-z", "--stdin"], &[], Some(&given))?;
    // Exit 0 says some path is ignored and 1 that none is; any other exit is git refusing.
    if !matches!(out.status, Some(0 | 1)) {
        return Err(GitError::Failed {
            command: out.command_line(),
            stderr:  out.stderr,
        });
    }
    let ignored: Vec<&str> = out.stdout.split('\0').filter(|p| !p.is_empty()).collect();
    Ok(Some(
        paths
            .iter()
            .filter(|p| !ignored.contains(p))
            .map(|p| (*p).to_string())
            .collect(),
    ))
}

#[cfg(test)]
#[path = "../git_ignored_tests.rs"]
mod tests;
