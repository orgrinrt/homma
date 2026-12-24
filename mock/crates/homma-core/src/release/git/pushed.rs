//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What a release pushes, one ref a push by its whole name on both sides, and whether the remote
//! has it.
//!
//! A refusal of the ref is read off git's own line for it, and never off the words a push prints,
//! where a hook of the clone and the far side write too.

use std::path::Path;

use super::destination::{PushedTo, Submodules};
use super::{GitError, is_ancestor, named, sha};

/// One ref as a push sends it: what of the clone, and the ref of the remote it goes to. Both are
/// whole names or a commit, so no setting of the clone gives it another end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pushed {
    from: String,
    to:   String,
}

impl Pushed {
    /// The clone's branch `name`, to the remote's of that name.
    #[must_use]
    pub fn branch(name: &str) -> Self {
        Self::at(&format!("refs/heads/{name}"), name)
    }

    /// The commit `sha`, to the remote's branch `branch`.
    #[must_use]
    pub fn at(sha: &str, branch: &str) -> Self {
        Self {
            from: sha.to_string(),
            to:   format!("refs/heads/{branch}"),
        }
    }

    /// The clone's tag `name`, to the remote's of that name.
    #[must_use]
    pub fn tag(name: &str) -> Self {
        let name = format!("refs/tags/{name}");
        Self {
            from: name.clone(),
            to:   name,
        }
    }

    /// Nothing, to the remote's branch `branch`, which takes that away.
    fn gone(branch: &str) -> Self {
        Self::at("", branch)
    }

    /// Both names as git takes them, and as it gives them back.
    fn refspec(&self) -> String {
        format!("{}:{}", self.from, self.to)
    }
}

/// Nothing where a push to `remote` sends one ref to one place.
///
/// # Errors
/// As for [`PushedTo::of`].
pub fn takes_one_ref(cwd: &Path, remote: &str) -> Result<(), GitError> {
    PushedTo::named(cwd, remote).map(|_| ())
}

/// The arguments every push to `remote` opens with: no tag it does not name, and no submodule,
/// whatever the person's settings add.
fn opening(cwd: &Path, remote: &str) -> Result<Vec<&'static str>, GitError> {
    takes_one_ref(cwd, remote)?;
    Ok(vec![
        "push",
        "--quiet",
        "--porcelain",
        "--no-follow-tags",
        Submodules::Checked.argument(cwd)?,
    ])
}

/// Push `what` to `remote` and nothing else; `force` for the badges branch only.
///
/// # Errors
/// As for [`takes_one_ref`], nothing pushed; `Refused` where the remote refused the ref itself; and
/// `Failed` for every other push that did not go through, with what was printed on either stream.
pub fn push(cwd: &Path, remote: &str, what: &Pushed, force: bool) -> Result<(), GitError> {
    let extra: &[&str] = if force { &["--force"] } else { &[] };
    pushed(cwd, remote, what, extra)
}

/// Delete `branch` on `remote` where it is at `head`, and refuse where it has
/// moved: the lease is the commit that was landed, never what the branch holds
/// now. Nothing goes with it, as with [`push`].
pub fn delete_branch(cwd: &Path, remote: &str, branch: &str, head: &str) -> Result<(), GitError> {
    let lease = format!("--force-with-lease=refs/heads/{branch}:{head}");
    pushed(cwd, remote, &Pushed::gone(branch), &[&lease])
}

fn pushed(cwd: &Path, remote: &str, what: &Pushed, extra: &[&str]) -> Result<(), GitError> {
    let refspec = what.refspec();
    let mut args = opening(cwd, remote)?;
    args.extend(extra);
    args.extend([remote, &refspec]);
    let out = named(cwd, &args, &[], None)?;
    if out.ok() {
        return Ok(());
    }
    let command = out.command_line();
    Err(if out.stdout.lines().any(|line| refuses(line, &refspec)) {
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

/// Whether `line` of a push's `--porcelain` output says the remote refused `refspec`: the flag, the
/// refs as they were pushed and the reason, a tab between each. A push that a hook of the clone
/// stopped, or that lost its connection, has no such line; one a hook wrote about another ref is no
/// word on this one.
fn refuses(line: &str, refspec: &str) -> bool {
    let mut parts = line.split('\t');
    parts.next() == Some("!")
        && parts.next() == Some(refspec)
        && parts
            .next()
            .is_some_and(|why| why.starts_with("[remote rejected]"))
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
