//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A call taken up by the next: `more`, and `sample`, the verb the frame is shown on.

use anyhow::Result;
use homma_core::Config;
use kolli::{Bound, Runs, set};

use super::{given, tools_root, value};
use crate::cli::{self, Homma, OutputFormat};
use crate::cmd::more::{self, Cut};
use crate::cmd::{Engine, Globals, Outcome, config_path, load_config};

/// The manifest the line names, where there is one: each verb that answers through the frame and
/// needs no workspace reads its tables of it and runs without.
pub(super) fn manifest(globals: &Globals) -> Result<Option<Config>> {
    if config_path(globals).exists() {
        load_config(globals).map(Some)
    } else {
        Ok(None)
    }
}

impl Runs<cli::more::More, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::more::More, set![Homma]>) -> Result<Outcome> {
        let g = globals!(self, args);
        let n = given(args.operand::<cli::more::Kept, _>(), "n")?;
        let whole = **args.flag::<cli::more::All, _>() || matches!(g.output, OutputFormat::Json);
        let cut = if whole { Cut::Never } else { Cut::AtTheCap };
        let cfg = manifest(&g)?;
        more::run(&tools_root(&g), cfg.as_ref(), n, cut)
    }
}

impl Runs<cli::sample::Sample, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::sample::Sample, set![Homma]>) -> Result<Outcome> {
        let g = globals!(self, args);
        let lines = value(args.flag::<cli::sample::Lines, _>()).unwrap_or(1);
        let choices = value(args.flag::<cli::sample::Choices, _>()).unwrap_or(0);
        let cut = if matches!(g.output, OutputFormat::Json) { Cut::Never } else { Cut::AtTheCap };
        let cfg = manifest(&g)?;
        more::sample(&tools_root(&g), cfg.as_ref(), lines, choices, cut)
    }
}
