//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma engine`: the engine a repository's manifest pins.
//!
//! `pin` moves the exact pin to a release and copies the release's rows from its tag into the
//! manifest, in one write; the work is `homma_core::engine_pin`'s. What it says is one line: the
//! move on standard output, and each refusal and each row it names on standard error, a refusal
//! with the exit status of a command that ran and reported.

use anyhow::Result;

use super::Outcome;
use crate::cli::{Cli, EngineOp};

/// Run the `engine` subcommand.
pub fn run(cli: &Cli, op: &EngineOp) -> Result<Outcome> {
    match op {
        EngineOp::Pin {
            release,
        } => pin(cli, release.as_deref()),
    }
}

/// Move the manifest's pin to `release`.
#[cfg(unix)]
fn pin(cli: &Cli, release: Option<&str>) -> Result<Outcome> {
    use homma_core::engine_pin::{self, Asked, ENGINE_URL};

    let manifest = super::config_path(cli);
    let url = std::env::var(ENGINE_URL).ok();
    let scratch = std::env::temp_dir();
    match engine_pin::run(&Asked {
        manifest: &manifest,
        release,
        url: url.as_deref(),
        scratch: &scratch,
    }) {
        Ok(moved) => {
            for note in &moved.notes {
                eprintln!("{note}");
            }
            if let Some(line) = moved.said {
                println!("{line}");
            }
            Ok(Outcome::Ok)
        },
        Err(refusal) => {
            eprintln!("{refusal}");
            Ok(Outcome::ReportedFailure)
        },
    }
}

/// The launcher library does not build for this target, so no pin is read or moved.
#[cfg(not(unix))]
fn pin(_cli: &Cli, _release: Option<&str>) -> Result<Outcome> {
    eprintln!(
        "homma engine pin: the launcher library is not built for this target, so a pin is not \
         read or moved here"
    );
    Ok(Outcome::ReportedFailure)
}
