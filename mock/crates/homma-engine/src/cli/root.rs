//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The root command, its flags, and the list of commands it holds.

use kolli::{
    Command,
    CommandSet,
    Count,
    Described,
    Handed,
    List,
    Switch,
    Value,
    command,
    flag,
    operand,
};

use crate::cli::values::{Format, ManifestFile, WorkspaceDir};
use crate::cli::{
    agent,
    agents,
    answers,
    archive,
    ask,
    capture,
    docs,
    engine,
    forge,
    help,
    hook,
    identity,
    local,
    migrate,
    milestone,
    org,
    release,
    repo,
    rules,
    seat,
    skills,
    start,
    status,
    summarise,
    surface,
    tools,
    verify,
    what,
};

flag! {
    /// Wins over `--dir` when both are given.
    ///
    /// When the file does not exist or fails to parse, commands that read config exit non-zero with
    /// an explanatory diagnostic on stderr.
    pub Config: Value<ManifestFile> = "config", 'c', "Path to `homma.toml`"
}

flag! {
    /// The launcher always passes this, resolved absolutely, so which directory the command was
    /// typed in never changes which clone it reads. The start verbs write and judge the tree they
    /// run in, the innermost one git resolves from the directory the variable
    /// `[start] project_variable` names where it is set, else from this directory, and from the
    /// working directory where this is not given, and keep their records in that tree's own git
    /// directory; this names the clone whose rows and steps they use. Typed by hand it does the same
    /// thing for the same reason.
    pub Dir: Value<WorkspaceDir> = "dir",
    "The workspace root, which is the directory `homma.toml` sits in"
}

flag! {
    /// Human is the default; JSON emits one document per command to stdout for machine consumption.
    pub Output: Value<Format> = "output", "Output format"
}

flag! {
    /// `-v` = info, `-vv` = debug, `-vvv` = trace. Without any `-v` flag the default is the `warn`
    /// level.
    ///
    /// The `RUST_LOG` env var overrides this when set; use it for finer per-module filters
    /// (e.g. `RUST_LOG=homma=trace,gix=info`).
    pub Verbose: Count = "verbose", 'v', "Verbosity"
}

flag! { alone pub Version: Switch = "version", 'V', "Print the version" }

operand! { pub ToolWords: Handed = "tool", "a promoted tool and the words it is given" }

/// `homma` with the commands `sub`, the one place the root is declared.
macro_rules! homma {
    ($($sub:ty),+ $(,)?) => {
        command! {
            /// Speaks git and the forge apis itself, no shelling out to a provider cli.
            pub Homma = "homma",
            "One command for a directory of repositories that belong together" {
                flags: [Config, Dir, Output, Verbose, Version],
                operands: [ToolWords],
                sub: [$($sub),+],
            }
        }
    };
}

#[cfg(feature = "search")]
homma!(
    status::Status,
    org::Org,
    verify::Verify,
    repo::Repo,
    forge::Forge,
    agent::Agent,
    docs::Docs,
    local::Local,
    rules::Rules,
    skills::Skills,
    agents::Agents,
    seat::Seat,
    start::Start,
    surface::Surface,
    release::Release,
    milestone::Milestone,
    engine::Engine,
    hook::Hook,
    migrate::Migrate,
    archive::Archive,
    capture::Capture,
    answers::Answers,
    identity::Identity,
    tools::Tools,
    what::What,
    crate::cli::search::Search,
    ask::Ask,
    summarise::Summarise,
    help::Help,
);

#[cfg(not(feature = "search"))]
homma!(
    status::Status,
    org::Org,
    verify::Verify,
    repo::Repo,
    forge::Forge,
    agent::Agent,
    docs::Docs,
    local::Local,
    rules::Rules,
    skills::Skills,
    agents::Agents,
    seat::Seat,
    start::Start,
    surface::Surface,
    release::Release,
    milestone::Milestone,
    engine::Engine,
    hook::Hook,
    migrate::Migrate,
    archive::Archive,
    capture::Capture,
    answers::Answers,
    identity::Identity,
    tools::Tools,
    what::What,
    ask::Ask,
    summarise::Summarise,
    help::Help,
);

/// The built-in commands, as the root declares them.
pub fn commands() -> &'static List<Described> {
    <<Homma as Command>::Sub as CommandSet>::LIST
}

/// The built-in groups: the commands that hold commands, less `tools`, which hands no word on since
/// `homma tools run <name>` is how any tool is named.
pub fn groups() -> impl Iterator<Item = &'static str> {
    commands()
        .iter()
        .filter(|c| c.sub.iter().next().is_some() && c.name != <tools::Tools as Command>::NAME)
        .map(|c| c.name)
}
