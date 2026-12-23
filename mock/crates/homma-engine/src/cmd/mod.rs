//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Command bodies, and [`Engine`], which runs every command of the line.
//!
//! Every command body takes [`Globals`], what the root's flags gave, plus any command-specific
//! arguments, performs its work, and returns an `anyhow::Result<()>`. Successful output goes to
//! stdout via [`crate::output::emit`]; errors propagate to `main` which writes them to stderr and
//! exits non-zero.

use std::fmt;
use std::ops::Deref;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use homma_core::Config;
use kolli::{Handler, Maybe, Refusal};

use crate::cli::{Homma, OutputFormat};

pub mod agent;
pub mod agents;
pub mod aggregate;
pub mod answers;
pub mod archive;
pub mod ask;
pub mod capture;
pub mod config;
pub mod declared;
// homma's roots outside any repository read through `renki-dirs`, which builds on unix only
pub mod diff;
#[cfg(unix)]
pub mod dirs;
pub mod docs;
pub mod engine;
#[cfg(test)]
pub mod fake_git;
pub mod forge;
pub mod gates;
pub(crate) mod hold;
pub mod hook;
pub mod identity;
pub(crate) mod ignored;
pub mod lease;
pub mod local;
pub mod migrate;
pub mod milestone;
pub mod more;
pub mod nudge;
pub mod org;
pub mod read;
pub mod registry;
pub mod release;
pub mod replace;
pub mod repo;
pub mod rules;
mod runs;
pub mod save;
#[cfg(feature = "search")]
pub mod search;
pub mod seat;
pub mod skills;
pub mod stand;
pub mod start;
pub mod status;
pub mod stray_targets;
pub mod summary;
pub mod surface;
pub mod tools;
pub mod unfit;
pub(crate) mod util;
pub mod verify;
pub mod wait;
pub mod what;

/// Outcome of running a command body.
///
/// Most commands either succeed or fail outright; some (notably `verify`)
/// run to completion, emit a structured report, and need the process to
/// exit non-zero. [`Outcome::ReportedFailure`] is the latter case: the
/// command already wrote its diagnostic to stdout; `main` translates this
/// into [`std::process::ExitCode::FAILURE`] without writing anything to
/// stderr (the report is the message). This keeps every exit through the
/// `main` return path so destructors and tracing flushes run normally.
pub enum Outcome {
    /// Command completed successfully. Exit 0.
    Ok,
    /// Command completed, emitted its own diagnostic, and signals a
    /// non-zero exit. Used by `verify` when checks fail.
    ReportedFailure,
    /// Command completed and asks the process to exit with this status. `answers delegate` uses 3
    /// to leave a write to mockspace, which is neither success nor failure.
    Exit(u8),
}

/// What the root's flags gave, which every command body takes.
#[derive(Debug, Clone)]
pub struct Globals {
    /// `--config`.
    pub config:    Option<PathBuf>,
    /// `--dir`.
    pub dir:       Option<PathBuf>,
    /// `--output`, human where not given.
    pub output:    OutputFormat,
    /// `-v`, counted.
    pub verbosity: u8,
}

impl Globals {
    /// What the four flags of the root held.
    pub fn from_held(
        config: &Maybe<&str>,
        dir: &Maybe<&str>,
        output: &Maybe<OutputFormat>,
        verbosity: &impl Deref<Target = usize>,
    ) -> Self {
        let path = |held: &Maybe<&str>| {
            match held {
                Maybe::Is(path) => Some(PathBuf::from(path)),
                Maybe::Isnt => None,
            }
        };
        Self {
            config:    path(config),
            dir:       path(dir),
            output:    match output {
                Maybe::Is(format) => *format,
                Maybe::Isnt => OutputFormat::Human,
            },
            verbosity: u8::try_from(**verbosity).unwrap_or(u8::MAX),
        }
    }
}

/// The handler that runs every command of the line.
pub struct Engine {
    /// Starts logging from the count `-v` gave, before a body runs.
    logging: fn(u8),
}

impl Engine {
    pub fn new(logging: fn(u8)) -> Self {
        Self {
            logging,
        }
    }

    /// The root's flags, read from above by the command that runs, with logging started.
    fn globals(
        &self,
        config: &Maybe<&str>,
        dir: &Maybe<&str>,
        output: &Maybe<OutputFormat>,
        verbosity: &impl Deref<Target = usize>,
    ) -> Globals {
        let globals = Globals::from_held(config, dir, output, verbosity);
        (self.logging)(globals.verbosity);
        globals
    }
}

impl Handler for Engine {
    type Out = Result<Outcome>;
    type Root = Homma;
}

/// A flag of a command alone, given before a word handed on as a verb of a tool.
///
/// The reader refuses such a flag before a command it knows, and a handed word is one it does not,
/// so the line is refused here with the reader's own words.
#[derive(Debug)]
pub struct Alone(pub &'static str);

impl fmt::Display for Alone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let refusal = Refusal::Alone {
            long: self.0,
        };
        kolli::refused("homma", &refusal, &mut [0usize; 1], f)
    }
}

impl std::error::Error for Alone {}

/// A word after a command `help` was asked for that holds no commands, in the line the reader says of a
/// word it has no place for.
#[derive(Debug)]
pub struct OneTooMany(pub String);

impl fmt::Display for OneTooMany {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "homma: `{}` is one word too many", self.0)
    }
}

impl std::error::Error for OneTooMany {}

/// Where the configuration is, from the two flags that can say so.
///
/// `--config` names the file and wins. `--dir` names the directory it sits in,
/// which is what the launcher passes, resolved absolutely, so the command
/// operates on the same workspace whichever directory it was typed in. With
/// neither, the bare name is left relative and resolves against the current
/// directory, which is the shape a hand-run command in a workspace root wants.
///
/// One function rather than a computation repeated per command: the `org` arm
/// carried its own copy and would have kept reading `./homma.toml` while every
/// other command honoured `--dir`.
pub(crate) fn config_path(globals: &Globals) -> PathBuf {
    manifest_path(globals.config.as_deref(), globals.dir.as_deref())
}

/// [`config_path`] over the two flags themselves, for a usage screen, which no command body runs.
pub(crate) fn manifest_path(config: Option<&Path>, dir: Option<&Path>) -> PathBuf {
    if let Some(path) = config {
        return path.to_path_buf();
    }
    match dir {
        Some(dir) => dir.join("homma.toml"),
        None => PathBuf::from("homma.toml"),
    }
}

/// Resolve the config path and parse it.
pub(crate) fn load_config(globals: &Globals) -> Result<Config> {
    let cfg = load_config_unsaid(globals)?;
    say_unread(&cfg);
    Ok(cfg)
}

/// [`load_config`] with every clone of the workspace a member, whatever `repos` the local file names.
pub(crate) fn load_config_whole(globals: &Globals) -> Result<Config> {
    let path = config_path(globals);
    let cfg = Config::from_path_whole(&path)
        .with_context(|| format!("loading config from {}", path.display()))?;
    say_unread(&cfg);
    Ok(cfg)
}

/// [`load_config`] saying nothing of the unread entries, for the two verbs that say them
/// themselves: `status`, in its report, and `agent regen` where it refuses over them.
pub(crate) fn load_config_unsaid(globals: &Globals) -> Result<Config> {
    let path = config_path(globals);
    Config::from_path(&path).with_context(|| format!("loading config from {}", path.display()))
}

/// The unread entries said once on stderr.
pub(crate) fn say_unread(cfg: &Config) {
    static SAID: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if let Some(note) = cfg.unread_note() {
        if !SAID.swap(true, std::sync::atomic::Ordering::Relaxed) {
            eprintln!("homma: {note}");
        }
    }
}

#[cfg(test)]
mod config_path_tests {
    use super::*;
    use crate::cli::recording::ran;

    /// What the root's flags of a line give, read the way `main` reads it.
    fn parsed(args: &[&str]) -> Globals {
        ran(args).globals
    }

    #[test]
    fn the_dir_flag_is_accepted_at_all() {
        // The launcher passes it unconditionally, so an engine that rejects it
        // cannot be run through the launcher at all. That is how it was found:
        // `error: unexpected argument '--dir' found`, on every subcommand.
        let globals = parsed(&["--dir", "/tmp/ws", "status"]);
        assert_eq!(
            globals.dir.as_deref(),
            Some(std::path::Path::new("/tmp/ws"))
        );
    }

    #[test]
    fn the_config_sits_in_the_directory_the_dir_flag_names() {
        let globals = parsed(&["--dir", "/tmp/ws", "status"]);
        assert_eq!(
            config_path(&globals),
            std::path::PathBuf::from("/tmp/ws/homma.toml")
        );
    }

    #[test]
    fn a_named_config_wins_over_the_directory() {
        let globals = parsed(&["--dir", "/tmp/ws", "-c", "/elsewhere/other.toml", "status"]);
        assert_eq!(
            config_path(&globals),
            std::path::PathBuf::from("/elsewhere/other.toml")
        );
    }

    #[test]
    fn with_neither_flag_the_bare_name_resolves_against_the_current_directory() {
        let globals = parsed(&["status"]);
        let path = config_path(&globals);
        assert_eq!(path, std::path::PathBuf::from("homma.toml"));
        assert!(
            path.is_relative(),
            "a hand-run command in a workspace root reads that root's config"
        );
    }

    #[test]
    fn the_flag_parses_through_a_nested_subcommand_too() {
        // `org list` is two levels down, and a flag that is global on the root
        // but not inherited would be rejected there. This is about parsing;
        // that the `org` body actually honours it is
        // `runs_from_anywhere.rs`, which runs the binary.
        let globals = parsed(&["--dir", "/tmp/ws", "org", "list"]);
        assert_eq!(
            config_path(&globals),
            std::path::PathBuf::from("/tmp/ws/homma.toml")
        );
    }

    #[test]
    fn the_flag_is_taken_after_the_subcommand_too() {
        // Which is how a user types it, and how anything forwarding arguments
        // through a subcommand would end up ordering them.
        let globals = parsed(&["status", "--dir", "/tmp/ws"]);
        assert_eq!(
            config_path(&globals),
            std::path::PathBuf::from("/tmp/ws/homma.toml")
        );
    }
}
