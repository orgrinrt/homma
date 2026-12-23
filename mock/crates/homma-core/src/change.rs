//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! A change as it is asked for: the working tree, a range or a commit, read by the reader of a patch,
//! with what a patch of the working tree does not tell of beside it.

use std::fmt;
use std::path::Path;

use crate::release::git::patch::{self, Patch, Shape};
use crate::release::git::{self, GitError};

/// Two ends of a change, or one that the working tree is held against.
///
/// These three and nothing else git takes: a word that opens with a dash is an option to git, and one
/// that opens with a `^` leaves a commit out and is an empty change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range<'a> {
    text: &'a str,
    ends: Ends<'a>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ends<'a> {
    /// `a..b`.
    Two(&'a str, &'a str),
    /// `a...b`, what `b` changed since the two parted.
    Parted(&'a str, &'a str),
    /// One revision, to the working tree.
    One(&'a str),
}

/// Whether `text` may name one revision.
#[must_use]
pub fn is_revision(text: &str) -> bool {
    !text.is_empty() && !text.starts_with(['-', '^', '.']) && !text.contains("..")
}

impl<'a> Range<'a> {
    /// The range `text` writes, none where it is none of the three shapes. An end left empty is
    /// `HEAD`.
    #[must_use]
    pub fn of(text: &'a str) -> Option<Self> {
        let end = |end: &'a str| if end.is_empty() { "HEAD" } else { end };
        let ends = match (text.split_once("..."), text.split_once("..")) {
            _ if text.trim_matches('.').is_empty() => return None,
            (Some((a, b)), _) => Ends::Parted(end(a), end(b)),
            (None, Some((a, b))) => Ends::Two(end(a), end(b)),
            (None, None) => Ends::One(text),
        };
        let held = match ends {
            Ends::Two(a, b) | Ends::Parted(a, b) => is_revision(a) && is_revision(b),
            Ends::One(a) => is_revision(a),
        };
        held.then_some(Self {
            text,
            ends,
        })
    }

    /// The range as it was written.
    #[must_use]
    pub const fn text(&self) -> &'a str {
        self.text
    }
}

impl fmt::Display for Range<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.text)
    }
}

/// Which change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Of<'a> {
    /// The working tree against the last commit.
    Tree,
    Range(Range<'a>),
    /// What this commit changed against its first parent.
    Commit(&'a str),
}

/// A change, and what its patch does not tell of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub patch:       Patch,
    /// The files a merge left in conflict, where the change is one of the working tree.
    pub in_conflict: Vec<String>,
    /// What git does not track, where the change is one of the working tree.
    pub not_tracked: Vec<String>,
}

impl Change {
    /// Whether nothing changed.
    #[must_use]
    pub const fn is_none(&self) -> bool {
        self.patch.files.is_empty() && self.in_conflict.is_empty() && self.not_tracked.is_empty()
    }
}

/// Why a change could not be read.
#[derive(Debug)]
pub enum Unread {
    Git(GitError),
    /// The clone does not hold the parent this commit names.
    AtTheEdge(String),
    /// A path that is at neither end, nor in the index, nor on the disk.
    Nowhere(String),
}

impl fmt::Display for Unread {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Git(e) => e.fmt(f),
            Self::AtTheEdge(commit) => {
                write!(
                    f,
                    "this clone does not hold the parent of {commit}, so what it changed cannot be read"
                )
            },
            Self::Nowhere(path) => {
                write!(
                    f,
                    "`{path}` names nothing at either end of the change, in the index or on the disk"
                )
            },
        }
    }
}

impl std::error::Error for Unread {}

impl From<GitError> for Unread {
    fn from(e: GitError) -> Self {
        Self::Git(e)
    }
}

/// What git is asked for a change, and the ends its paths are looked for at.
struct Asked {
    of:      Vec<String>,
    ends:    Vec<String>,
    /// Whether one end is the working tree.
    of_tree: bool,
}

/// What git printed for `args`, fed `stdin` where there is one.
fn said(cwd: &Path, args: &[&str], stdin: Option<&str>) -> Result<String, GitError> {
    let out = git::named(cwd, args, &[], stdin)?;
    if out.ok() {
        Ok(out.stdout)
    } else {
        Err(GitError::Failed {
            command: out.command_line(),
            stderr:  out.stderr,
        })
    }
}

/// The name of the tree that holds nothing, which is another in a repository of another hash.
fn empty_tree(cwd: &Path) -> Result<String, GitError> {
    let name = said(cwd, &["hash-object", "-t", "tree", "--stdin"], Some(""))?;
    Ok(name.trim().to_string())
}

/// Whether `HEAD` is on a branch that is not there at all, which is so before the first commit. Git
/// names no branch where the one there does not read, and has a name for a commit that is missing.
fn is_unborn(cwd: &Path) -> bool {
    said(cwd, &["symbolic-ref", "--quiet", "HEAD"], None).is_ok()
        && said(cwd, &["rev-parse", "--verify", "--quiet", "HEAD"], None).is_err()
}

/// The commit `a` and `b` parted at.
fn parted(cwd: &Path, a: &str, b: &str) -> Result<String, GitError> {
    let base = said(cwd, &["merge-base", a, b], None)
        .map_err(|_| GitError::Missing(format!("a commit both {a} and {b} come from")))?;
    Ok(base.trim().to_string())
}

/// The first parent `commit` names, none where it has none.
fn parent(cwd: &Path, commit: &str) -> Result<Option<String>, Unread> {
    // the object itself: every other read of a commit leaves out a parent a shallow clone lacks
    let object = said(cwd, &["cat-file", "commit", commit], None)?;
    let Some(named) = object
        .lines()
        .take_while(|line| !line.is_empty())
        .find_map(|line| line.strip_prefix("parent "))
    else {
        return Ok(None);
    };
    match git::sha(cwd, named) {
        Ok(parent) => Ok(Some(parent)),
        Err(_) => Err(Unread::AtTheEdge(commit.to_string())),
    }
}

fn asked(cwd: &Path, of: Of<'_>) -> Result<Asked, Unread> {
    let between = |a: String, b: String| {
        Asked {
            of:      vec![a.clone(), b.clone()],
            ends:    vec![a, b],
            of_tree: false,
        }
    };
    let to_tree = |a: String| {
        Asked {
            of:      vec![a.clone()],
            ends:    vec![a],
            of_tree: true,
        }
    };
    Ok(match of {
        Of::Tree => {
            to_tree(match git::head(cwd) {
                Ok(head) => head,
                // before the first commit
                Err(GitError::Missing(_)) if is_unborn(cwd) => empty_tree(cwd)?,
                Err(e) => return Err(e.into()),
            })
        },
        Of::Range(range) => {
            match range.ends {
                Ends::One(a) => to_tree(git::sha(cwd, a)?),
                Ends::Two(a, b) => between(git::sha(cwd, a)?, git::sha(cwd, b)?),
                Ends::Parted(a, b) => {
                    let (a, b) = (git::sha(cwd, a)?, git::sha(cwd, b)?);
                    between(parted(cwd, &a, &b)?, b)
                },
            }
        },
        Of::Commit(commit) => {
            let commit = git::sha(cwd, commit)?;
            let before = match parent(cwd, &commit)? {
                Some(parent) => parent,
                None => empty_tree(cwd)?,
            };
            between(before, commit)
        },
    })
}

/// The change `of` in the tree whose top is `top`, at `paths`, every file where there are none. A path
/// is read from `cwd` and means itself.
///
/// # Errors
/// git refused, a path names nothing, or a commit's parent is not in the clone.
pub fn read(cwd: &Path, top: &Path, of: Of<'_>, paths: &[&str]) -> Result<Change, Unread> {
    let asked = asked(cwd, of)?;
    let literals: Vec<String> = paths.iter().map(|path| git::literal(path)).collect();
    let specs: Vec<&str> = literals.iter().map(String::as_str).collect();
    for (path, spec) in paths.iter().zip(&specs) {
        let mut found = std::fs::symlink_metadata(cwd.join(path)).is_ok()
            || !git::listed_under(cwd, &[spec])?.is_empty();
        for end in &asked.ends {
            found = found || !git::under_at(cwd, end, &[spec])?.is_empty();
        }
        if !found {
            return Err(Unread::Nowhere((*path).to_string()));
        }
    }
    // with no path, a listing covers the directory it is made in and a patch the whole tree
    let at = if specs.is_empty() { top } else { cwd };
    let of: Vec<&str> = asked.of.iter().map(String::as_str).collect();
    let shape = Shape {
        context: 3,
        moved:   true,
    };
    let patch = patch::read(at, shape, &of, &specs)?;
    let (in_conflict, not_tracked) = if asked.of_tree {
        (git::in_conflict(at, &specs)?, git::not_tracked(at, &specs)?)
    } else {
        (Vec::new(), Vec::new())
    };
    Ok(Change {
        patch,
        in_conflict,
        not_tracked,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Mutation that fails it: a word handed to git that is an option of its, or a revision left out.
    #[test]
    fn a_range_is_one_of_three_shapes() {
        let ends = |text| Range::of(text).map(|range| range.ends);
        assert_eq!(ends("a..b"), Some(Ends::Two("a", "b")));
        assert_eq!(ends("a...b"), Some(Ends::Parted("a", "b")));
        assert_eq!(ends("HEAD~2"), Some(Ends::One("HEAD~2")));
        assert_eq!(ends("a.."), Some(Ends::Two("a", "HEAD")));
        assert_eq!(ends("...b"), Some(Ends::Parted("HEAD", "b")));
        for none in [
            "",
            "..",
            "...",
            "-R",
            "--output=x",
            "^a",
            "a..^b",
            "^a..b",
            "a..-b",
            "a..b..c",
            "a....b",
        ] {
            assert_eq!(ends(none), None, "{none}");
        }
    }
}
