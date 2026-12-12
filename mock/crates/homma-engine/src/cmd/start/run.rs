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
/// and a process it leaves holding them given the law's second and then ended with the group.
fn execute(root: &Path, argv: &[String], file: &File) -> Result<Done> {
    let said = |line: String, seconds: f64| {
        // The file is for a person to read; a line that cannot be added to it is still kept.
        let _ = writeln!(&*file, "{line}");
        Done {
            code: None,
            lines: vec![line],
            seconds,
        }
    };
    let Some(command) = program::command(root, argv) else {
        return Ok(said("the step has no program to run".to_string(), 0.0));
    };
    let sink = file.try_clone().context("the file of the step's output")?;
    let started = Instant::now();
    let ran = bounded::run_into(command, sink, None);
    let seconds = started.elapsed().as_secs_f64();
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

/// The steps `ids`, in the order given, run and written into the record as they go; and, once no
/// step waits on a prompt any more, the repositories no step names are had and the two closing
/// lines written.
///
/// # Errors
/// The record, or a file of the run, cannot be read or written.
pub fn run(cfg: &Config, manifest: &Path, ids: &[String]) -> Result<Outcome> {
    let root = &cfg.workspace.path;
    let Some(path) = record::path(root)? else {
        return Ok(Outcome::Ok);
    };
    let bound = seat::bound_record(root)?;
    let plan = bound
        .as_ref()
        .map(|b| b.composed.plan.clone())
        .unwrap_or_default();
    let (reads, pushes, asks, rows) = bound.as_ref().map_or_else(
        || (Vec::new(), Vec::new(), false, Vec::new()),
        |b| {
            (
                b.composed.reads.clone(),
                b.composed.pushes.clone(),
                !b.composed.prompt_fields.is_empty(),
                b.composed.repository_rows.clone(),
            )
        },
    );
    let mut needs = Needs::of(cfg, manifest, &reads, &pushes, &rows);
    let named: BTreeSet<String> = plan
        .iter()
        .flat_map(|s| s.repositories.iter().cloned())
        .collect();
    let mut stopped_at: Option<String> = None;
    let mut ids = ids.to_vec();
    loop {
        for id in &ids {
            run_one(cfg, &path, &plan, id, &mut stopped_at, &mut needs)?;
        }
        // A prompt accepted while the steps ran releases the second part to this process, the
        // one that runs them, so no two processes run steps at once.
        let next = Record::update(&path, Record::release)?;
        if !next.is_empty() {
            ids = next;
            continue;
        }
        // The steps are over where none waits on a prompt, and in a seat that asks for a field
        // where one has been accepted: what no step names is had last, and the lines closing the
        // start are written. A start that stopped has no more to run.
        let rec = Record::read(&path)?.unwrap_or_default();
        let stopped = rec.stopped.is_some();
        if stopped || (!rec.waits() && (!asks || rec.accepted)) {
            finish(&path, &mut needs, &named, stopped)?;
        }
        // Where none was released meanwhile, the record says the steps no longer run.
        ids = Record::update(&path, Record::end_of_steps)?;
        if ids.is_empty() {
            return Ok(Outcome::Ok);
        }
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

/// The step `id` of `plan` run, or named and not run, and what came of it written into the record.
fn run_one(
    cfg: &Config,
    path: &Path,
    plan: &[seat::RecordedStep],
    id: &String,
    stopped_at: &mut Option<String>,
    needs: &mut Needs,
) -> Result<()> {
    let root = &cfg.workspace.path;
    let Some(step) = plan.iter().find(|p| &p.id == id) else {
        // The binding record was bound again after the start wrote its steps: the step is named
        // and has no row to run, so it is settled and does not keep the start running.
        return Record::update(path, |rec| {
            rec.settle(Step {
                kept: vec![format!(
                    "the step `{id}` is not run: it is not in the plan of the binding record"
                )],
                ..Step::of(id, Became::NotRun)
            });
        });
    };
    let line = match stopped_at {
        Some(at) => {
            Some(format!(
                "the step `{id}` is not run: the start stopped at `{at}`"
            ))
        },
        None => {
            let rec = Record::read(path)?.unwrap_or_default();
            unmet(&rec, id, &step.after)
        },
    };
    if let Some(line) = line {
        return Record::update(path, |rec| {
            rec.settle(Step {
                kept: vec![line],
                ..Step::of(id, Became::NotRun)
            });
        });
    }
    // The step is marked running, with the time it began, and its file made new, before anything
    // of it runs, the clones it needs among them.
    let begun = Step::begun(id);
    let began = begun.began.clone();
    Record::update(path, |rec| rec.settle(begun))?;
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
    let done = execute(root, &step.run, &file)?;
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
        done.lines
            .iter()
            .rev()
            .find(|l| !l.trim().is_empty())
            .cloned()
            .unwrap_or_else(|| format!("the step `{id}` exited 2"))
    });
    if stop.is_some() {
        *stopped_at = Some(id.clone());
    }
    Record::update(path, |rec| {
        if let Some(line) = stop {
            rec.stopped = Some(Stopped {
                line,
                step: Some(id.clone()),
            });
        }
        rec.settle(Step {
            id: id.clone(),
            outcome,
            began,
            seconds: done.seconds,
            kept,
        });
    })
}
