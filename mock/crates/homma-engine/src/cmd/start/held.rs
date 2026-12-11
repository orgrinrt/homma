//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma start held`: whether the session's calls are held until its start has passed, answered
//! from the start record alone. Silent with exit 0 where they pass, one line and exit 2 where
//! they are held, the line saying which and what repairs it or what is waited for.

use anyhow::Result;
use homma_core::Config;

use super::record::{self, Loaded, Outcome as Step, Record, State};
use crate::cmd::Outcome;

/// What a record that holds the calls says, one line, or none where they pass.
pub(crate) fn line(record: Option<&Record>) -> Option<String> {
    let Some(record) = record else {
        return Some("the calls are held: no start ran, so run `homma start`".to_string());
    };
    let repair = "fix what it says and run `homma start` again";
    match record.state() {
        State::Passed => None,
        State::Refused(place) => {
            // A refusal at the surface is lifted by any start whose part 3 passes, so its line
            // names `homma start` in this tree.
            let (at, repair) = match place {
                record::Refused::Config => ("config", repair),
                record::Refused::Payload => ("payload", repair),
                record::Refused::Bind => ("bind", repair),
                record::Refused::Surface => {
                    return Some(surface_line(&record.causes));
                },
            };
            Some(format!(
                "the calls are held: the start was refused at the {at}, {repair}"
            ))
        },
        State::Stopped(stopped) => {
            Some(format!(
                "the calls are held: the start stopped{}: {}; {repair}",
                stopped
                    .step
                    .as_ref()
                    .map_or(String::new(), |s| format!(" at `{s}`")),
                stopped.line
            ))
        },
        State::Failed(id, outcome) => {
            let what = if outcome == Step::NotRun { "was not run" } else { "failed" };
            Some(format!(
                "the calls are held: the step `{id}` {what}, {repair}"
            ))
        },
        State::Running => {
            Some(
                "the calls are held: the steps of the start run, wait for them with `homma start \
                 wait`"
                    .to_string(),
            )
        },
        State::Waits => {
            Some(
                "the calls are held: steps wait on a prompt, send one with `homma start prompt \
                 --text`"
                    .to_string(),
            )
        },
    }
}

/// The line of a start refused at the surface: its first cause in the order of part 3, which names
/// the row, the path or the template, that `homma start` run in the tree after the repair runs part
/// 3 again, and that `homma start show` lists any other cause.
fn surface_line(causes: &[String]) -> String {
    let first = causes
        .first()
        .map_or("the surface was refused", String::as_str);
    format!(
        "the calls are held: the start was refused at the surface: {first}; repair it and run \
         `homma start` in this tree, which runs part 3 again; `homma start show` lists any other \
         cause"
    )
}

/// The line saying the clone was bound again from another tree since the start of `record`, where
/// the binding record's bytes are no longer the ones the record names the digest of.
fn bound_again(record: &Record, root: &std::path::Path) -> Option<String> {
    // A binding record that is there and cannot be read holds the calls, whatever the reason.
    let now = match record::binding_digest(root) {
        Ok(now) => now,
        Err(why) => {
            return Some(format!(
                "the calls are held: the binding record does not read ({why:#}), so run `homma \
                 start`"
            ));
        },
    };
    if now == record.binding {
        return None;
    }
    // A start record that names no binding is told from a clone bound again from another tree: it
    // is the record of a session with no binding, or one written before records named the binding,
    // and the clone has a binding record now that it does not name.
    Some(if record.binding.is_none() {
        "the calls are held: the clone has a binding record this tree's start record does not name, \
         so run `homma start`"
            .to_string()
    } else {
        "the calls are held: the clone was bound again from another tree since this tree's start, \
         so run `homma start`"
            .to_string()
    })
}

/// The line of a record that does not read, which holds the calls as a missing one does.
pub(crate) fn unreadable(why: &str) -> String {
    format!(
        "the calls are held: the start record does not read ({why}), so run `homma start` again"
    )
}

/// `homma start held`.
///
/// # Errors
/// The record cannot be read.
pub fn held(cfg: &Config) -> Result<Outcome> {
    // A tree that is not the clone's has no start to wait for and no repair to name: nothing is held.
    // Where git cannot say which tree this is, no start can have passed in it, so the calls are held
    // with the cause.
    let path = match record::path(&cfg.workspace.path) {
        Ok(Some(path)) => path,
        Ok(None) => return Ok(Outcome::Ok),
        Err(why) => {
            // The host sets the variable, so a start mends nothing of a directory it names that is
            // none; the line names what is waited for instead.
            if let Some(none) = why.downcast_ref::<record::NoProjectDirectory>() {
                println!(
                    "the calls are held: {none}; they are held until the host names a directory \
                     there is"
                );
            } else {
                println!(
                    "the calls are held: {}; repair it and run `homma start`",
                    super::one_line(&why)
                );
            }
            return Ok(Outcome::Exit(2));
        },
    };
    let line = match Record::load(&path)? {
        Loaded::Missing => line(None),
        Loaded::Unreadable(why) => Some(unreadable(&why)),
        Loaded::Record(record) => {
            line(Some(&record)).or_else(|| bound_again(&record, &cfg.workspace.path))
        },
    };
    Ok(match line {
        None => Outcome::Ok,
        Some(line) => {
            println!("{line}");
            Outcome::Exit(2)
        },
    })
}
