//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What `git status` says of a work tree, each entry with its two columns.

use std::path::Path;

use super::{GitError, git};

/// The paths `git status` reports as untracked.
pub fn untracked(cwd: &Path) -> Result<Vec<String>, GitError> {
    Ok(status(cwd, &["--untracked-files=all"])?
        .into_iter()
        .filter(|(xy, _)| xy == "??")
        .map(|(_, p)| p)
        .collect())
}

/// The paths `git status` reports as modified, staged or not, tracked only.
pub fn modified(cwd: &Path) -> Result<Vec<String>, GitError> {
    Ok(status(cwd, &[])?
        .into_iter()
        .filter(|(xy, _)| xy != "??")
        .map(|(_, p)| p)
        .collect())
}

/// One entry of `git status --porcelain -z`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusEntry {
    /// The two status columns, the index's and the working tree's, as git
    /// prints them, a space included.
    pub xy:   String,
    /// The path, as named and never quoted.
    pub path: String,
    /// Where a rename or a copy, in either column, came from.
    pub from: Option<String>,
}

/// Each entry of `git status --porcelain -z` with `extra` after it, in the
/// order git gives them.
pub fn status_entries(cwd: &Path, extra: &[&str]) -> Result<Vec<StatusEntry>, GitError> {
    let mut args = vec!["status", "--porcelain", "-z"];
    args.extend_from_slice(extra);
    let out = git(cwd, &args)?.stdout;
    let mut fields = out.split('\0');
    let mut entries = Vec::new();
    while let Some(field) = fields.next() {
        // the two columns may open with a space, so nothing is trimmed
        let (Some(xy), Some(path)) = (field.get(.. 2), field.get(3 ..)) else {
            continue;
        };
        let from = if xy.contains(['R', 'C']) { fields.next().map(str::to_string) } else { None };
        entries.push(StatusEntry {
            xy: xy.to_string(),
            path: path.to_string(),
            from,
        });
    }
    Ok(entries)
}

/// Each entry of `git status --porcelain -z` as its two status columns and
/// its path; a rename's or copy's source is passed over.
fn status(cwd: &Path, extra: &[&str]) -> Result<Vec<(String, String)>, GitError> {
    Ok(status_entries(cwd, extra)?
        .into_iter()
        .map(|e| (e.xy, e.path))
        .collect())
}
