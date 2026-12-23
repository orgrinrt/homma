//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! One [`Runs`] for each command of the line, under the trail that reaches it: each body is what the
//! command does with what its line bound.
//!
//! [`Runs`]: kolli::Runs

use std::ffi::OsString;
use std::path::PathBuf;

use anyhow::{Result, anyhow};
use kolli::Maybe;

use super::{Alone, Globals, Outcome, config_path};
use crate::cli::{PrinciplesArgs, SessionArgs};

/// The root's flags, read from above by the bound command `$args`, with logging started.
macro_rules! globals {
    ($engine:ident, $args:ident) => {
        $engine.globals(
            $args.above::<$crate::cli::Config, _>(),
            $args.above::<$crate::cli::Dir, _>(),
            $args.above::<$crate::cli::Output, _>(),
            $args.above::<$crate::cli::Verbose, _>(),
        )
    };
}

/// The session the bound command `$args` names, from its `--role` and `--place`.
macro_rules! session {
    ($args:ident) => {
        $crate::cmd::runs::session_of(
            $args.flag::<$crate::cli::shared::Role, _>(),
            $args.flag::<$crate::cli::shared::At, _>(),
        )
    };
}

/// Where the bound command `$args` says the principles are, all three or none.
macro_rules! principles {
    ($args:ident) => {
        $crate::cmd::runs::principles_of(
            $args.flag::<$crate::cli::shared::Principles, _>(),
            $args.flag::<$crate::cli::shared::PrinciplePrefix, _>(),
            $args.flag::<$crate::cli::shared::PrincipleTitle, _>(),
        )
    };
}

/// Where the bound command `$args` says the modes are, all three or none.
macro_rules! modes {
    ($args:ident) => {
        $crate::cmd::runs::modes_of(
            $args.flag::<$crate::cli::shared::Modes, _>(),
            $args.flag::<$crate::cli::shared::ModePrefix, _>(),
            $args.flag::<$crate::cli::shared::ModeBodyMax, _>(),
            $args.flag::<$crate::cli::shared::NoEffort, _>().get(),
        )
    };
}

mod diffing;
mod find;
mod identity;
mod more;
mod oneshot;
mod release;
mod root;
mod saving;
mod seat;
mod sessions;
mod steps;
mod waiting;
mod workspace;

/// The text a flag or an operand held.
fn text(held: &Maybe<&str>) -> Option<String> {
    word(held).map(str::to_string)
}

/// The text a flag or an operand held, as the line holds it.
fn word<'a>(held: &Maybe<&'a str>) -> Option<&'a str> {
    match held {
        Maybe::Is(text) => Some(text),
        Maybe::Isnt => None,
    }
}

/// The path a flag or an operand held.
fn path(held: &Maybe<&str>) -> Option<PathBuf> {
    word(held).map(PathBuf::from)
}

/// The value a flag or an operand held.
fn value<T: Clone>(held: &Maybe<T>) -> Option<T> {
    match held {
        Maybe::Is(value) => Some(value.clone()),
        Maybe::Isnt => None,
    }
}

/// A value the declaration says the line gives, which the reader refused a line without.
fn given<T: Clone>(held: &Maybe<T>, name: &str) -> Result<T> {
    value(held).ok_or_else(|| anyhow!("`{name}` is missing"))
}

/// Words gathered, owned.
fn owned<'a>(words: impl IntoIterator<Item = &'a &'a str>) -> Vec<String> {
    words.into_iter().map(|word| (*word).to_string()).collect()
}

/// Words handed on, as a tool's process takes them.
fn os(words: &[&str]) -> Vec<OsString> {
    words.iter().map(OsString::from).collect()
}

/// A group's line: its screen where it was named bare, else the words handed to the tool of its
/// name.
fn handed(globals: &Globals, group: &'static str, words: &[&str]) -> Result<Outcome> {
    if words.is_empty() {
        return crate::screen::bare(&[group], globals);
    }
    super::tools::run_handed(globals, group, &os(words))
}

fn session_of(
    role: &Maybe<homma_api::session::RoleName>,
    place: &Maybe<homma_api::session::Place>,
) -> SessionArgs {
    SessionArgs {
        role:  value(role),
        place: value(place),
    }
}

fn principles_of(
    principles: &Maybe<&str>,
    prefix: &Maybe<&str>,
    title: &Maybe<&str>,
) -> Result<PrinciplesArgs> {
    super::unfit::all_or_none(&[
        (word(principles).is_some(), "--principles"),
        (word(prefix).is_some(), "--principle-prefix"),
        (word(title).is_some(), "--principle-title"),
    ])?;
    Ok(PrinciplesArgs {
        principles:       path(principles),
        principle_prefix: text(prefix),
        principle_title:  text(title),
    })
}

fn modes_of(
    modes: &Maybe<&str>,
    prefix: &Maybe<&str>,
    body_max: &Maybe<usize>,
    no_effort: bool,
) -> Result<crate::cli::ModesArgs> {
    super::unfit::all_or_none(&[
        (word(modes).is_some(), "--modes"),
        (word(prefix).is_some(), "--mode-prefix"),
        (value(body_max).is_some(), "--mode-body-max"),
    ])?;
    Ok(crate::cli::ModesArgs {
        modes: path(modes),
        mode_prefix: text(prefix),
        mode_body_max: value(body_max),
        no_effort,
    })
}

/// The tools' root of the workspace the line names.
fn tools_root(globals: &Globals) -> PathBuf {
    super::tools::root(&config_path(globals))
}
