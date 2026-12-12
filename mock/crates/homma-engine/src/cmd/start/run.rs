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
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use homma_core::Config;

use super::ended::{self, Marked};
use super::locks::{Holder, Locks};
use super::program;
use super::record::{self, Outcome as Became, Record, Step, Stopped};
use super::repos::Needs;
use crate::cmd::util::bounded;
use crate::cmd::{Outcome, seat};

/// What came of running a program: how it ended, and the lines it wrote.
struct Done {
    /// The exit code, none where the program was killed or could not be run.
    code:    Option<i32>,
    /// The lines the program wrote to its output and its errors, in the order they came.
    lines:   Vec<String>,
    /// How long it ran.
    seconds: f64,
}

/// The program `argv` run from `root` by the engine's law for a child it may have to end, with no
/// limit: in a process group of its own, its output and its errors written into `file` as they come,
/// and a process it leaves holding them given the law's second and then ended with the group. The
/// file of the clone's run lock names the group, as `marked` keeps it, from when the program begins
/// to when it ends, whole or failed.
fn execute(
    root: &Path,
    marked: &Marked<'_>,
    step: &str,
    argv: &[String],
    file: &File,
) -> Result<Done> {
    let tree_dir = marked.tree;
    let said = |line: String, seconds: f64| {
        // The file is for a person to read; a line that cannot be added to it is still kept.
        let _ = writeln!(&*file, "{line}");
        Done {
            code: None,
            lines: vec![line],
            seconds,
        }
    };
    let Some(mut command) = program::command(root, argv) else {
        return Ok(said("the step has no program to run".to_string(), 0.0));
    };
    // Every program of the steps is given the git directory of the tree whose start runs it.
    command.env(super::inside::TREE_VAR, tree_dir);
    let sink = file.try_clone().context("the file of the step's output")?;
    let started = Instant::now();
    let mut named = Ok(());
    let ran = bounded::run_into(command, sink, None, |number| {
        named = marked.begun(step, number);
    });
    let seconds = started.elapsed().as_secs_f64();
    // The group is cleared as the program ends, whole or failed, so the file names a group only
    // while a step runs, or after a process of the steps was ended while one ran.
    marked.ended()?;
    named?;
    match ran {
        Err(e) => {
            Ok(said(
                format!("the program `{}` could not be run: {:?}", argv[0], e.kind()),
                seconds,
            ))
        },
        // With no limit only a wait that failed stops it.
        Ok(Err(stopped)) => Ok(said(stopped.reason(Duration::ZERO), seconds)),
        Ok(Ok(ran)) => {
            Ok(Done {
                code: ran.status.code(),
                lines: String::from_utf8_lossy(&ran.stdout)
                    .lines()
                    .map(str::to_string)
                    .collect(),
                seconds,
            })
        },
    }
}

/// The line naming why the step `id` is not run, where a step it waits on holds no pass in `rec`.
fn unmet(rec: &Record, id: &str, after: &[String]) -> Option<String> {
    let waits = after
        .iter()
        .find(|dep| rec.outcome(dep) != Some(Became::Passed))?;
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
        let named = plan
            .iter()
            .flat_map(|s| s.repositories.iter().cloned())
            .collect();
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
pub fn run(cfg: &Config, manifest: &Path, queue: Option<i32>) -> Result<Outcome> {
    // A session of its own, so no program a step runs has a controlling terminal; it fails where
    // this process already leads a group, as one a person started from a shell does.
    #[cfg(unix)]
    let _ = rustix::process::setsid();
    #[cfg(unix)]
    let handed = queue.and_then(super::locks::received);
    #[cfg(not(unix))]
    let _ = queue;
    let Some(tree) = record::judged(&cfg.workspace.path)? else {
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
        return Ok(Outcome::Ok);
    }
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
        .repositories
        .iter()
        .filter_map(|r| needs.have(r, &mut file).err().map(|line| (r.clone(), line)))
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
    let done = execute(root, marked, id, &step.run, &file)?;
    let kept = match cfg.start.kept_lines {
        Some(n) => done.lines[done.lines.len().saturating_sub(n) ..].to_vec(),
        None => done.lines.clone(),
    };
    let outcome = match done.code {
        Some(0) => Became::Passed,
        Some(2) => Became::Stopped,
        _ => Became::Failed,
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
        },
        stop,
    )
    .map(drop)
}
