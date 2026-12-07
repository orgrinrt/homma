//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma` CLI entry point.
//!
//! Parses args, initialises logging, dispatches to a command body under
//! [`cmd`]. Errors are printed to stderr and propagate via process exit.

use std::process::ExitCode;

use tracing_subscriber::{EnvFilter, fmt};

use crate::cmd::tools::groups::{Parsed, parse};

mod cli;
mod cmd;
mod files;
mod output;
mod panicked;
#[cfg(test)]
mod panicked_tests;

fn main() -> ExitCode {
    panicked::install();
    let outcome = match parse() {
        Parsed::Cli(cli) => {
            init_logging(cli.verbosity);
            cmd::run(*cli)
        },
        Parsed::Handed(h) => {
            init_logging(h.verbosity);
            cmd::tools::run_handed(h)
        },
    };
    match outcome {
        Ok(cmd::Outcome::Ok) => ExitCode::SUCCESS,
        Ok(cmd::Outcome::ReportedFailure) => ExitCode::FAILURE,
        Ok(cmd::Outcome::Exit(n)) => ExitCode::from(n),
        // `2`, not `FAILURE`, and the distinction is the whole contract a
        // caller has with this binary: `1` is a command that ran and reported,
        // `2` is one that could not run. Both were `1` while the commit gate
        // read the code to decide what to tell somebody, so an unparseable
        // workspace manifest arrived looking exactly like a repository owing a
        // config, and the advice that followed was to run a command that fails
        // on the same manifest.
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::from(2)
        },
    }
}

/// Configure `tracing` from the verbosity count.
///
/// `RUST_LOG` overrides when set, so users wanting per-module filters
/// (`RUST_LOG=homma=trace,gix=info`) keep that knob. Otherwise the count
/// flag picks a level: `0` → warn, `1` → info, `2` → debug, `3+` → trace.
fn init_logging(verbosity: u8) {
    let default_level = match verbosity {
        0 => "warn",
        1 => "info",
        2 => "debug",
        _ => "trace",
    };
    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default_level));
    fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(filter)
        .with_target(verbosity >= 2)
        .compact()
        .init();
}
