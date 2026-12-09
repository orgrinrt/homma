//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The steps of a start, run one at a time in the order they are given, in a process of their
//! own that no limit on a hook or a tool call ends. A step is a program run from the content
//! repository's root with the session's environment: it passes on exit 0 and prints nothing, stops
//! the start on exit 2, and fails on any other exit with its last lines kept in the record. A step
//! that waits on one that holds no pass in the record is named and not run.

use std::io::{Read, Seek};
use std::path::Path;
use std::process::Stdio;
use std::time::Instant;

use anyhow::{Context, Result};
use homma_core::Config;

use super::program;
use super::record::{self, Outcome as Became, Record, Step, Stopped};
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

/// The program `argv` run from `root`, its output and its errors into one file.
fn execute(root: &Path, argv: &[String]) -> Result<Done> {
    let mut out = tempfile::tempfile().context("a file for the step's output")?;
    let Some(mut command) = program::command(root, argv) else {
        return Ok(Done {
            code:    None,
            lines:   vec!["the step has no program to run".to_string()],
            seconds: 0.0,
        });
    };
    command
        .stdin(Stdio::null())
        .stdout(Stdio::from(out.try_clone().context("the step's output")?))
        .stderr(Stdio::from(out.try_clone().context("the step's errors")?));
    let started = Instant::now();
    let status = command.status();
    let seconds = started.elapsed().as_secs_f64();
    let status = match status {
        Ok(status) => status,
        Err(e) => {
            return Ok(Done {
                code: None,
                lines: vec![format!("the program `{}` could not be run: {:?}", argv[0], e.kind())],
                seconds,
            });
        },
    };
    out.rewind().context("reading the step's output")?;
    let mut bytes = Vec::new();
    out.read_to_end(&mut bytes)
        .context("reading the step's output")?;
    Ok(Done {
        code: status.code(),
        lines: String::from_utf8_lossy(&bytes)
            .lines()
            .map(str::to_string)
            .collect(),
        seconds,
    })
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

/// The steps `ids`, in the order given, run and written into the record as they go.
///
/// # Errors
/// The record, or a file of the run, cannot be read or written.
pub fn run(cfg: &Config, ids: &[String]) -> Result<Outcome> {
    let root = &cfg.workspace.path;
    let path = record::path(root)?;
    let plan = seat::bound_record(root)?
        .map(|b| b.composed.plan)
        .unwrap_or_default();
    let mut stopped_at: Option<String> = None;
    let mut ids = ids.to_vec();
    loop {
        for id in &ids {
            run_one(cfg, &path, &plan, id, &mut stopped_at)?;
        }
        // A prompt accepted while the steps ran releases the second part to this process, the
        // one that runs them, so no two processes run steps at once; where none was, the record
        // says the steps no longer run.
        ids = Record::update(&path, |rec| {
            let next = rec.release();
            rec.running = !next.is_empty();
            next
        })?;
        if ids.is_empty() {
            return Ok(Outcome::Ok);
        }
    }
}

/// The step `id` of `plan` run, or named and not run, and what came of it written into the record.
fn run_one(
    cfg: &Config,
    path: &Path,
    plan: &[seat::RecordedStep],
    id: &String,
    stopped_at: &mut Option<String>,
) -> Result<()> {
    let root = &cfg.workspace.path;
    let Some(step) = plan.iter().find(|p| &p.id == id) else {
        return Ok(());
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
    Record::update(path, |rec| rec.settle(Step::of(id, Became::Running)))?;
    let done = execute(root, &step.run)?;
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
            seconds: done.seconds,
            kept,
        });
    })
}
