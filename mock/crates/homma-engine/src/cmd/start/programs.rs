//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The programs of a step: its check, its run and its check after the run, each found as the
//! others are, run by the engine's law for a child it may have to end into the step's file, and
//! read for what became of the step. A step with no check is its run alone.

use std::fs::File;
use std::io::Write as _;
use std::path::Path;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};

use super::ended::Marked;
use super::program;
use super::record::Outcome as Became;
use crate::cmd::seat::RecordedStep as Planned;
use crate::cmd::util::bounded;

/// What came of running a program: how it ended, and the lines it wrote.
struct Done {
    /// The exit code, none where the program was killed or could not be run.
    code:    Option<i32>,
    /// The lines the program wrote to its output and its errors, in the order they came.
    lines:   Vec<String>,
    /// How long it ran.
    seconds: f64,
    /// It was ended, past its limit or by a wait that failed, and its group with it.
    cut:     bool,
}

/// What bounds how long a program of a step may run.
#[derive(Clone, Copy)]
enum Bound {
    /// Nothing: a run of a step with no `limit`.
    Unbounded,
    /// The step's `limit`, given whole to each of its programs.
    Limit(Duration),
    /// `[start] check_seconds`, the bound of a check of a step with no `limit`.
    Key(Duration),
    /// A removal's `limit`, given whole to its child.
    Removal(Duration),
    /// `[start] found_seconds`, given whole to the child that lists what is found under the roots.
    Found(Duration),
}

impl Bound {
    /// The time the bound allows, none where it allows no end.
    const fn duration(self) -> Option<Duration> {
        match self {
            Self::Unbounded => None,
            Self::Limit(d) | Self::Key(d) | Self::Removal(d) | Self::Found(d) => Some(d),
        }
    }

    /// The line that names the bound a program of `step` ran past, which was `seconds` long.
    fn ran_past(self, step: &str, seconds: Duration) -> Option<String> {
        match self {
            Self::Unbounded => None,
            Self::Limit(_) => {
                Some(format!(
                    "the program of the step `{step}` ran past its `limit` of {} s and was ended \
                     with its group",
                    seconds.as_secs()
                ))
            },
            Self::Key(_) => {
                Some(format!(
                    "the check of the step `{step}` ran past `[start] check_seconds` of {} s and \
                     was ended with its group",
                    seconds.as_secs()
                ))
            },
            Self::Removal(_) => {
                Some(format!(
                    "the removal `{step}` ran past its `limit` of {} s and was ended with its group",
                    seconds.as_secs()
                ))
            },
            Self::Found(_) => {
                Some(format!(
                    "the listing of what is found under the roots ran past `[start] found_seconds` \
                     of {} s and was ended with its group",
                    seconds.as_secs()
                ))
            },
        }
    }
}

/// What came of a removal's child: what became of the removal, the lines its child wrote, and how
/// long it ran.
pub(super) struct Taken {
    /// What became of the removal: passed on exit 0, failed on anything else.
    pub(super) outcome: Became,
    /// The lines the child wrote, with the line naming its limit where it ran past it.
    pub(super) lines:   Vec<String>,
    /// How long it ran.
    pub(super) seconds: f64,
}

/// The child of the removal `id` run from `root` by the runner every program of a step is run by:
/// `argv`, the engine's own executable as `homma start removal <id>` at a run, in a group of its
/// own, its output into `file`, ended with its group past `limit`, and given the run count `run` it
/// is started under. Exit 0 passes the removal, and any other end fails it as a step whose failure
/// nothing qualifies fails, past its limit among them.
pub(super) fn take(
    root: &Path,
    marked: &Marked<'_>,
    id: &str,
    run: u64,
    argv: &[String],
    limit: Duration,
    file: &File,
) -> Result<Taken> {
    ran(root, marked, id, run, argv, Bound::Removal(limit), file)
}

/// The child that lists what is found under the roots run as a removal's child is, under `[start]
/// found_seconds` as its `limit`: `argv`, the engine's own executable as the listing's verb, given
/// the run count `run` it is started under.
pub(super) fn list(
    root: &Path,
    marked: &Marked<'_>,
    run: u64,
    argv: &[String],
    limit: Duration,
    file: &File,
) -> Result<Taken> {
    ran(root, marked, "found", run, argv, Bound::Found(limit), file)
}

/// A child of the start run by the runner of a step's programs under `bound`, given the run count
/// `run`: exit 0 passes it, and any other end fails it, past its bound among them.
fn ran(
    root: &Path,
    marked: &Marked<'_>,
    id: &str,
    run: u64,
    argv: &[String],
    bound: Bound,
    file: &File,
) -> Result<Taken> {
    let done = execute(root, marked, id, Some(run), argv, bound, file)?;
    let outcome = if done.code == Some(0) && !done.cut { Became::Passed } else { Became::Failed };
    Ok(Taken {
        outcome,
        lines: done.lines,
        seconds: done.seconds,
    })
}

/// What came of the programs of a step.
pub(super) struct Made {
    /// What became of the step.
    pub(super) outcome:       Became,
    /// The lines of the program that decided it, with the line that the check did not pass after
    /// the run where that is why it failed.
    pub(super) lines:         Vec<String>,
    /// How long its run took, nothing where the run was not made.
    pub(super) seconds:       f64,
    /// How long its check took, both runs of it together, none for a step with no check.
    pub(super) check_seconds: Option<f64>,
    /// Its check found what it puts in place there and current, so its run was not made.
    pub(super) current:       bool,
    /// Its check was not run: the record of checks passed held its pass.
    pub(super) cached:        bool,
}

impl Made {
    /// A step whose check was not run, the record of checks passed holding its pass: it passes,
    /// recorded current and cached, with nothing run.
    pub(super) const fn cached() -> Self {
        Self {
            outcome:       Became::Passed,
            lines:         Vec::new(),
            seconds:       0.0,
            check_seconds: None,
            current:       true,
            cached:        true,
        }
    }
}

/// The lines of what a program wrote, any byte that is not UTF-8 replaced.
fn text_lines(bytes: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(bytes)
        .lines()
        .map(str::to_string)
        .collect()
}

/// The line `line` added to the step's file, which is for a person to read: a line that cannot be
/// added is not an error.
fn said_to(file: &File, line: &str) {
    let _ = writeln!(&*file, "{line}");
}

/// The program `argv` run from `root` by the engine's law for a child it may have to end, under
/// `bound`: in a process group of its own, its output and its errors written into `file` as they
/// come, and a process it leaves holding them given the law's second and then ended with the
/// group. Past the bound the group is ended and the lines are what the program wrote and one line
/// naming the bound. The file of the clone's run lock names the group, as `marked` keeps it, from
/// when the program begins to when it ends, whole or failed. A child of the start's own is given
/// the run count `run` it is started under; a step's program is given none.
fn execute(
    root: &Path,
    marked: &Marked<'_>,
    step: &str,
    run: Option<u64>,
    argv: &[String],
    bound: Bound,
    file: &File,
) -> Result<Done> {
    let limit = bound.duration();
    let tree_dir = marked.tree;
    let said = |line: String, seconds: f64| {
        said_to(file, &line);
        Done {
            code: None,
            lines: vec![line],
            seconds,
            cut: false,
        }
    };
    let Some(mut command) = program::command(root, argv) else {
        return Ok(said("the step has no program to run".to_string(), 0.0));
    };
    // Every program of the steps is given the git directory of the tree whose start runs it.
    command.env(super::inside::TREE_VAR, tree_dir);
    if let Some(run) = run {
        command.env(super::inside::RUN_VAR, run.to_string());
    }
    let sink = file.try_clone().context("the file of the step's output")?;
    let started = Instant::now();
    let mut named = Ok(());
    let ran = bounded::run_into(command, sink, limit, |number| {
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
        Ok(Err(cut)) => {
            let mut lines = text_lines(&cut.output);
            let line = match (cut.why, limit.and_then(|d| bound.ran_past(step, d))) {
                (bounded::Stopped::RanPast, Some(line)) => line,
                (why, _) => why.reason(limit.unwrap_or_default()),
            };
            said_to(file, &line);
            lines.push(line);
            Ok(Done {
                code: None,
                lines,
                seconds,
                cut: true,
            })
        },
        Ok(Ok(ran)) => {
            Ok(Done {
                code: ran.status.code(),
                lines: text_lines(&ran.stdout),
                seconds,
                cut: false,
            })
        },
    }
}

/// The programs of `step` run from `root` into `file`. A step with a check runs it first: exit 0
/// is the thing there and current, and the run is not made; anything else, a check that was not
/// found among it, makes the run, and on the run's exit 0 the check runs again, passing the step
/// where it passes and failing it where it does not. A run that fails or stops is read as it is
/// and the check is not run again. A step with no check is its run alone. A check row, a step with
/// a check and no run, runs its check once: exit 0 passes it current, and any other exit, or a
/// first item not found, fails it with nothing run after.
///
/// The step's `limit` is given whole to each of the programs, and where the step has none its
/// checks are bound by `check_bound`, `[start] check_seconds`, and its run by nothing. A program
/// ended past its bound fails the step, naming what bound it: a check ended is no exit of its own
/// that makes the run, and a run ended is read as a run that failed.
pub(super) fn make(
    root: &Path,
    marked: &Marked<'_>,
    step: &Planned,
    file: &File,
    check_bound: Duration,
) -> Result<Made> {
    let id = &step.id;
    let limit = step.limit.map(Duration::from_secs);
    let run_bound = limit.map_or(Bound::Unbounded, Bound::Limit);
    let check_bound = limit.map_or(Bound::Key(check_bound), Bound::Limit);
    let checked = !step.check.is_empty();
    let mut check_seconds = None;
    if checked {
        said_to(file, &format!("# the check of the step `{id}`"));
        let before = execute(root, marked, id, None, &step.check, check_bound, file)?;
        check_seconds = Some(before.seconds);
        let row = step.run.is_empty();
        if before.code == Some(0) || before.cut || row {
            let passed = before.code == Some(0) && !before.cut;
            return Ok(Made {
                outcome: if passed { Became::Passed } else { Became::Failed },
                lines: before.lines,
                seconds: 0.0,
                check_seconds,
                current: passed,
                cached: false,
            });
        }
        said_to(file, &format!("# the run of the step `{id}`"));
    }
    let ran = execute(root, marked, id, None, &step.run, run_bound, file)?;
    let outcome = match ran.code {
        Some(0) => Became::Passed,
        Some(2) => Became::Stopped,
        _ => Became::Failed,
    };
    if outcome != Became::Passed || !checked {
        return Ok(Made {
            outcome,
            lines: ran.lines,
            seconds: ran.seconds,
            check_seconds,
            current: false,
            cached: false,
        });
    }
    said_to(
        file,
        &format!("# the check of the step `{id}` after its run"),
    );
    let after = execute(root, marked, id, None, &step.check, check_bound, file)?;
    let check_seconds = Some(check_seconds.unwrap_or(0.0) + after.seconds);
    if after.code == Some(0) {
        return Ok(Made {
            outcome: Became::Passed,
            lines: ran.lines,
            seconds: ran.seconds,
            check_seconds,
            current: false,
            cached: false,
        });
    }
    let mut lines = after.lines;
    if !after.cut {
        lines.push(format!(
            "the check of the step `{id}` did not pass after the run"
        ));
    }
    Ok(Made {
        outcome: Became::Failed,
        lines,
        seconds: ran.seconds,
        check_seconds,
        current: false,
        cached: false,
    })
}
