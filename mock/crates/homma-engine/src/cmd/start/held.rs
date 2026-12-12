//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma start held`: whether the session's calls are held until its start has passed, answered
//! from the start record, the digest of the binding record, whether the tree's three locks are
//! free, each tried once and let go at once, and the tree the clone's run lock's file names, and
//! nothing else. Silent with exit 0 where they pass, one line and exit 2 where they are held, the
//! line saying which and what repairs it or what is waited for.

use std::path::Path;

use anyhow::Result;
use homma_core::Config;

use super::hand::same;
use super::locks::{Holder, Locks, Probe};
use super::record::{self, Judged, Loaded, Outcome as Step, Record, State};
use crate::cmd::Outcome;

/// Whether the steps a record owes have a process, as the tree's locks and two reads of the record
/// around them answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Steps {
    /// A process runs them, waits to, or a start's own part runs.
    Live,
    /// Steps are owed, the tree's three locks were free and the record did not change while they
    /// were tried: no process will run them.
    Ended,
    /// They wait on the steps of another tree of the clone, named with the step it runs where its
    /// record names one.
    Behind(String),
}

/// What the tree's locks and its record answer at one moment, read in the order a run is handed
/// along: the record, the start lock, the queue lock, the run lock, the record again.
pub(crate) struct Read {
    /// The start lock was held: a start's own part runs, or a prompt binds or releases steps.
    pub(crate) own_part: bool,
    /// The record as read the second time.
    pub(crate) loaded:   Loaded,
    /// Whether the steps it owes have a process.
    pub(crate) steps:    Steps,
    /// A process of the tree's steps is there, running or waiting, which may still have the
    /// repositories no step names to clone and the closing lines to write once no step is owed.
    pub(crate) busy:     bool,
}

/// The record and the locks of `tree` read once. A start or a prompt hands its steps on along the
/// start lock, the queue lock and the run lock, each held until the next is, so locks tried in that
/// order meet a live run at one of them; a record that changed while they were tried was written by
/// a live process.
///
/// # Errors
/// The record cannot be read, or a lock file is there and cannot be locked.
pub(crate) fn read(tree: &Judged) -> Result<Read> {
    let path = tree.record();
    let locks = Locks::of(tree);
    let first = Record::load(&path)?;
    let probe: Probe = locks.probe()?;
    let loaded = Record::load(&path)?;
    let steps = match (&first, &loaded) {
        (Loaded::Record(a), Loaded::Record(b)) if b.unfinished() => {
            if probe.all_free() && a == b {
                Steps::Ended
            } else if !probe.start && b.running_step().is_none() {
                behind(tree, &locks).map_or(Steps::Live, Steps::Behind)
            } else {
                Steps::Live
            }
        },
        _ => Steps::Live,
    };
    Ok(Read {
        own_part: probe.start,
        loaded,
        steps,
        busy: probe.queue || probe.run,
    })
}

/// The tree and the step another tree's process of the steps runs, where the clone's run lock's
/// file names a tree that is not `tree` and the lock is held.
fn behind(tree: &Judged, locks: &Locks) -> Option<String> {
    if !locks.clone_run_held().ok()? {
        return None;
    }
    let holder = Holder::read(&locks.clone_run_path())?;
    if same(&holder.tree, tree.git_dir()) {
        return None;
    }
    let step = Record::read(&record::record_in(&holder.tree))
        .ok()
        .flatten()
        .and_then(|r| r.running_step().map(|s| format!(", at `{}`", s.id)))
        .unwrap_or_default();
    Some(format!("{}{step}", holder.tree.display()))
}

/// The seconds since the RFC 3339 time `began`, none where it does not read.
fn seconds_since(began: Option<&str>) -> Option<i64> {
    let began: jiff::Timestamp = began?.parse().ok()?;
    Some(jiff::Timestamp::now().duration_since(began).as_secs())
}

/// What a record that holds the calls says, one line, or none where they pass. `steps` says
/// whether the steps it owes have a process.
pub(crate) fn line(record: Option<&Record>, steps: &Steps) -> Option<String> {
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
        State::Running => Some(running_line(record, steps)),
        State::Waits => {
            Some(
                "the calls are held: steps wait on a prompt, send one with `homma start prompt \
                 --text`"
                    .to_string(),
            )
        },
    }
}

/// The line of a record that owes steps: the process ended before them, naming the step it was at;
/// a step that runs, with its seconds so far; steps that wait on another tree's; or steps that run.
fn running_line(record: &Record, steps: &Steps) -> String {
    let at = record
        .owed_at()
        .map_or_else(String::new, |s| format!(" at `{}`", s.id));
    match steps {
        Steps::Ended => {
            format!(
                "the calls are held: the process of the steps ended before them{at}; run `homma \
                 start`, which runs them to the end"
            )
        },
        Steps::Behind(tree) => {
            format!(
                "the calls are held: the steps of this tree wait on the steps of the tree {tree}; \
                 wait for them with `homma start wait`"
            )
        },
        Steps::Live => {
            match record.running_step() {
                Some(step) => {
                    let so_far = seconds_since(step.began.as_deref())
                        .map_or_else(String::new, |s| format!(", {s} s so far"));
                    format!(
                        "the calls are held: the step `{}` runs{so_far}; wait for it with `homma \
                         start wait`",
                        step.id
                    )
                },
                None => STEPS_RUN.to_string(),
            }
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
fn bound_again(record: &Record, root: &Path) -> Option<String> {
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

/// The line of steps that have a process and no step running.
const STEPS_RUN: &str =
    "the calls are held: the steps of the start run, wait for them with `homma start wait`";

/// The line of a start's own part that runs in the tree, or a prompt that binds or releases steps.
pub(crate) const OWN_PART: &str =
    "the calls are held: a start's own part runs in this tree; wait for it with `homma start wait`";

/// `homma start held`.
///
/// # Errors
/// The record cannot be read.
pub fn held(cfg: &Config, dir: Option<&Path>) -> Result<Outcome> {
    // A tree that is not the clone's has no start to wait for and no repair to name: nothing is held.
    // Where git cannot say which tree this is, no start can have passed in it, so the calls are held
    // with the cause.
    let tree = match record::judged(cfg, dir) {
        Ok(Some(tree)) => tree,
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
    let read = read(&tree)?;
    let line = if read.own_part {
        Some(OWN_PART.to_string())
    } else {
        match &read.loaded {
            Loaded::Missing => line(None, &read.steps),
            Loaded::Unreadable(why) => Some(unreadable(why)),
            Loaded::Record(record) => {
                line(Some(record), &read.steps)
                    .or_else(|| read.busy.then(|| STEPS_RUN.to_string()))
                    .or_else(|| bound_again(record, &cfg.workspace.path))
            },
        }
    };
    Ok(match line {
        None => Outcome::Ok,
        Some(line) => {
            println!("{line}");
            Outcome::Exit(2)
        },
    })
}
