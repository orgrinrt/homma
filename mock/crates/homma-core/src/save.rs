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

use crate::release::git::{self, GitError, Merged, PushedTo, Submodules};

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
    pub commit:       String,
    pub remote:       String,
    pub branch:       String,
    /// How many commits the remote's branch gained, a merge made here among them.
    pub commits:      usize,
    /// Whether what the remote's branch had gained was merged in.
    pub merged:       bool,
    /// The paths asked for that did not differ from the last commit.
    pub unchanged:    Vec<String>,
    /// The files a commit hook changed whose index could not be brought to the commit.
    pub index_behind: Vec<String>,
}

/// Why nothing landed.
#[derive(Debug)]
pub enum Unsaved {
    /// The head is on no branch.
    Detached,
    /// A merge, or another thing git does in steps, is open, in git's word for it.
    UnderWay(&'static str),
    /// The clone has no remote to push the branch to.
    NoRemote(GitError),
    /// A path git holds nothing at.
    NotHeld(String),
    /// A path that is a repository of its own, or holds this one.
    Repository(String),
    /// git refused before or at the commit; none was made.
    Uncommitted(GitError),
    /// `commit` was made on a branch that is not `branch`, the head having been moved before it.
    OnAnother {
        commit: String,
        branch: String,
    },
    /// No path differs from the last commit, and the remote's branch lacks nothing of the clone's.
    Nothing {
        remote: String,
        branch: String,
    },
    /// `commit` is made and the remote's branch was not found to hold it.
    Unpushed {
        commit:       String,
        remote:       String,
        branch:       String,
        why:          Box<Unpushed>,
        /// The files a commit hook changed whose index could not be brought to the commit.
        index_behind: Vec<String>,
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
    /// The clone could not be moved to the merge: a file it writes is edited and not saved or is one
    /// git ignores, or git could not write.
    Unmoved(GitError),
    /// The branch is no longer the one checked out.
    Left,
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
            Self::Unmoved(_) => {
                f.write_str(
                    "the clone could not be moved to the merge with what the branch gained there",
                )
            },
            Self::Left => f.write_str("it is no longer the branch checked out here"),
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
            Self::Git(e) | Self::CutShort(e) | Self::Unmoved(e) => Some(e),
            Self::Moved {
                last,
                ..
            } => last.as_ref(),
            Self::Unconfirmed(e) => e.as_ref(),
            Self::Left
            | Self::Conflicts {
                ..
            } => None,
        }
    }

    /// Whether the caller has something to settle in the clone before a push can land.
    #[must_use]
    pub const fn wants_settling(&self) -> bool {
        matches!(
            self,
            Self::CutShort(_) | Self::Unmoved(_) | Self::Left | Self::Conflicts { .. }
        )
    }
}

/// What a commit made of paths came to.
#[derive(Default)]
struct Made {
    /// Whether there was anything to commit.
    any:          bool,
    /// The paths that did not differ from the last commit.
    unchanged:    Vec<String>,
    /// The files whose index could not be brought to the commit.
    index_behind: Vec<String>,
}

/// The commit `branch` is at in the clone, whatever is checked out.
fn at(cwd: &Path, branch: &str) -> Result<String, GitError> {
    git::sha(cwd, &format!("refs/heads/{branch}"))
}

/// Commit what `asked` names, on `branch`, where any of it differs from the last commit.
fn commit(cwd: &Path, branch: &str, asked: Asked<'_>) -> Result<Made, Unsaved> {
    let refused = Unsaved::Uncommitted;
    let tracks = |spec: &str| git::tracked(cwd, &[spec]).map(|held| !held.is_empty());
    let stages = |spec: &str| git::staged(cwd, &[spec]).map(|held| !held.is_empty());

    let mut made = Made::default();
    // each path git may commit something of, and whether it is staged first
    let mut held: Vec<(&str, String)> = Vec::new();
    let mut to_stage = Vec::new();
    for path in asked.paths {
        let spec = git::literal(path);
        let on_disk = std::fs::symlink_metadata(cwd.join(path)).is_ok();
        if on_disk || tracks(&spec).map_err(refused)? {
            to_stage.push(spec.clone());
        } else if !stages(&spec).map_err(refused)? {
            // taken away by a commit of the branch that is still owed, and unchanged since
            if git::changed_unpushed(cwd, branch, &spec).unwrap_or(false) {
                made.unchanged.push((*path).to_string());
                continue;
            }
            return Err(Unsaved::NotHeld((*path).to_string()));
        }
        let listed = git::listed_under(cwd, &[&spec]).map_err(refused)?;
        if let Some(inner) = listed.into_iter().find(|name| name.ends_with('/')) {
            return Err(Unsaved::Repository(inner));
        }
        held.push((path, spec));
    }
    let specs: Vec<&str> = held.iter().map(|(_, spec)| spec.as_str()).collect();
    if specs.is_empty() {
        return Ok(made);
    }
    let named = git::staged(cwd, &specs).map_err(refused)?;
    let beside: Vec<String> = git::staged(cwd, &[])
        .map_err(refused)?
        .into_iter()
        .filter(|file| !named.contains(file))
        .collect();
    if !to_stage.is_empty() {
        let to_stage: Vec<&str> = to_stage.iter().map(String::as_str).collect();
        git::stage(cwd, &to_stage).map_err(refused)?;
    }
    let before = made.unchanged.len();
    for (path, spec) in &held {
        if !stages(spec).map_err(refused)? {
            if !tracks(spec).map_err(refused)? {
                return Err(Unsaved::NotHeld((*path).to_string()));
            }
            made.unchanged.push((*path).to_string());
        }
    }
    if made.unchanged.len() - before == held.len() {
        return Ok(made);
    }

    // what the commit is to take in, by what each file holds, which tells it from another session's
    let staged = git::staged_tree(cwd);
    let was = at(cwd, branch).ok();
    let committed = git::commit_staged(cwd, &specs, asked.message);
    let is = at(cwd, branch).ok().filter(|is| was.as_ref() != Some(is));
    // git compares the two at the paths itself: names listed two ways need not agree
    let holds_it = |is: &str| {
        let differs = |staged: &String| git::changed(cwd, Some(staged), is, &specs).ok();
        let differs = staged.as_ref().ok().and_then(differs);
        differs.is_some_and(|differs| differs.is_empty())
    };
    let is = match (committed, is) {
        // git may make the commit and fail over what comes after it, or the branch may have moved by
        // another session's
        (Err(_), Some(is)) if holds_it(&is) => is,
        (Err(e), _) => return Err(refused(e)),
        // a head moved before the commit has it on another branch, and one moved after it does not
        (Ok(commit), Some(is))
            if git::is_ancestor(cwd, &commit, &is).unwrap_or(false) || holds_it(&is) =>
        {
            is
        },
        (Ok(commit), _) => {
            return Err(Unsaved::OnAnother {
                commit,
                branch: branch.to_string(),
            });
        },
    };
    let changed = git::changed(cwd, was.as_deref(), &is, &[]).unwrap_or_default();
    made.any = true;
    made.index_behind = index_to(cwd, branch, &changed, &beside);
    Ok(made)
}

/// Bring the index to the last commit of `branch` at each of the files it `changed` that is staged
/// other than as it holds it, which is what a hook of the commit staged or wrote over. What was
/// staged `beside` the paths asked for is somebody else's and stays. The files it could not be done
/// for.
fn index_to(cwd: &Path, branch: &str, changed: &[String], beside: &[String]) -> Vec<String> {
    if git::current_branch(cwd).ok().flatten().as_deref() != Some(branch) {
        return Vec::new();
    }
    let behind: Vec<String> = git::staged(cwd, &[])
        .unwrap_or_default()
        .into_iter()
        .filter(|file| changed.contains(file) && !beside.contains(file))
        .collect();
    let files: Vec<&str> = behind.iter().map(String::as_str).collect();
    if files.is_empty() || git::unstage(cwd, &files).is_ok() {
        return Vec::new();
    }
    behind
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
    let to = PushedTo::of(cwd, &branch).map_err(Unsaved::NoRemote)?;
    let remote = to.name().to_string();
    let made = match asked {
        Some(asked) => commit(cwd, &branch, asked)?,
        None => Made::default(),
    };
    let Ok(head) = at(cwd, &branch) else {
        return Err(Unsaved::Nothing {
            remote,
            branch,
        });
    };
    match pushed(cwd, &to, &branch, made.any, tries) {
        Ok(Some((commit, commits, merged))) => {
            Ok(Saved {
                commit,
                remote,
                branch,
                commits,
                merged,
                unchanged: made.unchanged,
                index_behind: made.index_behind,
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
                commit: at(cwd, &branch).unwrap_or(head),
                remote,
                branch,
                why: Box::new(why),
                index_behind: made.index_behind,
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
        let mut head = at(cwd, branch)?;
        let there = to.tip(cwd, branch)?;
        if let Some(theirs) = &there {
            // Nothing was owed, or a push of this call was taken though it said otherwise.
            if holds(cwd, to, branch, theirs, &head)? {
                return Ok(owed.then_some((head, 0, merged)));
            }
            if !git::is_ancestor(cwd, theirs, &head)? {
                head = take_in(cwd, to.name(), branch, &head, theirs)?;
                merged = true;
            }
        }
        owed = true;
        let commits = git::gained(cwd, &head, there.as_deref(), to.name())?;
        let push = to.push(cwd, &head, branch, Submodules::Checked);
        let now = to.tip(cwd, branch);
        let landed = match &now {
            Ok(Some(now)) => holds(cwd, to, branch, now, &head),
            _ => Ok(false),
        };
        match (push, now, landed) {
            (_, _, Ok(true)) => return Ok(Some((head, commits, merged))),
            (Ok(()), Err(e), _) | (Ok(()), _, Err(e)) => {
                return Err(Unpushed::Unconfirmed(Some(e)));
            },
            (Ok(()), ..) => return Err(Unpushed::Unconfirmed(None)),
            (Err(refused), Err(_), _) | (Err(refused), _, Err(_)) => return Err(refused.into()),
            (Err(refused), Ok(now), _) if now == there => return Err(refused.into()),
            (Err(refused), ..) => last = Some(refused),
        }
    }
    Err(Unpushed::Moved {
        tries,
        last,
    })
}

/// Whether `theirs`, the commit the remote answered for its `branch`, is or holds `head`. It is
/// brought into the clone where the clone has not got it.
fn holds(
    cwd: &Path,
    to: &PushedTo,
    branch: &str,
    theirs: &str,
    head: &str,
) -> Result<bool, GitError> {
    if theirs == head {
        return Ok(true);
    }
    if git::sha(cwd, theirs).is_err() {
        to.bring(cwd, branch)?;
    }
    git::is_ancestor(cwd, head, theirs)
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
        Err(e) if git::is_shallow(cwd)? && !git::share_history(cwd, head, theirs)? => {
            return Err(Unpushed::CutShort(e));
        },
        Err(e) => return Err(e.into()),
    };
    let subject = format!("chore: merge {remote}/{branch} into {branch}");
    let merge = git::merge_commit(cwd, &tree, head, theirs, &subject)?;
    if git::current_branch(cwd)?.as_deref() != Some(branch) {
        return Err(Unpushed::Left);
    }
    git::fast_forward(cwd, &merge).map_err(Unpushed::Unmoved)?;
    Ok(merge)
}
