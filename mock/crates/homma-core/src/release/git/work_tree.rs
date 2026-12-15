//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The git work tree a directory lies in, as git answers it.

use std::path::{Path, PathBuf};

use super::{GitError, named};

/// A git work tree, as git resolves it from a directory inside it: its root, its own git directory
/// and the common one it shares with every tree of its clone, each absolute.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkTree {
    root:   PathBuf,
    git:    PathBuf,
    common: PathBuf,
}

impl WorkTree {
    /// The root of the tree.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The tree's own git directory: the common one for a clone's own tree, the worktree's own
    /// under it for a linked worktree.
    #[must_use]
    pub fn git_dir(&self) -> &Path {
        &self.git
    }

    /// The git directory every tree of the clone shares.
    #[must_use]
    pub fn common_dir(&self) -> &Path {
        &self.common
    }
}

/// What git prints where its search upward from the directory it is asked from found no repository,
/// the start of its line under the C locale: "(or any of the parent directories)", or "(or any
/// parent up to mount point ...)" where it stopped at a file system's boundary. A git file naming a
/// git directory that is gone gives "not a git repository:" with no parenthesis, which is no such
/// answer.
const NO_REPOSITORY: &str = "fatal: not a git repository (or any";

/// The variables that keep git's lines in the C locale, so what it printed is read as it wrote it.
const C_LOCALE: [(&str, &str); 2] = [("LC_ALL", "C"), ("LANGUAGE", "")];

/// The innermost git work tree `dir` lies in, as git resolves it from that directory, so a linked
/// worktree inside another tree's directory is the tree of what lies under it; none where git
/// answers that `dir` lies in no work tree, either in no repository or in a git directory or a bare
/// repository, which has none.
///
/// The answers are told apart by what git said: its `true` or `false`, and the line it prints where
/// its search upward found no repository, which is no repository whatever git passed over on the
/// way, a ceiling it was given or a `.git` that is no repository among them. A clone or a worktree
/// of a clone that git no longer reads is told by its judge, which knows the clone. Any other
/// failure of git, a git file naming a git directory that is gone, a configuration it does not read
/// or an ownership it does not trust among them, is an error and never taken for no work tree.
///
/// # Errors
/// git could not be started in `dir`, or it failed there for a cause of its own.
pub fn locate(dir: &Path) -> Result<Option<WorkTree>, GitError> {
    let inside = named(
        dir,
        &["rev-parse", "--is-inside-work-tree"],
        &C_LOCALE,
        None,
    )?;
    if !inside.ok() {
        if inside
            .stderr
            .lines()
            .any(|line| line.starts_with(NO_REPOSITORY))
        {
            return Ok(None);
        }
        return Err(GitError::Failed {
            command: inside.command_line(),
            stderr:  inside.stderr,
        });
    }
    if inside.stdout.trim() != "true" {
        return Ok(None);
    }
    let paths = named(
        dir,
        &[
            "rev-parse",
            "--path-format=absolute",
            "--show-toplevel",
            "--git-dir",
            "--git-common-dir",
        ],
        &C_LOCALE,
        None,
    )?;
    let lines: Vec<&str> = paths.stdout.lines().collect();
    match (paths.ok(), lines.as_slice()) {
        (true, [root, git, common]) => {
            Ok(Some(WorkTree {
                root:   PathBuf::from(root),
                git:    PathBuf::from(git),
                common: PathBuf::from(common),
            }))
        },
        _ => {
            Err(GitError::Failed {
                command: paths.command_line(),
                stderr:  paths.stderr,
            })
        },
    }
}

/// The root of every work tree the clone at `clone` keeps, its own first: what `git worktree list`
/// names, a worktree whose git file is gone or whose directory moved among them, since the clone
/// still holds its entry.
///
/// # Errors
/// git could not be started in `clone`, or it failed there.
pub fn listed(clone: &Path) -> Result<Vec<PathBuf>, GitError> {
    let out = named(
        clone,
        &["worktree", "list", "--porcelain", "-z"],
        &C_LOCALE,
        None,
    )?;
    if !out.ok() {
        return Err(GitError::Failed {
            command: out.command_line(),
            stderr:  out.stderr,
        });
    }
    Ok(out
        .stdout
        .split('\0')
        .filter_map(|field| field.strip_prefix("worktree "))
        .map(PathBuf::from)
        .collect())
}

#[cfg(test)]
#[path = "../git_work_tree_tests.rs"]
mod tests;
