//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma hook`.

use kolli::{Handed, One, Optional, Text, command, operand};

use crate::cli::shared::ToolVerb;

operand! { pub RepoName: One<Text> = "repo", "the repository's directory name under the workspace root" }
operand! {
    pub Surveyed: Optional<Text> = "repo",
    "a repository's directory name under the workspace root"
}
operand! { pub Event: One<Text> = "event", "the git event, `pre-commit`, `pre-push` and the rest" }
operand! {
    /// Passed on to every entry. Only an entrypoint passes them.
    pub Args: Handed = "arg", "what git hands the hook after its own name"
}

command! {
    /// Where the repository's hooks path is git-shook's, register a manifest generated from every
    /// layer with it instead, and run `git shook install --yes --only homma`, so the yes covers that
    /// manifest and no tracked `shook.toml`.
    pub Install = "install",
    "Write one entrypoint per event the `[hooks]` table names into the repository's own hooks \
     directory, or refuse and say why" {
        flags: [],
        operands: [RepoName],
        sub: [],
    }
}

command! {
    /// With a repository, whether git reaches each of its events. Exits non-zero when anything needs
    /// looking at.
    pub Doctor = "doctor",
    "Which `homma.*.toml` files the hooks are read from, which are named and absent, and which are \
     present and named by nothing, never read" {
        flags: [],
        operands: [Surveyed],
        sub: [],
    }
}

command! {
    pub Run = "run",
    "What an entrypoint calls: run the event's entries, in order, against what the event touched, \
     and exit with the first refusal" {
        flags: [],
        operands: [Event, Args],
        sub: [],
    }
}

command! {
    pub Hook = "hook",
    "The git hooks: one entrypoint per event in the repository's own hooks directory, or an entry \
     registered with git-shook where that owns the hooks path, running the entries `[hooks]` in \
     `homma.toml` and in the overlay files its `layers` key names, the release gate on `pre-push` \
     among them whether or not the table is written" {
        flags: [],
        operands: [ToolVerb],
        sub: [Install, Doctor, Run],
    }
}
