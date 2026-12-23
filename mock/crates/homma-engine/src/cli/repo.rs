//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma repo`.

use kolli::{One, Text, Value, command, flag, operand};

use crate::cli::shared::ToolVerb;

flag! { pub OnlyRepo: Value<Text> = "repo", "Single repo from `homma.toml`. Default: all" }

operand! { pub RepoName: One<Text> = "repo", "repo name from `homma.toml`" }

command! {
    pub Status = "status",
    "Show working-tree status (branch, dirty/clean, ahead/behind) for the named repo" {
        flags: [],
        operands: [RepoName],
        sub: [],
    }
}

command! {
    /// Exits non-zero when a repo is missing a config that is required of it, which is what the
    /// commit path reads.
    pub Check = "check", "Compare a repo against the shared configs and report. Writes nothing" {
        flags: [OnlyRepo],
        operands: [],
        sub: [],
    }
}

command! {
    pub Init = "init", "Place the shared configs a repo is missing, and stage them" {
        flags: [OnlyRepo],
        operands: [],
        sub: [],
    }
}

command! {
    /// Two verbs rather than one because the commit path needs a check that cannot write. Placing a
    /// config turns a check on, and a check that was not running has not been passing, so the
    /// consequences land wherever that tool looks. That is somebody's to face deliberately rather
    /// than something a gate does to them mid-commit.
    pub Config = "config", "The shared tool configs a repo is meant to have" {
        flags: [],
        operands: [],
        sub: [Check, Init],
    }
}

command! {
    pub Repo = "repo", "Per-repo operations over the local working tree" {
        flags: [],
        operands: [ToolVerb],
        sub: [Status, Config],
    }
}
