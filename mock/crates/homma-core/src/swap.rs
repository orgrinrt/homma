//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The swap: one file written onto a remote branch as a compare and swap.
//!
//! The commit is built on a tip the caller read, through the plumbing and a
//! scratch index, so no working tree is read or touched, and pushed without
//! force. The remote takes it only while the branch is still at that tip. Where a
//! push does not go through the remote is asked where the branch is: moved, and
//! somebody else's write landed first, so the caller reads again and decides
//! again; still there, and the push was refused for another reason. This is what
//! a lease on the workspace trunk is taken with: two sessions can never both land
//! a write over one read.

use std::path::Path;

use crate::release::git::{self, GitError, PushedTo, Submodules};
use crate::release::sh;

/// What became of a swap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Swapped {
    /// The remote branch now points at this commit.
    Landed(String),
    /// The branch is past the tip the write was built on, and not at the write: the caller reads
    /// it again before it decides.
    Moved,
}

/// Write `content` to `path`, or remove `path` where `content` is none, as one
/// commit on `base` with `message`, and push it to `remote`'s `branch` without
/// force.
///
/// `base` is the tip the caller read the file at, normally what
/// [`git::fetch_branch`] answered. A landed commit also moves the clone's
/// tracking ref, so a read straight after sees it.
pub fn swap_file(
    cwd: &Path,
    remote: &str,
    branch: &str,
    base: &str,
    path: &str,
    content: Option<&str>,
    message: &str,
) -> Result<Swapped, GitError> {
    let to = PushedTo::named(cwd, remote)?;
    let tree = tree_with(cwd, base, path, content)?;
    let commit = git::trimmed(cwd, &["commit-tree", &tree, "-p", base, "-m", message])?;
    // one file is written, so no submodule moves and there is none to push or to check
    if let Err(refused) = to.push(cwd, &commit, branch, Submodules::PassedOver) {
        // where the branch is says what became of the write; the words of the push do not, since an
        // address or a server may say any of them
        match to.tip(cwd, branch) {
            Ok(Some(at)) if at == commit => {},
            Ok(Some(at)) if at == git::sha(cwd, base)? => return Err(refused),
            Ok(_) => return Ok(Swapped::Moved),
            Err(_) => return Err(refused),
        }
    }
    // The tracking ref is a convenience for a read straight after; the write has
    // landed whatever becomes of it, and the next fetch sets it anyway.
    let _ = git::trimmed(cwd, &[
        "update-ref",
        &format!("refs/remotes/{remote}/{branch}"),
        &commit,
    ]);
    Ok(Swapped::Landed(commit))
}

/// The tree of `base` with `path` set to `content`, or without it, built in a
/// scratch index under the clone's git directory.
fn tree_with(
    cwd: &Path,
    base: &str,
    path: &str,
    content: Option<&str>,
) -> Result<String, GitError> {
    let name = format!("homma-swap-index-{}", std::process::id());
    let index = git::trimmed(cwd, &["rev-parse", "--git-path", &name])?;
    let index = cwd.join(index);
    let index_str = index.to_string_lossy().into_owned();
    let env = [("GIT_INDEX_FILE", index_str.as_str())];
    let result = (|| {
        indexed(cwd, &["read-tree", base], &env)?;
        match content {
            Some(text) => {
                let blob = git::named(cwd, &["hash-object", "-w", "--stdin"], &[], Some(text))?;
                if !blob.ok() {
                    return Err(GitError::Failed {
                        command: blob.command_line(),
                        stderr:  blob.stderr,
                    });
                }
                let info = format!("100644,{},{path}", blob.stdout.trim());
                indexed(cwd, &["update-index", "--add", "--cacheinfo", &info], &env)?;
            },
            None => {
                indexed(cwd, &["update-index", "--force-remove", "--", path], &env)?;
            },
        }
        Ok(indexed(cwd, &["write-tree"], &env)?
            .stdout
            .trim()
            .to_string())
    })();
    // A scratch index left behind is only a stale file in the git directory,
    // so a failure to remove it is not the swap's failure.
    let _ = std::fs::remove_file(&index);
    result
}

fn indexed(cwd: &Path, args: &[&str], env: &[(&str, &str)]) -> Result<sh::Output, GitError> {
    let out = git::named(cwd, args, env, None)?;
    if out.ok() {
        Ok(out)
    } else {
        Err(GitError::Failed {
            command: out.command_line(),
            stderr:  out.stderr,
        })
    }
}

#[cfg(test)]
mod tests;
