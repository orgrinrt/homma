//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! Why a release stopped, and at which step, with the words it says it in.

use std::fmt;

use homma_api::{Finding, Verdict};

use super::built_build::BuildError;
use super::changelog::BoundTooSmall;
use super::git::GitError;
use super::plan::PlanError;
use super::publish::PublishError;
use super::{version, version_lines};
use crate::forge::ForgeError;

/// How many of the paths that were taken away are named with a refusal.
const NAMED: usize = 10;

/// Why the release stopped, and at which step.
#[derive(Debug)]
pub enum ReleaseError {
    /// The check found something that blocks.
    Blocked(Vec<Finding>),
    /// No green gate run on the tip of the trunk.
    NoGreenRun {
        sha:   String,
        found: Option<Verdict>,
    },
    /// The tree is not on the trunk.
    NotOnTrunk(Option<String>),
    Plan(PlanError),
    Git(GitError),
    Version(version::VersionError),
    Io(std::io::Error),
    Forge(ForgeError),
    Publish(PublishError),
    /// A line naming the version that could not be written.
    VersionLines(version_lines::LinesError),
    /// The bound of a forge release body cannot hold a block's heading and the line that closes
    /// a cut body.
    Body(BoundTooSmall),
    /// The workspace's forge route made neither the tag nor the release by
    /// any of its routes, or could not be run; its own words.
    Route(String),
    /// The tag the remote holds names another commit than the one the
    /// release tagged.
    TagElsewhere {
        tag: String,
        at:  String,
        sha: String,
    },
    /// The forge refused a push to the release line, and the forge writes in
    /// use open no pull request.
    NoPullRequest(String),
    /// After a pull request into `base` was landed, the bump's into the
    /// trunk or the release's into the release line, the remote's `base` at
    /// `at` is not a merge of `tip` onto where it was.
    NotLanded {
        base: String,
        at:   String,
        /// What was landed, untagged: the bump, or the trunk's tip for the
        /// release line, which is not moved.
        tip:  String,
    },
    /// A bump set aside before step 1 that could not be put back on the trunk.
    NotPutBack {
        sha:     String,
        why:     String,
        /// The refusal that had stopped the run, where one had.
        stopped: Option<Box<ReleaseError>>,
    },
    /// A bump a stopped run left on the trunk is for another version than
    /// the plan.
    PendingBump {
        found:   String,
        planned: String,
    },
    /// A file the bump must commit cannot be both committed and left as its
    /// owner has it.
    NotCommittable {
        file: String,
        why:  String,
    },
    /// Something is under way in the clone that a commit of the bump would end or come in the middle
    /// of, in git's word for it.
    UnderWay(&'static str),
    /// git could not open a directory of the clone, which it names, so what is in it is not known.
    Unopened(String),
    /// A lock file that names a bumped package could not be moved with it.
    Lock {
        /// Relative to the repository's root.
        lock: String,
        said: String,
    },
    /// The command that makes a repository's generated files could not be run or
    /// failed.
    PreRelease {
        hook: String,
        said: String,
    },
    /// That command ended well and left something the bump cannot be made over.
    PreReleaseLeft {
        hook: String,
        left: String,
    },
    /// A step that was refused could not put the tree back as it found it.
    NotAsFound {
        /// Each path, or what else, that is not as it was.
        left:    Vec<String>,
        /// Each path that was new and was taken away.
        taken:   Vec<String>,
        /// Whether the disk did not say of one of these when it was made.
        untold:  bool,
        /// The refusal that had stopped the step.
        stopped: Box<ReleaseError>,
    },
    /// A file the release builds could not be built, or was refused.
    Built(BuildError),
    /// The merge step 5 holds has another tree than the one the built files
    /// were built from, and nothing is tagged.
    NotBuilt {
        merge: String,
        has:   String,
        built: String,
    },
    /// A run finishing a release was given a version no tag names.
    NoTag(String),
    /// The tag a run was to finish is not on the release line.
    NotOnTheLine {
        tag:  String,
        line: String,
    },
    /// The rows the tag's message holds could not be read, or name a file the tag's tree does not
    /// declare.
    TagRows {
        tag: String,
        why: String,
    },
}

impl fmt::Display for ReleaseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReleaseError::Blocked(findings) => {
                writeln!(f, "the check blocks the release:")?;
                for x in findings.iter().filter(|x| x.severity.blocks()) {
                    writeln!(f, "  {} {}", x.id, x.message)?;
                }
                Ok(())
            },
            ReleaseError::NoGreenRun {
                sha,
                found,
            } => {
                match found {
                    Some(v) => {
                        write!(
                            f,
                            "the newest gate run on {sha} is {v}; a green one is needed"
                        )
                    },
                    None => {
                        write!(
                            f,
                            "no gate run recorded on {sha}; push it through the hook or run `homma release gate`"
                        )
                    },
                }
            },
            ReleaseError::NotOnTrunk(b) => {
                write!(
                    f,
                    "the tree is on {}, and a release runs from the trunk",
                    b.as_deref().unwrap_or("a detached head")
                )
            },
            ReleaseError::Plan(e) => write!(f, "{e}"),
            ReleaseError::Git(e) => write!(f, "{e}"),
            ReleaseError::Version(e) => write!(f, "{e}"),
            ReleaseError::Io(e) => write!(f, "{e}"),
            ReleaseError::Forge(e) => write!(f, "{e}"),
            ReleaseError::Publish(e) => write!(f, "{e}"),
            ReleaseError::VersionLines(e) => write!(f, "{e}"),
            ReleaseError::Body(e) => write!(f, "{e}"),
            ReleaseError::Route(said) => write!(f, "{said}"),
            ReleaseError::TagElsewhere {
                tag,
                at,
                sha,
            } => {
                write!(
                    f,
                    "the remote's {tag} names {at}, and the release tagged {sha}"
                )
            },
            ReleaseError::NoPullRequest(base) => {
                write!(
                    f,
                    "the forge takes no push to {base}, only a pull request, and those go through the workspace's `forge_route`, which it does not name"
                )
            },
            ReleaseError::NotLanded {
                base,
                at,
                tip,
            } => {
                write!(
                    f,
                    "the pull request into {base} left the forge's {base} at {at}, which is not a merge of {tip} onto where {base} was, so nothing is tagged; the forge's {base} is left as it is, for a human to settle"
                )
            },
            ReleaseError::NotPutBack {
                sha,
                why,
                stopped,
            } => {
                write!(
                    f,
                    "the bump {sha} a stopped run left was set aside and could not be put back on the trunk ({why}); `git reset --hard {sha}` on the trunk puts it back"
                )?;
                match stopped {
                    Some(refusal) => write!(f, "\nthe run had stopped on: {refusal}"),
                    None => Ok(()),
                }
            },
            ReleaseError::PendingBump {
                found,
                planned,
            } => {
                write!(
                    f,
                    "the trunk carries `{found}` from a run that stopped, and this run plans {planned}; it is left on the trunk"
                )
            },
            ReleaseError::NotCommittable {
                file,
                why,
            } => {
                write!(
                    f,
                    "the bump must commit {file}, and {why}; nothing was written"
                )
            },
            ReleaseError::UnderWay(what) => {
                write!(
                    f,
                    "a {what} is under way in the clone, which the commit of the bump would end or come in the middle of; end it first, nothing was written"
                )
            },
            ReleaseError::Lock {
                lock,
                said,
            } => {
                write!(
                    f,
                    "{lock} names a package the bump moves and could not be moved with it: {}",
                    said.trim()
                )
            },
            ReleaseError::PreRelease {
                hook,
                said,
            } => {
                write!(
                    f,
                    "{hook}, run before the bump is committed, failed: {}",
                    said.trim()
                )
            },
            ReleaseError::PreReleaseLeft {
                hook,
                left,
            } => {
                write!(
                    f,
                    "{hook}, run before the bump is committed, ended well and the bump is refused: {left}"
                )
            },
            ReleaseError::Unopened(what) => {
                write!(
                    f,
                    "git could not open {what} in the clone, so what is there is not known and would be taken for new; nothing was written"
                )
            },
            ReleaseError::NotAsFound {
                left,
                taken,
                untold,
                stopped,
            } => {
                write!(f, "{stopped}")?;
                if !left.is_empty() {
                    let left = left.join(", ");
                    write!(
                        f,
                        "\nand not all of the tree could be put back as it was: {left}"
                    )?;
                }
                if !taken.is_empty() {
                    let named = taken[.. taken.len().min(NAMED)].join(", ");
                    write!(f, "\nand what was new was taken away: {named}")?;
                    if taken.len() > NAMED {
                        write!(f, " and {} more", taken.len() - NAMED)?;
                    }
                }
                if *untold {
                    write!(
                        f,
                        "; the disk does not say when one of these was made, so it may have been there before"
                    )?;
                }
                Ok(())
            },
            ReleaseError::Built(e) => write!(f, "{e}"),
            ReleaseError::NotBuilt {
                merge,
                has,
                built,
            } => {
                write!(
                    f,
                    "the merge {merge} holds the tree {has}, and the built files were built from {built}, so nothing is tagged"
                )
            },
            ReleaseError::NoTag(version) => {
                write!(
                    f,
                    "no tag names the version {version}, so there is no release to finish"
                )
            },
            ReleaseError::NotOnTheLine {
                tag,
                line,
            } => {
                write!(
                    f,
                    "the tag {tag} is not on {line}, and only a release on the release line is finished"
                )
            },
            ReleaseError::TagRows {
                tag,
                why,
            } => write!(f, "the rows of the tag {tag}: {why}"),
        }
    }
}

impl std::error::Error for ReleaseError {}

macro_rules! from_err {
    ($($t:ty => $v:ident),*) => {$(
        impl From<$t> for ReleaseError {
            fn from(e: $t) -> Self { ReleaseError::$v(e) }
        }
    )*};
}

from_err!(PlanError => Plan, GitError => Git, version::VersionError => Version, std::io::Error => Io, ForgeError => Forge, PublishError => Publish, version_lines::LinesError => VersionLines, BuildError => Built, BoundTooSmall => Body);
