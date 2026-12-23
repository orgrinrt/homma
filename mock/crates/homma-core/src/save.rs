//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The save: named paths committed and the branch pushed, as one call that lands or says it did not.
//!
//! What the remote's branch gained is merged in without the working tree, so no commit is rewritten
//! and nothing is begun that would have to be taken back. A push that lost to another writer is made
//! again over what came. Which of the two a failed push was is read from where the remote's branch
//! is, never from the words of the push.

use std::fmt;
use std::num::NonZeroU32;
use std::path::Path;

use crate::release::git::{self, GitError, Merged, PushedTo};

/// What is committed before the branch is pushed.
#[derive(Debug, Clone, Copy)]
pub struct Asked<'a> {
    /// The paths, each meaning itself, read from the directory of the call.
    pub paths:   &'a [&'a str],
    pub message: &'a str,
}

/// A save the remote was found to hold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Saved {
    /// The commit the clone is at.
    pub commit:    String,
    pub remote:    String,
    pub branch:    String,
    /// How many commits the remote's branch gained, a merge made here among them.
    pub commits:   usize,
    /// Whether what the remote's branch had gained was merged in.
    pub merged:    bool,
    /// The paths asked for that did not differ from the last commit.
    pub unchanged: Vec<String>,
}

/// Why nothing landed.
#[derive(Debug)]
pub enum Unsaved {
    /// The head is on no branch.
    Detached,
    /// A merge, a cherry-pick or a revert is open, in git's word for it.
    UnderWay(&'static str),
    /// The clone has no remote to push the branch to.
    NoRemote(GitError),
    /// A path git holds nothing at.
    NotHeld(String),
    /// A path that is a repository of its own, or holds this one.
    Repository(String),
    /// git refused before or at the commit; none was made.
    Uncommitted(GitError),
    /// No path differs from the last commit, and the remote's branch lacks nothing of the clone's.
    Nothing {
        remote: String,
        branch: String,
    },
    /// `commit` is made and the remote's branch was not found to hold it.
    Unpushed {
        commit: String,
        remote: String,
        branch: String,
        why:    Box<Unpushed>,
    },
}

/// Why a commit that is made was not found on the remote.
#[derive(Debug)]
pub enum Unpushed {
    /// git refused, or could not run.
    Git(GitError),
    /// What the remote's branch gained, at the commit `theirs`, conflicts at these paths.
    Conflicts {
        theirs: String,
        paths:  Vec<String>,
    },
    /// The clone's history is cut short, and git finds no commit the two share.
    CutShort(GitError),
    /// The branch moved under each of `tries` pushes, the last of which said this.
    Moved {
        tries: NonZeroU32,
        last:  Option<GitError>,
    },
    /// The push was taken, and the remote's branch does not hold the commit, or could not be read.
    Unconfirmed(Option<GitError>),
}

impl From<GitError> for Unpushed {
    fn from(e: GitError) -> Self {
        Self::Git(e)
    }
}

impl fmt::Display for Unpushed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Git(_) => f.write_str("git refused"),
            Self::Conflicts {
                theirs,
                paths,
            } => {
                let theirs = theirs.get(.. 12).unwrap_or(theirs);
                write!(
                    f,
                    "what the branch gained there conflicts in {}, which `git merge {theirs}` begins \
                     to resolve by hand",
                    paths.join(", ")
                )
            },
            Self::CutShort(_) => {
                f.write_str(
                    "the history here is cut short of what the two share, which `git fetch \
                     --unshallow` brings",
                )
            },
            Self::Moved {
                tries,
                ..
            } => write!(f, "the branch moved there under each of {tries} pushes"),
            Self::Unconfirmed(None) => {
                f.write_str("the push was taken and the branch there does not hold it")
            },
            Self::Unconfirmed(Some(_)) => {
                f.write_str("the push was taken and the branch there could not be read")
            },
        }
    }
}

impl Unpushed {
    /// What git said of it.
    #[must_use]
    pub const fn said(&self) -> Option<&GitError> {
        match self {
            Self::Git(e) | Self::CutShort(e) => Some(e),
            Self::Moved {
                last,
                ..
            } => last.as_ref(),
            Self::Unconfirmed(e) => e.as_ref(),
            Self::Conflicts {
                ..
            } => None,
        }
    }
}

/// Commit what `asked` names where any of it differs from the last commit. The paths that did not,
/// and whether a commit was made.
fn commit(cwd: &Path, asked: Asked<'_>) -> Result<(Vec<String>, bool), Unsaved> {
    let specs: Vec<String> = asked.paths.iter().map(|path| git::literal(path)).collect();
    let specs: Vec<&str> = specs.iter().map(String::as_str).collect();
    let tracks = |spec| git::tracked(cwd, &[spec]).map(|held| !held.is_empty());
    let stages = |spec| git::staged(cwd, &[spec]).map(|held| !held.is_empty());

    let mut to_stage = Vec::new();
    for (path, spec) in asked.paths.iter().zip(&specs) {
        let on_disk = std::fs::symlink_metadata(cwd.join(path)).is_ok();
        if on_disk || tracks(spec).map_err(Unsaved::Uncommitted)? {
            to_stage.push(*spec);
        } else if !stages(spec).map_err(Unsaved::Uncommitted)? {
            return Err(Unsaved::NotHeld((*path).to_string()));
        }
        let listed = git::listed_under(cwd, &[spec]).map_err(Unsaved::Uncommitted)?;
        if let Some(inner) = listed.into_iter().find(|name| name.ends_with('/')) {
            return Err(Unsaved::Repository(inner));
        }
    }
    let staged_before = git::staged(cwd, &[]).map_err(Unsaved::Uncommitted)?;
    if !to_stage.is_empty() {
        git::stage(cwd, &to_stage).map_err(Unsaved::Uncommitted)?;
    }

    let mut unchanged = Vec::new();
    for (path, spec) in asked.paths.iter().zip(&specs) {
        if !stages(spec).map_err(Unsaved::Uncommitted)? {
            if !tracks(spec).map_err(Unsaved::Uncommitted)? {
                return Err(Unsaved::NotHeld((*path).to_string()));
            }
            unchanged.push((*path).to_string());
        }
    }
    if unchanged.len() == specs.len() {
        return Ok((unchanged, false));
    }
    git::commit_staged(cwd, &specs, asked.message).map_err(Unsaved::Uncommitted)?;
    // What a hook staged is in the commit, and git leaves the index of a commit made of paths
    // without it, so it reads as taken away. A file another session staged meanwhile is in no
    // commit, and stays as it is.
    let staged_after = git::staged(cwd, &[]).map_err(Unsaved::Uncommitted)?;
    let made = git::in_last_commit(cwd).map_err(Unsaved::Uncommitted)?;
    let by_a_hook: Vec<&str> = staged_after
        .iter()
        .filter(|file| !staged_before.contains(file) && made.contains(file))
        .map(String::as_str)
        .collect();
    if !by_a_hook.is_empty() {
        git::unstage(cwd, &by_a_hook).map_err(Unsaved::Uncommitted)?;
    }
    Ok((unchanged, true))
}

/// Commit what `asked` names, where it is given, and push the branch checked out at `cwd` to the
/// branch of its name on the remote git pushes it to, at most `tries` times.
///
/// # Errors
/// [`Unsaved`]: nothing was found to have landed. A commit it made stands, and is named, where it is
/// [`Unsaved::Unpushed`].
pub fn save(cwd: &Path, asked: Option<Asked<'_>>, tries: NonZeroU32) -> Result<Saved, Unsaved> {
    let Some(branch) = git::current_branch(cwd).map_err(Unsaved::Uncommitted)? else {
        return Err(Unsaved::Detached);
    };
    if let Some(what) = git::under_way(cwd) {
        return Err(Unsaved::UnderWay(what));
    }
    let to = git::pushed_to(cwd, &branch).map_err(Unsaved::NoRemote)?;
    let (unchanged, committed) = match asked {
        Some(asked) => commit(cwd, asked)?,
        None => (Vec::new(), false),
    };
    let remote = to.remote.clone();
    let Ok(made) = git::head(cwd) else {
        return Err(Unsaved::Nothing {
            remote,
            branch,
        });
    };
    match pushed(cwd, &to, &branch, committed, tries) {
        Ok(Some((commit, commits, merged))) => {
            Ok(Saved {
                commit,
                remote,
                branch,
                commits,
                merged,
                unchanged,
            })
        },
        Ok(None) => {
            Err(Unsaved::Nothing {
                remote,
                branch,
            })
        },
        Err(why) => {
            Err(Unsaved::Unpushed {
                // a merge made here is what is owed from then on
                commit: git::head(cwd).unwrap_or(made),
                remote,
                branch,
                why: Box::new(why),
            })
        },
    }
}

/// Push the branch over what its remote holds: the commit it is at then, how many the remote gained,
/// and whether its own were merged in; none where the remote lacked nothing.
fn pushed(
    cwd: &Path,
    to: &PushedTo,
    branch: &str,
    committed: bool,
    tries: NonZeroU32,
) -> Result<Option<(String, usize, bool)>, Unpushed> {
    let mut owed = committed;
    let mut merged = false;
    let mut last = None;
    for _ in 0 .. tries.get() {
        let mut head = git::head(cwd)?;
        let mut over = None;
        if let Some(tip) = git::branch_tip(cwd, &to.url, branch)? {
            let theirs = if git::sha(cwd, &tip).is_ok() {
                tip
            } else {
                git::fetched(cwd, &to.url, branch)?
            };
            // Nothing was owed, or a push of this call was taken though it said otherwise.
            if git::is_ancestor(cwd, &head, &theirs)? {
                return Ok(owed.then_some((head, 0, merged)));
            }
            if !git::is_ancestor(cwd, &theirs, &head)? {
                head = take_in(cwd, &to.remote, branch, &head, &theirs)?;
                merged = true;
            }
            over = Some(theirs);
        }
        owed = true;
        let commits = git::gained(cwd, &head, over.as_deref(), &to.remote)?;
        let refspec = format!("{head}:refs/heads/{branch}");
        let push = git::push(cwd, &to.remote, &refspec, false);
        let now = git::branch_tip(cwd, &to.url, branch);
        if let Ok(Some(now)) = &now {
            if *now == head || holds(cwd, to, branch, &head) {
                return Ok(Some((head, commits, merged)));
            }
        }
        match (push, now) {
            (Ok(()), now) => return Err(Unpushed::Unconfirmed(now.err())),
            (Err(refused), Err(_)) => return Err(refused.into()),
            (Err(refused), Ok(now)) if now == over => return Err(refused.into()),
            (Err(refused), Ok(_)) => last = Some(refused),
        }
    }
    Err(Unpushed::Moved {
        tries,
        last,
    })
}

/// Whether the branch of the remote, as it is when asked, holds `head`; no where it cannot be asked.
fn holds(cwd: &Path, to: &PushedTo, branch: &str, head: &str) -> bool {
    git::fetched(cwd, &to.url, branch)
        .and_then(|theirs| git::is_ancestor(cwd, head, &theirs))
        .unwrap_or(false)
}

/// Merge `theirs`, what the remote's branch is at, and the branch at `head`, without the working
/// tree, and move the clone to the merge.
fn take_in(
    cwd: &Path,
    remote: &str,
    branch: &str,
    head: &str,
    theirs: &str,
) -> Result<String, Unpushed> {
    let tree = match git::merged(cwd, head, theirs) {
        Ok(Merged::Tree(tree)) => tree,
        Ok(Merged::Conflicts(paths)) => {
            return Err(Unpushed::Conflicts {
                theirs: theirs.to_string(),
                paths,
            });
        },
        Err(e) if git::is_shallow(cwd)? => return Err(Unpushed::CutShort(e)),
        Err(e) => return Err(e.into()),
    };
    let subject = format!("chore: merge {remote}/{branch} into {branch}");
    let merge = git::merge_commit(cwd, &tree, head, theirs, &subject)?;
    git::fast_forward(cwd, &merge)?;
    Ok(merge)
}
