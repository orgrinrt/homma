//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The command line, declared as types kolli reads: a module for each top-level command holding its
//! flags, operands and commands, and here the root command `homma` with its flags and the list of
//! commands it holds. The values that are not plain text are in [`values`], the bound of each list in
//! [`bounds`], and what more than one top-level command declares in [`shared`].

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

pub mod agent;
pub mod agents;
pub mod answers;
pub mod archive;
pub mod ask;
pub mod bounds;
pub mod capture;
pub mod diff;
pub mod docs;
pub mod engine;
pub mod fetch;
pub mod forge;
pub mod help;
pub mod hook;
pub mod identity;
pub mod local;
pub mod migrate;
pub mod milestone;
pub mod more;
pub mod oneshot;
pub mod org;
pub mod read;
pub mod release;
pub mod replace;
pub mod repo;
pub mod rules;
pub mod sample;
pub mod save;
#[cfg(feature = "search")]
pub mod search;
pub mod seat;
pub mod shared;
pub mod skills;
pub mod start;
pub mod status;
pub mod summarise;
pub mod surface;
pub mod tools;
pub mod values;
pub mod verify;
pub mod wait;
pub mod what;

/// A handler that records what a line ran, for the tests that read one.
#[cfg(test)]
pub(crate) mod recording;
#[cfg(test)]
mod tests;

pub use shared::{ModesArgs, PrinciplesArgs, SessionArgs};
use values::{Format, ManifestFile, WorkspaceDir};
pub use values::{LineFormat, OutputFormat, RoleArg};

/// The engine's version: the revision its build was handed as
/// `RENKI_REVISION`, which renki sets from what the install names, or the
/// crate's version where the build named none. Read when the crate compiles,
/// and rustc records the variable as an input, so a new value rebuilds it.
pub const VERSION: &str = version_of(option_env!("RENKI_REVISION"));

/// `revision` where it is named and not empty, else the crate's version.
pub const fn version_of(revision: Option<&'static str>) -> &'static str {
    match revision {
        Some(r) if !r.is_empty() => r,
        _ => env!("CARGO_PKG_VERSION"),
    }
}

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
    pub Output: Value<Format> = "output", "Output format, `human` or `json`"
}

flag! {
    /// `-v` = info, `-vv` = debug, `-vvv` = trace. Without any `-v` flag the default is the `warn`
    /// level.
    ///
    /// The `RUST_LOG` env var overrides this when set; use it for finer per-module filters
    /// (e.g. `RUST_LOG=homma=trace,gix=info`).
    pub Verbose: Count = "verbose", 'v', "Say more on standard error: `-v` info, `-vv` debug, `-vvv` trace"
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
    search::Search,
    ask::Ask,
    fetch::Fetch,
    read::Read,
    more::More,
    save::Save,
    replace::Replace,
    diff::Diff,
    wait::Wait,
    summarise::Summarise,
    oneshot::Oneshot,
    sample::Sample,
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
    fetch::Fetch,
    read::Read,
    more::More,
    save::Save,
    replace::Replace,
    diff::Diff,
    wait::Wait,
    summarise::Summarise,
    oneshot::Oneshot,
    sample::Sample,
    help::Help,
);

/// The built-in commands, as the root declares them.
pub fn commands() -> &'static List<Described> {
    <<Homma as Command>::Sub as CommandSet>::LIST
}

/// The first of `words` that has no place in the name of a command, one word a command: one that opens
/// with a dash, which no name does, or one after a command that holds none. Nothing where the words end
/// on a command, or leave the built-in ones for the words of a tool.
pub fn past_a_command<'a>(words: &[&'a str]) -> Option<&'a str> {
    let (run, within, named) = down(words);
    let mut rest = words[named ..].iter().copied();
    if !run.is_empty() && within.iter().next().is_none() {
        return rest.next();
    }
    rest.find(|word| word.starts_with('-'))
}

/// The unbroken run of `words` from the first that name commands, each one of the command before
/// it: their names, the commands the last of them holds, the root's where there is none, and how
/// many words they are.
pub fn down(words: &[&str]) -> (Vec<&'static str>, &'static List<Described>, usize) {
    let mut within = commands();
    let mut run = Vec::new();
    for word in words {
        let Some(named) = within.iter().find(|c| c.name == *word) else {
            break;
        };
        run.push(named.name);
        within = named.sub;
    }
    let named = run.len();
    (run, within, named)
}

/// The built-in groups: the commands that hold commands, less `tools`, which hands no word on since
/// `homma tools run <name>` is how any tool is named.
pub fn groups() -> impl Iterator<Item = &'static str> {
    commands()
        .iter()
        .filter(|c| c.sub.iter().next().is_some() && c.name != <tools::Tools as Command>::NAME)
        .map(|c| c.name)
}
