//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma` CLI entry point.
//!
//! Reads the arguments through kolli, which runs the command they name on [`cmd::Engine`]. Errors
//! are printed to stderr and propagate via process exit.

use std::io::Write;
use std::process::ExitCode;

use kolli::{Arguments, EnvError, Outcome, Stop};
use tracing_subscriber::{EnvFilter, fmt};

mod cli;
mod cmd;
mod files;
mod output;
mod panicked;
#[cfg(test)]
mod panicked_tests;
mod screen;

/// The bytes first lent to the arguments; more are lent where they need more.
const LENT: usize = 4096;

fn main() -> ExitCode {
    panicked::install();
    let mut bytes = vec![0u8; LENT];
    if let Outcome::Err(EnvError::Exhausted(short)) = Arguments::from_env(&mut bytes[..]) {
        bytes = vec![0u8; short.wanted];
    }
    let arguments = match Arguments::from_env(&mut bytes[..]) {
        Outcome::Ok(arguments) => arguments,
        Outcome::Err(EnvError::NotText {
            at,
        }) => {
            eprintln!("homma: argument {} is not text", at.host() + 1);
            return ExitCode::from(2);
        },
        Outcome::Err(EnvError::Exhausted(short)) => {
            eprintln!("homma: the arguments need {} bytes", short.wanted);
            return ExitCode::from(2);
        },
    };
    let mut slots = vec![""; arguments.count().host()];
    let line = match arguments.slices(&mut slots[..]) {
        Outcome::Ok(line) => line,
        Outcome::Err(short) => {
            eprintln!("homma: {} arguments were given", short.wanted);
            return ExitCode::from(2);
        },
    };
    match run_line(line) {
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
            // A refusal of the line carries its whole line.
            if e.is::<cmd::unfit::Unfit>() || e.is::<cmd::Alone>() || e.is::<cmd::OneTooMany>() {
                eprintln!("{e}");
            } else {
                eprintln!("error: {e:#}");
            }
            ExitCode::from(2)
        },
    }
}

/// Read `line`, the arguments less the program's name, and run the command it names, or print what
/// the reader stops with.
fn run_line(line: &[&str]) -> anyhow::Result<cmd::Outcome> {
    match kolli::read(line, &mut cmd::Engine::new(init_logging)) {
        Outcome::Ok(ran) => ran,
        Outcome::Err(Stop::Help(help)) => {
            let (config, dir) = cli::values::named();
            let screen =
                screen::usage(&help, config.as_deref(), dir.as_deref(), &std::io::stdout());
            // A reader that closed the pipe has what it wanted of a usage screen.
            let _ = std::io::stdout().write_all(screen.as_bytes());
            Ok(cmd::Outcome::Ok)
        },
        Outcome::Err(Stop::Refused(refusal)) => {
            eprintln!("{}", screen::refused(&refusal));
            Ok(cmd::Outcome::Exit(2))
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
    // A line `help` reads again has its logging started already.
    let _ = fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(filter)
        .with_target(verbosity >= 2)
        .compact()
        .try_init();
}
