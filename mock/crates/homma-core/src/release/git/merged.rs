//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! A merge of two commits made without the working tree, and what is open in one.

use std::path::Path;

use super::paths::fields;
use super::{GitError, git, git_dir, named, trimmed};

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

/// The commit of `tree` on `ours` and `theirs`, on no branch, signed where the person's settings
/// sign every commit.
pub fn merge_commit(
    cwd: &Path,
    tree: &str,
    ours: &str,
    theirs: &str,
    subject: &str,
) -> Result<String, GitError> {
    let mut args = vec!["commit-tree", tree, "-p", ours, "-p", theirs, "-m", subject];
    let signs = ["config", "--type=bool", "--get", "commit.gpgsign"];
    if named(cwd, &signs, &[], None)?.stdout.trim() == "true" {
        args.push("-S");
    }
    trimmed(cwd, &args)
}

/// What a list of picks or reverts is called between two of them.
const SEQUENCE: &str = "sequence of picks or reverts";

/// What a revert is called.
pub const REVERT: &str = "revert";

/// What each thing git goes on with is told by, in its directory, and its word for it. A sequence of
/// picks or reverts leaves no head of its own between two of them, only its list.
const UNDER_WAY: [(&str, &str); 6] = [
    ("MERGE_HEAD", "merge"),
    ("CHERRY_PICK_HEAD", "cherry-pick"),
    ("REVERT_HEAD", REVERT),
    ("sequencer", SEQUENCE),
    ("rebase-merge", "rebase"),
    ("rebase-apply", MAILBOX),
];

/// What a mailbox is called, and a rebase that keeps its record where one does.
const MAILBOX: &str = "rebase or a mailbox";

/// What a bisect is called.
const BISECT: &str = "bisect";

/// The same of what no commit is held up by.
const UNENDED: [(&str, &str); 2] = [("BISECT_START", BISECT), ("SQUASH_MSG", "squash")];

/// Which of `told` are begun in the working tree at `cwd` and not ended.
fn begun(cwd: &Path, told: &[(&str, &'static str)]) -> Vec<&'static str> {
    let Ok(git_dir) = git_dir(cwd) else {
        return Vec::new();
    };
    told.iter()
        .filter(|(left, _)| git_dir.join(left).exists())
        .map(|(_, what)| *what)
        .collect()
}

/// Everything that is begun in the working tree at `cwd` and not ended, in git's word for each.
#[must_use]
pub fn all_under_way(cwd: &Path) -> Vec<&'static str> {
    begun(cwd, &UNDER_WAY)
}

/// The first of what is begun in the working tree at `cwd` and not ended, in git's word for it.
#[must_use]
pub fn under_way(cwd: &Path) -> Option<&'static str> {
    all_under_way(cwd).into_iter().next()
}

/// A bisect, and a squash whose message waits for the next commit, where one is begun at `cwd`. A
/// commit can be made over either.
#[must_use]
pub fn unended(cwd: &Path) -> Vec<&'static str> {
    begun(cwd, &UNENDED)
}

/// Every entry of the stash of the clone at `cwd`, the newest first.
pub fn stashes(cwd: &Path) -> Result<Vec<String>, GitError> {
    let listed = trimmed(cwd, &["stash", "list", "--format=%H"])?;
    Ok(listed.lines().map(str::to_string).collect())
}

/// Have git forget what [`all_under_way`] or [`unended`] calls `what`, with the branch, the index and
/// every file left as they are. A rebase is left under way, since what it made is on no branch and
/// its record is the way back; and so is the message of a squash, which no call takes away.
pub fn forget_begun(cwd: &Path, what: &str) -> Result<(), GitError> {
    let forgets = match what {
        "merge" | "cherry-pick" | REVERT => [what, "--quit"].to_vec(),
        // either verb takes the list away that the two share
        SEQUENCE => vec!["cherry-pick", "--quit"],
        // a rebase keeps its own there too, with another file in it
        MAILBOX if git_dir(cwd)?.join("rebase-apply/applying").exists() => vec!["am", "--quit"],
        BISECT => vec!["bisect", "reset", "HEAD"],
        _ => return Ok(()),
    };
    git(cwd, &forgets).map(|_| ())
}

/// Whether the two commits have a commit in common, as far as the clone's history goes.
pub fn share_history(cwd: &Path, a: &str, b: &str) -> Result<bool, GitError> {
    Ok(named(cwd, &["merge-base", a, b], &[], None)?.ok())
}

/// Whether a commit no branch of a remote is known to hold changed what is at `spec`, on `branch`.
pub fn changed_unpushed(cwd: &Path, branch: &str, spec: &str) -> Result<bool, GitError> {
    let branch = format!("refs/heads/{branch}");
    let args = ["rev-list", "-1", &branch, "--not", "--remotes", "--", spec];
    Ok(!trimmed(cwd, &args)?.is_empty())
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
