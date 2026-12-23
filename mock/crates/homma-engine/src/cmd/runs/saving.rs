//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The two verbs that write in the repository they are called in: `save` and `replace`.

use anyhow::{Context, Result};
use homma_core::save::Asked;
use kolli::{Bound, Runs, set};

use super::more::manifest;
use super::{given, tools_root, value, word};
use crate::cli::{self, Homma, OutputFormat};
use crate::cmd::unfit::{Unfit, all_or_none, one_of};
use crate::cmd::{Engine, Outcome, replace, save};

impl Runs<cli::save::Save, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::save::Save, set![Homma]>) -> Result<Outcome> {
        let g = globals!(self, args);
        let message = word(args.flag::<cli::save::Message, _>());
        let paths = args.operand::<cli::save::Paths, _>();
        let paths: Vec<&str> = paths.iter().copied().collect();
        all_or_none(&[(message.is_some(), "--message"), (!paths.is_empty(), "<path>")])?;
        let asked = message.map(|message| {
            Asked {
                paths: &paths,
                message,
            }
        });
        let here = std::env::current_dir().context("reading the working directory")?;
        let json = matches!(g.output, OutputFormat::Json);
        save::run(&here, &tools_root(&g), manifest(&g)?.as_ref(), asked, json)
    }
}

impl Runs<cli::replace::Replace, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::replace::Replace, set![Homma]>) -> Result<Outcome> {
        let g = globals!(self, args);
        let from = given(args.flag::<cli::replace::FromText, _>(), "from")?;
        let to = given(args.flag::<cli::replace::ToText, _>(), "to")?;
        if from == to {
            return Err(Unfit::Same("--from", "--to").into());
        }
        let paths = args.operand::<cli::replace::Paths, _>();
        let paths: Vec<&str> = paths.iter().copied().collect();
        one_of(&[(!paths.is_empty(), "<path>")])?;
        let asked = replace::Asked {
            from,
            to,
            write: value(args.flag::<cli::replace::Write, _>()),
            paths: &paths,
        };
        let here = std::env::current_dir().context("reading the working directory")?;
        let json = matches!(g.output, OutputFormat::Json);
        replace::run(&here, &tools_root(&g), manifest(&g)?.as_ref(), &asked, json)
    }
}
