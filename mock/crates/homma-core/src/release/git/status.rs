//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What `git status` says of a work tree, each entry with its two columns.

use std::path::Path;

use super::{COMPARES, GitError, checked, git, named};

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
    Ok(entries(&git(cwd, &arguments(extra))?.stdout))
}

/// The same, and the first directory outside its submodules that git says it could not open, in which
/// it lists nothing.
pub fn status_whole(
    cwd: &Path,
    extra: &[&str],
) -> Result<(Vec<StatusEntry>, Option<String>), GitError> {
    // the words of git's warning are read, so they are asked for as they are written
    let ask = |extra: &[&str]| checked(named(cwd, &arguments(extra), &[("LC_ALL", "C")], None)?);
    let out = ask(extra)?;
    let warned = unopened(&out.stderr).is_some();
    // one in a submodule is named by its path in there, and holds nothing of this repository
    let outside = [extra, &["--ignore-submodules=all"]].concat();
    let what = if warned { unopened(&ask(&outside)?.stderr) } else { None };
    Ok((entries(&out.stdout), what))
}

/// The directory the first warning of `said` names as one that could not be opened.
fn unopened(said: &str) -> Option<String> {
    let opens = "could not open directory '";
    let (_, rest) = said.lines().find_map(|line| line.split_once(opens))?;
    let end = rest.rfind("': ").unwrap_or(rest.len());
    Some(rest[.. end].to_string())
}

fn arguments<'a>(extra: &[&'a str]) -> Vec<&'a str> {
    let status = ["status", "--porcelain", "-z"];
    COMPARES
        .iter()
        .chain(&status)
        .chain(extra)
        .copied()
        .collect()
}

fn entries(out: &str) -> Vec<StatusEntry> {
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
    entries
}

/// Each entry of `git status --porcelain -z` as its two status columns and
/// its path; a rename's or copy's source is passed over.
fn status(cwd: &Path, extra: &[&str]) -> Result<Vec<(String, String)>, GitError> {
    Ok(status_entries(cwd, extra)?
        .into_iter()
        .map(|e| (e.xy, e.path))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_directory_a_warning_names_is_read_whole() {
        // Mutation: the name ended at the first mark of a quote, or a warning of another thing read.
        let named =
            "warning: x\nwarning: could not open directory 'it's: here/': Permission denied\n";
        assert_eq!(unopened(named).as_deref(), Some("it's: here/"));
        assert_eq!(
            unopened("warning: could not open 'x': No such file\n"),
            None
        );
        assert_eq!(unopened(""), None);
    }
}
