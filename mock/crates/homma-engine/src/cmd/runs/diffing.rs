//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `diff`.

use anyhow::{Context, Result};
use homma_core::change::Of;
use kolli::{Bound, Runs, set};

use super::more::manifest;
use super::{tools_root, value, word};
use crate::cli::{self, Homma, OutputFormat};
use crate::cmd::diff::{self, Asked, Form};
use crate::cmd::unfit::at_most_one;
use crate::cmd::{Engine, Outcome};

impl Runs<cli::diff::Diff, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::diff::Diff, set![Homma]>) -> Result<Outcome> {
        let g = globals!(self, args);
        let range = value(args.flag::<cli::diff::Range, _>());
        let commit = word(args.flag::<cli::diff::Commit, _>());
        at_most_one((range.is_some(), "--range"), (commit.is_some(), "--commit"))?;
        let of = match (range, commit) {
            (Some(range), _) => Of::Range(range),
            (_, Some(commit)) => Of::Commit(commit),
            (None, None) => Of::Tree,
        };

        let hunks: Vec<_> = args.flag::<cli::diff::Hunk, _>().iter().copied().collect();
        let whole = args.flag::<cli::diff::Whole, _>().get();
        let gist = args.flag::<cli::diff::Abstract, _>().get();
        let given = [(!hunks.is_empty(), "--hunk"), (whole, "--whole"), (gist, "--abstract")];
        for (a, b) in [(0, 1), (0, 2), (1, 2)] {
            at_most_one(given[a], given[b])?;
        }
        let form = match (hunks.is_empty(), whole, gist) {
            (false, ..) => Form::Hunks(hunks),
            (_, true, _) => Form::Whole,
            (.., true) => Form::Abstract,
            _ => Form::Fitting,
        };

        let paths: Vec<&str> = args
            .operand::<cli::diff::Paths, _>()
            .iter()
            .copied()
            .collect();
        let asked = Asked {
            of,
            form,
            paths: &paths,
        };
        let here = std::env::current_dir().context("reading the working directory")?;
        let json = matches!(g.output, OutputFormat::Json);
        diff::run(&here, &tools_root(&g), manifest(&g)?.as_ref(), &asked, json)
    }
}
