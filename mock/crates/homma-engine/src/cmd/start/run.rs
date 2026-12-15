//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The steps of a start, run one at a time in the order they are given, in a process of their
//! own that no limit on a hook or a tool call ends. A step is a program run from the content
//! repository's root with the session's environment, in a process group of its own, its output
//! going as it comes to a file of the step's own beside the record: it passes on exit 0 and prints
//! nothing, stops the start on exit 2, and fails on any other exit with its last lines kept in the
//! record. A step that waits on one that holds no pass in the record is named and not run.

use std::collections::BTreeSet;
use std::fs::File;
use std::io::Write as _;
use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result};
use homma_core::Config;

use super::ended::{self, Marked};
use super::locks::{Holder, Locks};
use super::record::{self, Outcome as Became, Record, Step, Stopped};
use super::repos::Needs;
use super::{filing, passed, programs};
use crate::cmd::{Outcome, seat};

/// The line naming why the step `id` is not run, where a step it waits on holds no pass in `rec`.
fn unmet(rec: &Record, id: &str, after: &[String]) -> Option<String> {
    let waits = after
        .iter()
        .find(|dep| !matches!(rec.outcome(dep), Some(Became::Passed | Became::Reported)))?;
    let why = match rec.outcome(waits) {
        Some(Became::Failed | Became::Stopped) => "which failed",
        Some(Became::NotRun) => "which was not run",
        _ => "which holds no pass in the record",
    };
    Some(format!(
        "the step `{id}` is not run: it waits on `{waits}`, {why}"
    ))
}

/// What the bound seat gives the process of the steps, read from the binding record as a run
/// begins: the plan, whether the seat asks a prompt for a field, the repositories it needs and
/// the ones a step names.
struct Seat {
    plan:  Vec<seat::RecordedStep>,
    asks:  bool,
    needs: Needs,
    named: BTreeSet<String>,
}

impl Seat {
    /// The seat the binding record at the root holds now, none bound giving an empty plan.
    fn read(cfg: &Config, manifest: &Path) -> Result<Self> {
        let bound = seat::bound_record(&cfg.workspace.path)?;
        let empty = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), false);
        let (plan, reads, pushes, rows, asks) = bound.map_or(empty, |b| {
            let asks = !b.composed.prompt_fields.is_empty();
            let c = b.composed;
            (c.plan, c.reads, c.pushes, c.repository_rows, asks)
        });
        let named = plan.iter().flat_map(|s| s.clones()).collect();
        Ok(Self {
            needs: Needs::of(cfg, manifest, &reads, &pushes, &rows),
            plan,
            asks,
            named,
        })
    }
}

/// The first step `rec` holds pending in the order of `plan`, then any pending step the plan does
/// not hold, which is named and not run; a step a run that ended left is neither.
fn next(rec: &Record, plan: &[seat::RecordedStep]) -> Option<String> {
    plan.iter()
        .map(|s| s.id.as_str())
        .find(|id| rec.takes(id))
        .or_else(|| rec.next_to_run().map(|s| s.id.as_str()))
        .map(str::to_string)
}

/// The process of the steps: a session and a group of its own, the tree's run lock taken before the
/// queue lock handed to it as `queue` goes, then the clone's run lock, the tree written into that
/// lock's file; then each next step taken from the record before it runs, so steps a start or a
/// prompt wrote while this ran are run here; and, once none is pending and none waits on a prompt,
/// the repositories no step names had and the two closing lines written.
///
/// # Errors
/// The record, a lock or a file of the run cannot be read or written.
pub fn run(
    cfg: &Config,
    manifest: &Path,
    dir: Option<&Path>,
    queue: Option<i32>,
) -> Result<Outcome> {
    // A session of its own, so no program a step runs has a controlling terminal; it fails where
    // this process already leads a group, as one a person started from a shell does.
    #[cfg(unix)]
    let _ = rustix::process::setsid();
    #[cfg(unix)]
    let handed = queue.and_then(super::locks::received);
    #[cfg(not(unix))]
    let _ = queue;
    let Some(tree) = record::judged(cfg, dir)? else {
        return Ok(Outcome::Ok);
    };
    let path = tree.record();
    let locks = Locks::of(&tree);
    let _run = locks.run()?;
    // Holding the tree's run lock, this process no longer waits in the queue.
    #[cfg(unix)]
    drop(handed);
    let clone = locks.clone_run()?;
    // Before its first step: a group a run that ended left, which the file still names, is ended
    // or left, and what was found is said in this tree's record.
    if let Some(line) = ended::taken_over(&locks.clone_run_path()) {
        Record::update(&path, |rec| rec.ended_runs.push(line))?;
    }
    // The file names the tree alone: no group of a step is written into it yet.
    Holder {
        tree:  locks.git_dir().to_path_buf(),
        group: None,
    }
    .write(clone.file())?;
    let marked = Marked {
        file: clone.file(),
        tree: locks.git_dir(),
    };
    let mut seat = Seat::read(cfg, manifest)?;
    let mut count = None;
    loop {
        let rec = Record::read(&path)?.unwrap_or_default();
        // A start that bound since the last step began the record afresh, perhaps for another seat.
        if count.is_some_and(|c| c != rec.run) {
            seat = Seat::read(cfg, manifest)?;
        }
        count = Some(rec.run);
        // The removals run before the first step of the plan's first part, in the order of their
        // ids.
        if let Some(id) = rec.next_removal().map(|r| r.id.clone()) {
            super::removal::run_one(cfg, &path, &marked, &id, rec.run)?;
            continue;
        }
        // Then the listing of what is found under the roots, one more child.
        if rec.listing_pending() {
            super::found::run_listing(cfg, &path, &marked, rec.run)?;
            continue;
        }
        if let Some(id) = next(&rec, &seat.plan) {
            run_one(cfg, &path, &marked, &mut seat, &id, rec.run)?;
            continue;
        }
        // A prompt accepted while the steps ran releases the second part to this process.
        if !Record::update(&path, Record::release)?.is_empty() {
            continue;
        }
        // The steps are over where none waits on a prompt, and in a seat that asks for a field
        // where one has been accepted: what no step names is had last, and the lines closing the
        // start are written. A start that stopped has no more to run.
        let rec = Record::read(&path)?.unwrap_or_default();
        if rec.next_to_run().is_some() {
            continue;
        }
        let stopped = rec.stopped.is_some();
        if stopped || (!rec.waits() && (!seat.asks || rec.accepted)) {
            finish(&path, &mut seat.needs, &seat.named, stopped)?;
        }
        hand_on(cfg, &tree, &path)?;
        return Ok(Outcome::Ok);
    }
}

/// The steps the record holds failed handed on as the kinds of their failures, once the last step of
/// the run has ended, and the lines it has to say, which this process has no session to print, added
/// to the closing lines `wait` prints. A hander that fails to read or write its files says so in the
/// same place and the run ends as it would.
fn hand_on(cfg: &Config, tree: &record::Judged, path: &Path) -> Result<()> {
    let said = filing::of_steps(cfg, tree)
        .unwrap_or_else(|e| vec![format!("the failures could not be handed on: {e:#}")]);
    if said.is_empty() {
        return Ok(());
    }
    Record::update(path, |rec| rec.closing.extend(said))
}

/// The repositories no step names had, unless the start stopped, and the closing lines, written
/// into the record. A repository that could not be had is written there with its line.
fn finish(path: &Path, needs: &mut Needs, named: &BTreeSet<String>, stopped: bool) -> Result<()> {
    let lacking = if stopped { Vec::new() } else { needs.rest(named) };
    let closing = needs.closing();
    Record::update(path, |rec| {
        for (id, line) in lacking {
            rec.uncloned_add(&id, line);
        }
        rec.closing = closing;
    })
}

/// `step` settled in the record at `path`, only where its run count is still `run`: a step taken
/// under a run a start that bound has since begun afresh leaves no outcome in the new record, which
/// holds it pending and runs it again. Whether it was written.
fn settled(path: &Path, run: u64, step: Step, stop: Option<Stopped>) -> Result<bool> {
    Record::update(path, |rec| {
        if rec.run != run {
            return false;
        }
        if let Some(stop) = stop {
            rec.stopped = Some(stop);
        }
        rec.settle(step);
        true
    })
}

/// The step `id` of the seat's plan run, or named and not run, under the run count `run`, and what
/// came of it written into the record where the count is still that.
fn run_one(
    cfg: &Config,
    path: &Path,
    marked: &Marked<'_>,
    seat: &mut Seat,
    id: &String,
    run: u64,
) -> Result<()> {
    let root = &cfg.workspace.path;
    let not_run = |line: String| {
        Step {
            kept: vec![line],
            ..Step::of(id, Became::NotRun)
        }
    };
    let Some(step) = seat.plan.iter().find(|p| &p.id == id) else {
        // The binding record was bound again after the start wrote its steps: the step is named
        // and has no row to run, so it is settled and owes nothing more.
        let line =
            format!("the step `{id}` is not run: it is not in the plan of the binding record");
        return settled(path, run, not_run(line), None).map(drop);
    };
    // A step that exited 2 stopped the start: no step after it runs, in this process or a later.
    let rec = Record::read(path)?.unwrap_or_default();
    let line = match rec.stopped.as_ref().and_then(|s| s.step.as_ref()) {
        Some(at) => {
            Some(format!(
                "the step `{id}` is not run: the start stopped at `{at}`"
            ))
        },
        None => unmet(&rec, id, &step.after),
    };
    if let Some(line) = line {
        return settled(path, run, not_run(line), None).map(drop);
    }
    // The step is marked running, with the time it began, and its file made new, before anything
    // of it runs, the clones it needs among them.
    let begun = Step::begun(id);
    let began = begun.began.clone();
    if !settled(path, run, begun, None)? {
        return Ok(());
    }
    let needs = &mut seat.needs;
    let at = record::step_file(path, id);
    let mut file = File::create(&at).with_context(|| format!("making {}", at.display()))?;
    // The repositories the step names have a clone before it runs, what git says of each in the
    // step's file; each one that cannot be had is one line for the repository, and the step is not
    // run.
    let lacking: Vec<(String, String)> = step
        .clones()
        .into_iter()
        .filter_map(|r| needs.have(&r, &mut file).err().map(|line| (r, line)))
        .collect();
    if !lacking.is_empty() {
        let ids: Vec<&str> = lacking.iter().map(|(r, _)| r.as_str()).collect();
        let kept = format!(
            "the step `{id}` is not run: the repositories it needs have no clone: {}",
            ids.join(", ")
        );
        return Record::update(path, |rec| {
            if rec.run != run {
                return;
            }
            for (repo, line) in lacking {
                rec.uncloned_add(&repo, line);
            }
            rec.settle(Step {
                began,
                kept: vec![kept],
                ..Step::of(id, Became::NotRun)
            });
        });
    }
    // A step with a `within` runs from that repository's clone, which was had above.
    let from = step
        .within
        .as_deref()
        .and_then(|within| needs.directory(within))
        .unwrap_or_else(|| root.clone());
    // A pass the record of checks passed holds, everything it rests on as held: the check is not
    // run, and the step is recorded current and cached.
    let cached = passed::held(marked.tree, step, &from);
    let done = if cached {
        let _ = writeln!(
            &file,
            "# the check of the step `{id}` was not run: the record of checks passed holds its pass"
        );
        programs::Made::cached()
    } else {
        let bound = Duration::from_secs(cfg.start.check_seconds());
        programs::make(&from, marked, step, &file, bound)?
    };
    // Only a pass is kept: a step whose check did not pass is taken out of the record.
    if !cached && !step.inputs.is_empty() && !step.check.is_empty() {
        if done.outcome == Became::Passed {
            passed::keep(marked.tree, step, &from)?;
        } else {
            passed::forget(marked.tree, id)?;
        }
    }
    let kept = match cfg.start.kept_lines {
        Some(n) => done.lines[done.lines.len().saturating_sub(n) ..].to_vec(),
        None => done.lines.clone(),
    };
    // A failure of a step whose row says `report` is recorded reported; an exit 2 of a run stops the
    // start whatever the row says, since it is no failure.
    let outcome = match (done.outcome, step.miss) {
        (Became::Failed, homma_org::seats::StepMiss::Report) => Became::Reported,
        (outcome, _) => outcome,
    };
    let stop = (outcome == Became::Stopped).then(|| {
        Stopped {
            line: done
                .lines
                .iter()
                .rev()
                .find(|l| !l.trim().is_empty())
                .cloned()
                .unwrap_or_else(|| format!("the step `{id}` exited 2")),
            step: Some(id.clone()),
        }
    });
    settled(
        path,
        run,
        Step {
            id: id.clone(),
            outcome,
            began,
            seconds: done.seconds,
            kept,
            left: false,
            current: done.current,
            cached: done.cached,
            check_seconds: done.check_seconds,
            printed: false,
        },
        stop,
    )
    .map(drop)
}
