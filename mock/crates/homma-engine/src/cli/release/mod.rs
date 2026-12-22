//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma release`: the gate, the record it leaves, and the merge, tag, changelog, forge release and
//! registry publish that carry `dev` onto `main`.

pub mod auth;
pub mod estate;
pub mod versions;

use kolli::{Maybe, One, Optional, Rest, Switch, Text, Value, command, flag, operand};

use crate::cli::bounds::HOOK_ARGS;
use crate::cli::shared::ToolVerb;
use crate::cli::values::{LevelName, VersionNumber};

flag! {
    /// The gate measures the tree it is given and nothing else.
    pub Sha: Value<Text> = "sha", "Refuse unless the checkout is at this sha"
}

flag! {
    /// Reads the refs being pushed on stdin, gates the tip when it is among them, and exits non-zero
    /// on red so the push stops.
    pub Hook: Switch = "hook", "What the pre-push hook calls"
}

flag! {
    pub Post: Value<Text> = "post",
    "Post the status of an already recorded run on this sha again, without running anything"
}

flag! {
    /// What the pre-push hook leaves behind, since it measures a commit the push has not sent yet.
    pub Await: Switch = "await",
    "With `--post`: wait until the forge knows the commit before posting, up to ten minutes"
}

flag! {
    /// Never inferred.
    pub Level: Value<LevelName> = "level", "`patch`, `minor` or `major`"
}

flag! {
    /// How a pre-release is cut, since no level makes one. One step above the last tag.
    pub Version: Value<VersionNumber> = "version", "The next version, named outright"
}

flag! { pub DryRun: Switch = "dry-run", "Stop after printing the plan" }

flag! {
    pub NoAttach: Switch = "no-attach",
    "Attach no built file to the forge release, whatever the workspace declares"
}

operand! {
    pub Repo: Optional<Text> = "repo",
    "the repository's directory name; the working directory's when omitted"
}

operand! {
    pub RunRepo: Optional<Text> = "repo",
    "one repository; every repository with something unreleased when omitted"
}

operand! { pub BadgeRepo: One<Text> = "repo", "the repository's directory name" }

operand! {
    /// What git hands a pre-push hook after its own arguments: the remote's name and url. Read by
    /// nothing here; the refs come on stdin.
    pub GitArgs: Rest<Text, HOOK_ARGS> = "git-arg", "what git hands the hook, read by nothing"
}

command! {
    /// Exits non-zero when any blocks.
    pub Check = "check", "The invariants a release rests on, by id, blocking ones first" {
        flags: [],
        operands: [Repo],
        sub: [],
    }
}

command! {
    pub Gate = "gate", "Run the gate on the checkout now, record the run, post its status" {
        flags: [Sha, Hook, Post, Await],
        operands: [Repo, GitArgs],
        sub: [],
    }
}

command! {
    pub Plan = "plan", "Print what a release at this level would do, and do nothing" {
        flags: [Level, Version],
        operands: [Repo],
        sub: [],
    }
}

command! {
    /// One repository, or every repository with something unreleased when omitted.
    pub Run = "run",
    "The release: check, the recorded green run, the plan, then the bump, the merge and tag, the \
     forge release, the publishes and the badges" {
        flags: [Level, Version, DryRun, NoAttach],
        operands: [RunRepo],
        sub: [],
    }
}

command! {
    pub Badges = "badges",
    "Rewrite the `badges` branch from the newest recorded run and the current version" {
        flags: [],
        operands: [BadgeRepo],
        sub: [],
    }
}

command! {
    pub Release = "release",
    "The release: a gate run on the pushing machine, its record and commit status, and the merge, \
     tag, changelog, forge release and registry publish that carry the working trunk onto the \
     release line" {
        flags: [],
        operands: [ToolVerb],
        sub: [Check, Gate, Plan, Run, Badges, auth::Auth, versions::Versions, estate::Estate],
    }
}

/// What a release moves the repo's own line to: a level, or a version named outright, at most one.
/// With neither, a named repo releases its members on lines of their own alone, where its own line
/// has nothing to release.
#[derive(Debug, Clone, Default)]
pub struct TargetArgs {
    pub level:   Option<homma_api::Level>,
    pub version: Option<homma_api::Version>,
}

impl TargetArgs {
    /// What `--level` and `--version` held.
    pub fn from_held(level: &Maybe<homma_api::Level>, version: &Maybe<homma_api::Version>) -> Self {
        Self {
            level:   match level {
                Maybe::Is(level) => Some(*level),
                Maybe::Isnt => None,
            },
            version: match version {
                Maybe::Is(version) => Some(version.clone()),
                Maybe::Isnt => None,
            },
        }
    }

    /// The one the command line named, or none; [`TargetArgs::fits`] refuses a line naming both.
    pub fn target(&self) -> Option<homma_api::Target> {
        self.version
            .clone()
            .map(homma_api::Target::Version)
            .or(self.level.map(homma_api::Target::Level))
    }

    /// Refuses a level beside a version.
    pub fn fits(&self) -> Result<(), crate::cmd::unfit::Unfit> {
        crate::cmd::unfit::at_most_one(
            (self.level.is_some(), "--level"),
            (self.version.is_some(), "--version"),
        )
    }
}
