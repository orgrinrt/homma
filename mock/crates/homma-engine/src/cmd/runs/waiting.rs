//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `wait`.

use std::path::Path;

use anyhow::Result;
use kolli::{Bound, Runs, set};

use super::more::manifest;
use super::{tools_root, value, word};
use crate::cli::{self, Homma, OutputFormat};
use crate::cmd::unfit::{at_most_one, one_of, only_with};
use crate::cmd::wait::{self, Awaited, Sought};
use crate::cmd::{Engine, Outcome};

impl Runs<cli::wait::Wait, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::wait::Wait, set![Homma]>) -> Result<Outcome> {
        let g = globals!(self, args);
        let lock = word(args.flag::<cli::wait::Lock, _>());
        let pid = value(args.flag::<cli::wait::Pid, _>());
        let file = word(args.flag::<cli::wait::File, _>());
        let gone = args.flag::<cli::wait::Gone, _>().get();
        let given =
            [(lock.is_some(), "--lock"), (pid.is_some(), "--pid"), (file.is_some(), "--file")];
        for (a, b) in [(0, 1), (0, 2), (1, 2)] {
            at_most_one(given[a], given[b])?;
        }
        only_with((gone, "--gone"), given[2])?;
        one_of(&given)?;
        let on = match (lock, pid, file) {
            (Some(lock), ..) => Awaited::At(Sought::Free, Path::new(lock)),
            (_, Some(pid), _) => Awaited::Process(pid),
            (.., file) if gone => Awaited::At(Sought::Gone, Path::new(file.unwrap_or_default())),
            (.., file) => Awaited::At(Sought::There, Path::new(file.unwrap_or_default())),
        };
        let limit = value(args.flag::<cli::wait::Limit, _>());
        let json = matches!(g.output, OutputFormat::Json);
        wait::run(&tools_root(&g), manifest(&g)?.as_ref(), on, limit, json)
    }
}
