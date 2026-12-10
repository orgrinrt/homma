//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma start wait`: blocks until the steps of the start end, or until they wait on a prompt,
//! and prints how they ended. Exit 0 where every step passed, 1 where a step failed, 2 where the
//! start stopped or was refused, 3 where steps wait on a prompt.

use std::time::Duration;

use anyhow::Result;
use homma_core::Config;

use super::held;
use super::record::{self, Loaded, Outcome as Step, Record, State};
use crate::cmd::Outcome;

/// How often the record is read while the steps run.
const POLL: Duration = Duration::from_millis(50);

/// `homma start wait`.
///
/// # Errors
/// The record cannot be read.
pub fn wait(cfg: &Config) -> Result<Outcome> {
    let Some(path) = record::path(&cfg.workspace.path)? else {
        return Ok(Outcome::Ok);
    };
    let record = loop {
        match Record::load(&path)? {
            Loaded::Record(r) if r.running => std::thread::sleep(POLL),
            Loaded::Record(r) => break Some(r),
            Loaded::Missing => break None,
            Loaded::Unreadable(why) => {
                println!("{}", held::unreadable(&why));
                return Ok(Outcome::Exit(2));
            },
        }
    };
    let Some(record) = record else {
        println!("no start ran, so there is nothing to wait for: run `homma start`");
        return Ok(Outcome::Exit(2));
    };
    let state = record.state();
    for step in &record.steps {
        match step.outcome {
            Step::Failed | Step::Stopped => {
                let what =
                    if step.outcome == Step::Failed { "failed" } else { "stopped the start" };
                println!("the step `{}` {what}", step.id);
                for line in &step.kept {
                    println!("{line}");
                }
            },
            Step::NotRun => {
                for line in &step.kept {
                    println!("{line}");
                }
            },
            _ => {},
        }
    }
    // The repositories that could not be had, one line each, and the closing lines of the start.
    for uncloned in &record.uncloned {
        println!("{}", uncloned.line);
    }
    for line in &record.closing {
        println!("{line}");
    }
    // The mark of a run is cleared and a step is still pending or running: the start ended before
    // its steps, which no process of the steps is left to run.
    if state == State::Running {
        println!(
            "the start ended while steps of it were still pending or running, so they were not \
             run: run `homma start` again"
        );
        return Ok(Outcome::Exit(2));
    }
    // A step that failed or was not run has been said by its lines above.
    if !matches!(state, State::Failed(..)) {
        if let Some(line) = held::line(Some(&record)) {
            println!("{line}");
        }
    }
    Ok(match state {
        State::Refused(_) | State::Stopped(_) | State::Running => Outcome::Exit(2),
        State::Failed(..) => Outcome::Exit(1),
        State::Waits => Outcome::Exit(3),
        State::Passed => Outcome::Ok,
    })
}
