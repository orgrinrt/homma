//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma start wait`: blocks until the steps of the start end, or until they wait on a prompt,
//! and prints how they ended. Exit 0 where every step passed, 1 where a step failed, 2 where the
//! start stopped, was refused, or the process of its steps ended before them, 3 where steps wait
//! on a prompt. Whether steps still have a process it reads from the tree's three locks as `held`
//! does, and from nothing else, so a process of the steps that was killed leaves no `wait` waiting.
//! Whether the calls pass it takes from `held`'s one function, `held::answer`, and keeps no verdict
//! of its own: the record's state says only which exit a held answer takes.

use std::path::Path;
use std::time::Duration;

use anyhow::Result;
use homma_core::Config;

use super::held::{self, Steps};
use super::record::{self, Loaded, Outcome as Step, State};
use crate::cmd::Outcome;

/// How often the record and the locks are read while the steps run.
const POLL: Duration = Duration::from_millis(50);

/// `homma start wait`.
///
/// # Errors
/// The record cannot be read.
pub fn wait(cfg: &Config, dir: Option<&Path>) -> Result<Outcome> {
    // A tree git cannot say holds the calls with `held`'s own line for it, so the two do not part.
    let tree = match record::judged(cfg, dir) {
        Ok(Some(tree)) => tree,
        Ok(None) => return Ok(Outcome::Ok),
        Err(why) => {
            println!("{}", held::unjudged(&why).line);
            return Ok(Outcome::Exit(2));
        },
    };
    // A wait from inside the steps of its own tree would wait on itself.
    if let Some(refused) = super::inside::refused(&tree) {
        return Ok(refused);
    }
    let root = held::Root::of(&tree);
    let record = loop {
        let read = held::read(&tree)?;
        match read.loaded {
            // A start's own part runs, which writes the steps it will hand on.
            _ if read.own_part => std::thread::sleep(POLL),
            // The process of the steps ended before them: the one function says so, and where a
            // start came meanwhile and its answer changed, the record is read again.
            Loaded::Record(r) if r.unfinished() && read.steps == Steps::Ended => {
                if let Some(said) = held::answer(cfg, &tree)? {
                    println!("{}", said.line);
                    return Ok(Outcome::Exit(2));
                }
                std::thread::sleep(POLL);
            },
            // Steps owed have a process, or a process of the steps still has the repositories no
            // step names to clone and the closing lines to write.
            Loaded::Record(r) if r.unfinished() || read.busy => std::thread::sleep(POLL),
            Loaded::Record(r) => break Some(*r),
            Loaded::Missing => break None,
            Loaded::Unreadable(why) => {
                println!("{}", held::unreadable(&why, &root).line);
                return Ok(Outcome::Exit(2));
            },
        }
    };
    let Some(record) = record else {
        println!("no start ran, so there is nothing to wait for: run `homma start`");
        return Ok(Outcome::Exit(2));
    };
    let state = record.state();
    // A removal that failed or that the run refused, with what its child said, before the steps.
    for removal in record.removals.iter().filter(|r| r.outcome == Step::Failed) {
        println!("the removal `{}` failed", removal.id);
        for line in &removal.lines {
            println!("{line}");
        }
    }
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
            Step::Reported => println!("{}", super::reported::line(step)),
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
    // Whether the calls pass is the one function's answer, which also sees a bind of the clone from
    // another tree since; the record's state only says which exit a held answer takes.
    let Some(said) = held::answer(cfg, &tree)? else {
        return Ok(Outcome::Ok);
    };
    // A removal or a step that failed or was not run has been said by its lines above.
    let failed = held::line(Some(&record), &Steps::Live, &root).filter(|own| {
        matches!(state, State::Failed(..) | State::RemovalFailed(_)) && own.line == said.line
    });
    if failed.is_none() {
        println!("{}", said.line);
    }
    Ok(match state {
        State::Failed(..) | State::RemovalFailed(_) => Outcome::Exit(1),
        State::Waits => Outcome::Exit(3),
        State::Refused(_) | State::Stopped(_) | State::Running | State::Passed => Outcome::Exit(2),
    })
}
