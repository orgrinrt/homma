//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma agent`.

use kolli::{One, Switch, Text, Value, command, flag, operand};

use crate::cli::shared::ToolVerb;

flag! { pub OnlyRepo: Value<Text> = "repo", "Single repo from `homma.toml`. Default: all" }

flag! {
    pub ContinueOnError: Switch = "continue-on-error", "Keep going after a per-repo regen failure"
}

flag! {
    /// The shared tool configs and the workspace aggregation still run, against the already-rendered
    /// per-repo `.claude/`.
    pub SkipCargoMock: Switch = "skip-cargo-mock", "Skip the per-repo `cargo mock` step"
}

flag! {
    pub SkipConfigs: Switch = "skip-configs",
    "Skip comparing each repo against the shared tool configs"
}

flag! {
    /// Per-repo `cargo mock` and the shared tool configs still run.
    pub SkipAggregate: Switch = "skip-aggregate",
    "Skip the workspace aggregation step, and with it the commit gate, the declared hooks and the \
     settings merge"
}

flag! {
    /// The command `agent_surfaces` under `[paths]` names passes it when it runs the regen for the
    /// hook wrappers.
    pub SkipSurfaces: Switch = "skip-surfaces",
    "Skip rendering the workspace's own rules, skills and personas through the command \
     `agent_surfaces` under `[paths]` names"
}

flag! {
    /// Without the flag the file is read and left as it is, and each registration of the regen's own
    /// found in it is named in one line.
    pub SweepShared: Switch = "sweep-shared",
    "Sweep homma's registrations out of the clone's tracked shared settings file, the one run of \
     the regen that changes it"
}

operand! { pub Event: One<Text> = "event", "the host event, as the host names it" }

command! {
    /// For each member repo (or one when `--repo` is set), reports whether it carries a
    /// `mockspace.toml`, which is what adopting mockspace is, and for one that does, whether its
    /// mock directory, `.claude/`, `.github/instructions/` and the git hooks wiring are present.
    pub Status = "status", "Discover per-repo mockspace agent-template state" {
        flags: [OnlyRepo],
        operands: [],
        sub: [],
    }
}

command! {
    /// Reads the payload the host hands a hook on stdin and prints nothing where no row applies, the
    /// host's deny where a row stops the call, and added context where a reminder is due. The
    /// wrapper the regen writes for each event the rows name is what calls it.
    pub Nudge = "nudge", "Run the nudges under `[agent.nudges]` on one host event" {
        flags: [],
        operands: [Event],
        sub: [],
    }
}

command! {
    /// Four stages:
    /// 1. Run `cargo mock` in each member repo with a `mockspace.toml`, regenerating
    ///    `.claude/rules/*.md` and `.claude/hooks/*.sh` from the builtin rules and whatever `agent/`
    ///    templates the repo adds under its mock directory.
    /// 2. Compare each repo's shared tool configs against the shared copies and say what is
    ///    missing. `homma repo config init` places it.
    /// 3. Aggregate per-repo rules and hooks into the workspace `.claude/`, with each repo's rules
    ///    and hooks scoped to only activate when work touches that repo's tree.
    /// 4. Render the workspace's own rules, skills and personas through the command
    ///    `agent_surfaces` under `[paths]` names, run as `<command> regen`; skipped, and said so,
    ///    where it is unset.
    ///
    /// Repos without a `mockspace.toml` skip the first stage, not fail it. Each `--skip-*` flag
    /// leaves the other stages running. `--skip-aggregate` also skips what follows the loop beside
    /// it: writing the commit gate, the declared hooks and the merge of the local settings.
    pub Regen = "regen",
    "Regenerate per-repo agent surfaces and aggregate them at the workspace level" {
        flags: [
            OnlyRepo, ContinueOnError, SkipCargoMock, SkipConfigs, SkipAggregate, SkipSurfaces,
            SweepShared
        ],
        operands: [],
        sub: [],
    }
}

command! {
    /// Each member repo that has adopted mockspace renders its own `.claude/` and `.github/` via
    /// `cargo mock`, from the builtin rules and whatever `agent/` templates it adds. `homma agent`
    /// walks the workspace and either discovers per-repo state (`status`) or drives the regen in
    /// each (`regen`).
    pub Agent = "agent", "Workspace-level mockspace agent-template orchestration" {
        flags: [],
        operands: [ToolVerb],
        sub: [Status, Nudge, Regen],
    }
}
