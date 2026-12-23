//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A handler that records which command a line ran and what it held, so a test reads a line the way
//! the engine does and runs nothing.

use kolli::{Bound, Flag, Handler, Help, Maybe, Operand, Outcome, Runs, Stop, read as bind, set};

use super::release::{TargetArgs, auth, estate, versions};
#[cfg(feature = "search")]
use super::search::{SearchArgs, search_args};
use super::*;
use crate::cmd::Globals;

/// What a line ran.
#[derive(Debug)]
pub struct Seen {
    /// The command's names from below the root, space separated; empty for the root.
    pub ran:     &'static str,
    /// What the root's flags gave.
    pub globals: Globals,
    /// Each flag and operand the command declares, by its name, with what it held.
    held:        Vec<(&'static str, Vec<String>)>,
    /// What a release is aimed at, for the verbs that take it.
    pub target:  Option<TargetArgs>,
    /// What a search was asked, for `search`.
    #[cfg(feature = "search")]
    pub search:  Option<SearchArgs>,
}

impl Seen {
    /// Every value the flag or operand `name` held.
    pub fn all(&self, name: &str) -> &[String] {
        &self
            .held
            .iter()
            .find(|(held, _)| *held == name)
            .unwrap_or_else(|| panic!("`{}` declares no `{name}`", self.ran))
            .1
    }

    /// The one value `name` held, if it was given.
    pub fn one(&self, name: &str) -> Option<&str> {
        self.all(name).first().map(String::as_str)
    }

    /// Whether the switch or flag `name` was given.
    pub fn on(&self, name: &str) -> bool {
        !self.all(name).is_empty()
    }
}

/// Why a line ran nothing.
#[derive(Debug)]
pub enum Stopped {
    /// `--help` or `-h`.
    Help(Help),
    /// The line the reader refused it with.
    Refused(String),
}

struct Recorder;

impl Handler for Recorder {
    type Out = Seen;
    type Root = Homma;
}

/// Read `args`, the words after the program's name.
pub fn read(args: &[&str]) -> Result<Seen, Stopped> {
    match bind(args, &mut Recorder) {
        Outcome::Ok(seen) => Ok(seen),
        Outcome::Err(Stop::Help(help)) => Err(Stopped::Help(help)),
        Outcome::Err(Stop::Refused(refusal)) => {
            let mut rows = [0usize; 64];
            let mut line = String::new();
            kolli::refused("homma", &refusal, &mut rows, &mut line).expect("a string takes it");
            Err(Stopped::Refused(line))
        },
    }
}

/// [`read`], for a line that runs.
pub fn ran(args: &[&str]) -> Seen {
    read(args).unwrap_or_else(|stop| panic!("{args:?} stopped: {stop:?}"))
}

/// [`read`], for a line the reader refuses.
pub fn refusal(args: &[&str]) -> String {
    match read(args) {
        Err(Stopped::Refused(line)) => line,
        other => panic!("{args:?} was not refused: {other:?}"),
    }
}

fn one<T: ToString>(held: &Maybe<T>) -> Vec<String> {
    match held {
        Maybe::Is(value) => vec![value.to_string()],
        Maybe::Isnt => Vec::new(),
    }
}

fn shown<T: std::fmt::Debug>(held: &Maybe<T>) -> Vec<String> {
    match held {
        Maybe::Is(value) => vec![format!("{value:?}")],
        Maybe::Isnt => Vec::new(),
    }
}

/// What the flag or operand of the bound command `$args` held, under its name, by its kind.
macro_rules! held {
    ($args:ident, switch $f:ty) => {
        (
            <$f as Flag>::LONG,
            if $args.flag::<$f, _>().get() { vec![String::new()] } else { Vec::new() },
        )
    };
    ($args:ident, value $f:ty) => {
        (<$f as Flag>::LONG, one($args.flag::<$f, _>()))
    };
    ($args:ident, choice $f:ty) => {
        (<$f as Flag>::LONG, shown($args.flag::<$f, _>()))
    };
    ($args:ident, many $f:ty) => {
        (
            <$f as Flag>::LONG,
            $args
                .flag::<$f, _>()
                .iter()
                .map(|v| v.to_string())
                .collect(),
        )
    };
    ($args:ident, choices $f:ty) => {
        (
            <$f as Flag>::LONG,
            $args
                .flag::<$f, _>()
                .iter()
                .map(|v| format!("{v:?}"))
                .collect(),
        )
    };
    ($args:ident, word $o:ty) => {
        (<$o as Operand>::NAME, one($args.operand::<$o, _>()))
    };
    ($args:ident, words $o:ty) => {
        (
            <$o as Operand>::NAME,
            $args
                .operand::<$o, _>()
                .iter()
                .map(|v| v.to_string())
                .collect(),
        )
    };
    ($args:ident, handed $o:ty) => {
        (
            <$o as Operand>::NAME,
            $args
                .operand::<$o, _>()
                .iter()
                .map(|v| v.to_string())
                .collect(),
        )
    };
}

/// What the root's flags gave, read from above by the bound command `$args`.
macro_rules! above {
    ($args:ident) => {
        Globals::from_held(
            $args.above::<Config, _>(),
            $args.above::<Dir, _>(),
            $args.above::<Output, _>(),
            $args.above::<Verbose, _>(),
        )
    };
}

/// A command under the trail that reaches it, and what of it to record.
macro_rules! records {
    ($command:ty, [$($path:ty),+], $ran:literal $(, $kind:ident $item:ty)*) => {
        impl Runs<$command, set![$($path),+]> for Recorder {
            fn run<'a>(&mut self, args: Bound<'a, $command, set![$($path),+]>) -> Seen {
                Seen {
                    ran:     $ran,
                    globals: above!(args),
                    held:    vec![$(held!(args, $kind $item)),*],
                    target:  None,
                    #[cfg(feature = "search")]
                    search:  None,
                }
            }
        }
    };
}

mod commands;
mod releases;

impl Runs<Homma, set![]> for Recorder {
    fn run<'a>(&mut self, args: Bound<'a, Homma, set![]>) -> Seen {
        Seen {
            ran: "",
            globals: Globals::from_held(
                args.flag::<Config, _>(),
                args.flag::<Dir, _>(),
                args.flag::<Output, _>(),
                args.flag::<Verbose, _>(),
            ),
            held: vec![held!(args, switch Version), held!(args, handed ToolWords)],
            target: None,
            #[cfg(feature = "search")]
            search: None,
        }
    }
}

#[cfg(feature = "search")]
impl Runs<search::Search, set![Homma]> for Recorder {
    fn run<'a>(&mut self, args: Bound<'a, search::Search, set![Homma]>) -> Seen {
        Seen {
            ran:     "search",
            globals: above!(args),
            held:    Vec::new(),
            target:  None,
            search:  Some(search_args!(args)),
        }
    }
}
