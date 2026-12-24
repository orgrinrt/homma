//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What a release pushes, one ref a push, and whether the remote has it.
//!
//! A refusal of the ref is read off git's own line for it, and never off the words a push prints,
//! where a hook of the clone and the far side write too.

use std::path::Path;

use super::{GitError, git, is_ancestor, named, sha};

/// Push one refspec to `remote`, and no tag with it that the refspec does not name, whatever the
/// person's settings add; `force` for the badges branch only.
pub fn push(cwd: &Path, remote: &str, refspec: &str, force: bool) -> Result<(), GitError> {
    let mut args = vec!["push", "--quiet", "--porcelain", "--no-follow-tags"];
    if force {
        args.push("--force");
    }
    args.extend([remote, refspec]);
    let out = named(cwd, &args, &[], None)?;
    if out.ok() {
        return Ok(());
    }
    let command = out.command_line();
    Err(if out.stdout.lines().any(refuses_a_ref) {
        GitError::Refused {
            command,
            said: out.log(),
        }
    } else {
        GitError::Failed {
            command,
            stderr: out.log(),
        }
    })
}

/// Whether `line` of a push's `--porcelain` output says the remote refused a ref: the flag, the
/// refs and the reason, a tab between each. A push that a hook of the clone stopped, or that lost
/// its connection, has no such line, whatever either printed.
fn refuses_a_ref(line: &str) -> bool {
    let mut parts = line.split('\t');
    parts.next() == Some("!")
        && parts.next().is_some()
        && parts
            .next()
            .is_some_and(|why| why.starts_with("[remote rejected]"))
}

/// Delete `branch` on `remote` where it is at `head`, and refuse where it has
/// moved: the lease is the commit that was landed, never what the branch holds
/// now. No tag goes with it, as with [`push`].
pub fn delete_branch(cwd: &Path, remote: &str, branch: &str, head: &str) -> Result<(), GitError> {
    let lease = format!("--force-with-lease=refs/heads/{branch}:{head}");
    git(cwd, &[
        "push",
        "--quiet",
        "--no-follow-tags",
        &lease,
        remote,
        &format!(":refs/heads/{branch}"),
    ])
    .map(|_| ())
}

/// Whether `branch` on `remote` holds every commit of the local `branch`.
/// A branch with no remote counterpart is unpushed by definition.
pub fn is_pushed(cwd: &Path, remote: &str, branch: &str) -> Result<bool, GitError> {
    let upstream = format!("{remote}/{branch}");
    match sha(cwd, &upstream) {
        Ok(_) => is_ancestor(cwd, branch, &upstream),
        Err(GitError::Missing(_)) => Ok(false),
        Err(e) => Err(e),
    }
}
