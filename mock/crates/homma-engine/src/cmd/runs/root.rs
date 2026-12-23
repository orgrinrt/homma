//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma` with no built-in command: a promoted tool, `--version`, or its screen.

use anyhow::Result;
use kolli::{Bound, Runs, set};

use super::{Alone, os, tools_root};
use crate::cli::{Config, Dir, Homma, Output, ToolWords, VERSION, Verbose, Version};
use crate::cmd::tools::{self, Asked};
use crate::cmd::{Engine, Outcome};

impl Runs<Homma, set![]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, Homma, set![]>) -> Result<Outcome> {
        let globals = self.globals(
            args.flag::<Config, _>(),
            args.flag::<Dir, _>(),
            args.flag::<Output, _>(),
            args.flag::<Verbose, _>(),
        );
        let version = args.flag::<Version, _>().get();
        match args.operand::<ToolWords, _>().split_first() {
            // `--version` is the root's alone, and a tool's word is a command named after it.
            Some(_) if version => Err(Alone("version").into()),
            Some((name, rest)) => {
                tools::run_tool(&tools_root(&globals), name, &os(rest), Asked::AsSubcommand)
            },
            None if version => {
                println!("homma {VERSION}");
                Ok(Outcome::Ok)
            },
            None => crate::screen::bare(&[], &globals),
        }
    }
}
