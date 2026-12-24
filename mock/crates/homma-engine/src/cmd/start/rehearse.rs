//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma start rehearse`: the one check of a seat a session's agent runs inside a turn, from one of
//! its calls. It judges its tree as every verb of a start does, and in order compares the session's
//! variable with the id the record holds, asks `held`'s one function, reads the record's steps, runs
//! the surface check in its own environment against the record's list of what the latest start's
//! part 3 named, compares the tree's agents directory with the files the classes give, and runs the
//! check rows again under the clone's run lock. It names each fault on a line, prints the lines and
//! writes them into a file of its own beside the record, and hands the faults on by their kinds.

use std::fs::{File, OpenOptions};
use std::io::Write as _;
use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result};
use homma_core::Config;
use homma_org::agents::Personas;

use super::ended::{self, Marked};
use super::filing::{self, Failure};
use super::locks::{Holder, Locks};
use super::record::{self, Judged, Loaded, Outcome as Became, Record, Step};
use super::{held, planted, programs, repos};
use crate::cli::LineFormat;
use crate::cmd::agents::render::{self, Against};
use crate::cmd::agents::{self, tree as agent_files};
use crate::cmd::{Outcome, seat, surface};

/// What a rehearsal found: the lines to print, in the order found, and the faults among them, which
/// the exit counts and the failures handed on are made of.
#[derive(Default)]
struct Found {
    /// Every line, a fault's or a note's.
    lines:   Vec<String>,
    /// The faults a rehearsal names.
    faults:  usize,
    /// The faults that are a kind of their own, handed on by it.
    failed:  Vec<Failure>,
    /// The areas of the rehearsal that were checked, by their word.
    checked: Vec<&'static str>,
}

impl Found {
    /// A fault of the kind `kind` where there is one: `line` is printed and kept, and the kind is
    /// handed on. A fault of the start's own kind, a step failed or a state held, has none, since the
    /// start hands it.
    fn fault(&mut self, kind: Option<String>, line: String) {
        self.faults += 1;
        if let Some(id) = kind {
            self.failed.push(Failure {
                id,
                line: line.clone(),
            });
        }
        self.lines.push(line);
    }

    /// A line that names no fault: what was not checked, and why.
    fn note(&mut self, line: String) {
        self.lines.push(line);
    }
}

/// The word of a step's outcome in the record, for a line naming what the start recorded.
fn recorded(step: &Step) -> &'static str {
    match (step.cached, step.current, step.outcome) {
        (true, ..) => "cached",
        (_, true, _) => "current",
        (_, _, Became::Passed) => "passed",
        (_, _, Became::Reported) => "reported",
        _ => "failed",
    }
}

/// The session: the variable `[start] session_variable` names in this environment against the id the
/// record holds, the latest start's. Where `[start] session_field` is unset nothing is written into
/// the record to compare with, which is said once.
fn session(cfg: &Config, rec: &Record, found: &mut Found) {
    if cfg.start.session_field.is_none() {
        found.note(
            "`[start] session_field` is unset, so the session's id is not checked".to_string(),
        );
        return;
    }
    found.checked.push("session");
    let ours = std::env::var(cfg.start.session_variable())
        .ok()
        .filter(|v| !v.is_empty());
    if ours.is_none() || rec.session.is_none() || ours != rec.session {
        found.fault(
            Some(filing::rehearsal_kind("session", "")),
            "no start of this tree ran for this session".to_string(),
        );
    }
}

/// The time a step began, its seconds and its check's seconds, as the third area says them.
fn timing(step: &Step) -> String {
    let began = step
        .began
        .as_deref()
        .map_or_else(|| "not begun".to_string(), |t| format!("began {t}"));
    let check = step.check_seconds.map_or_else(
        || "no check run".to_string(),
        |s| format!("its check {s:.1} s"),
    );
    format!("{began}, {:.1} s, {check}", step.seconds)
}

/// The record: each step with its outcome, the time it began, its seconds and its check's seconds.
/// A step failed, not run or reported is a fault; a step that exited 2 and stopped the start failed,
/// as every exit but 0 fails a step. A step cached, and every other, is said in a line that names
/// no fault.
fn steps(rec: &Record, found: &mut Found) {
    for step in &rec.steps {
        let at = timing(step);
        let fault = match step.outcome {
            Became::Failed | Became::Stopped => Some("failed"),
            Became::NotRun => Some("was not run"),
            Became::Reported => Some("was reported"),
            Became::Passed | Became::Pending | Became::Running | Became::Waits => None,
        };
        if let Some(what) = fault {
            found.fault(None, format!("the step `{}` {what}: {at}", step.id));
            continue;
        }
        let what = match (step.cached, step.current, step.outcome) {
            (true, ..) => "was cached: its check was not run at the start",
            (_, true, _) => "passed, current",
            (_, _, Became::Passed) => "passed",
            (_, _, Became::Waits) => "waits on a prompt",
            (_, _, Became::Running) => "runs",
            _ => "is pending",
        };
        found.note(format!("the step `{}` {what}: {at}", step.id));
    }
}

/// The surface check run in this environment, writing nothing: each drift and miss it finds that the
/// record's list of the latest start's part 3 does not hold.
fn environment(
    cfg: &Config,
    manifest: &Path,
    tree: &Judged,
    rec: &Record,
    found: &mut Found,
) -> Result<()> {
    let mut tree_cfg = cfg.clone();
    tree_cfg.workspace.path = tree.root().to_path_buf();
    let mut out = surface::Printer::new(LineFormat::Text);
    let checked = surface::checked(&tree_cfg, manifest, &mut out)?;
    if matches!(checked.outcome, Outcome::Exit(1)) {
        found.note(
            "the surface check did not read its rows, so the environment is not checked"
                .to_string(),
        );
        return Ok(());
    }
    found.checked.push("environment");
    let drifts = checked.drifts.iter().map(|d| {
        (
            filing::drift_kind(&d.row, d.place),
            Some(d.line.to_string()),
        )
    });
    let misses = checked.missed.iter().map(|id| (id.clone(), None));
    for (kind, line) in misses.chain(drifts) {
        if rec.named.contains(&kind) {
            continue;
        }
        let said = line.map_or_else(String::new, |l| format!(": {l}"));
        found.fault(
            Some(filing::rehearsal_kind("environment", &kind)),
            format!("found from this call and not at the start: `{kind}`{said}"),
        );
    }
    Ok(())
}

/// The faults planted over the live rows, each in its own memory: the surface check run over an
/// environment that differs from this one in one variable, and each planted fault the check does
/// not name is a fault of the rehearsal. A rule no row takes is said once and plants nothing.
fn plant(cfg: &Config, manifest: &Path, tree: &Judged, found: &mut Found) -> Result<()> {
    let mut tree_cfg = cfg.clone();
    tree_cfg.workspace.path = tree.root().to_path_buf();
    let Some((planted, lacking)) = surface::planted(&tree_cfg, manifest)? else {
        found.note("the surface rows did not read, so nothing was planted".to_string());
        return Ok(());
    };
    for rule in lacking {
        found.note(format!(
            "no row takes the rule `{}`, so nothing is planted for it",
            rule.word()
        ));
    }
    let mut named: Vec<String> = Vec::new();
    for fault in &planted {
        let mut out = surface::Printer::new(LineFormat::Text);
        let checked = surface::checked_in(&tree_cfg, manifest, &fault.env, &mut out)?;
        if matches!(checked.outcome, Outcome::Exit(1)) {
            found.note(
                "the surface check did not read its rows, so nothing was planted".to_string(),
            );
            return Ok(());
        }
        let seen = match fault.rule {
            surface::Rule::Drift => checked.drifts.iter().any(|d| d.row == fault.id),
            surface::Rule::Stop => {
                matches!(checked.outcome, Outcome::Exit(2)) && checked.missed.contains(&fault.id)
            },
            surface::Rule::Report => checked.reported.iter().any(|r| r.id == fault.id),
        };
        if seen {
            named.push(fault.word());
        }
    }
    found.checked.push("plant");
    let words: Vec<String> = planted.iter().map(surface::Planted::word).collect();
    for word in &named {
        found.note(format!("planted and named: `{word}`"));
    }
    for word in planted::not_named(&words, &named) {
        found.fault(
            Some(filing::rehearsal_kind("plant", word)),
            format!("the fault planted as `{word}` was not named by the surface check"),
        );
    }
    Ok(())
}

/// The tree's agents directory compared with the files the bound seat is given, as `homma agents
/// render --against` compares one: each file `missing`, `differs` or `extra`; a session with no
/// binding lacks nothing.
fn agents_dir(cfg: &Config, manifest: &Path, tree: &Judged, found: &mut Found) -> Result<()> {
    let mut tree_cfg = cfg.clone();
    tree_cfg.workspace.path = tree.root().to_path_buf();
    let dst = tree_cfg.workspace.path.join(agents::GENERATED);
    // The files the bound seat is given; a session with no binding lacks nothing.
    let given = match agent_files::bound(&tree_cfg.workspace.path) {
        Ok(bound) => bound.unwrap_or_default(),
        Err(e) => {
            found.fault(
                Some(filing::rehearsal_kind("agents", "rows")),
                format!(
                    "the agent files could not be rendered: {}",
                    super::one_line(&e)
                ),
            );
            return Ok(());
        },
    };
    if !dst.is_dir() {
        // A tree with no agents directory lacks nothing where the bound seat is given no file, and
        // only there is the area checked: a missing directory or rows that do not read name their
        // own kind and pass no kind of a file.
        match agent_files::generate(&tree_cfg, manifest, &given, false) {
            Ok(g) if !g.report.files.is_empty() => {
                found.fault(
                    Some(filing::rehearsal_kind("agents", "directory")),
                    format!("the agents directory {} is not there", dst.display()),
                );
            },
            Ok(_) => found.checked.push("agents"),
            Err(e) => {
                found.fault(
                    Some(filing::rehearsal_kind("agents", "rows")),
                    format!(
                        "the agent files could not be rendered: {}",
                        super::one_line(&e)
                    ),
                );
            },
        }
        return Ok(());
    }
    let src = agents::authored_dir(&tree_cfg);
    let corpus = if src.is_dir() { agents::load(&src)? } else { Personas::default() };
    match render::against(&tree_cfg, manifest, &corpus, &dst, &given)? {
        Against::Refused(lines) => {
            for line in lines {
                found.fault(Some(filing::rehearsal_kind("agents", "rows")), line);
            }
        },
        Against::Compared(differences) => {
            found.checked.push("agents");
            for (file, word) in differences {
                found.fault(
                    Some(filing::rehearsal_kind("agents", &file)),
                    format!("{file} {word}"),
                );
            }
        },
    }
    Ok(())
}

/// The check of each step the record selected, run again by the runner of the steps under the
/// clone's run lock, tried once: the record of checks passed is passed over and left as it is, and a
/// check that fails is named with whether the start recorded it passed, current or cached.
fn checks(
    cfg: &Config,
    manifest: &Path,
    tree: &Judged,
    rec: &Record,
    found: &mut Found,
) -> Result<()> {
    let Some(bound) = seat::bound_record(&cfg.workspace.path)? else {
        found.checked.push("check");
        return Ok(());
    };
    let plan = bound.composed.plan;
    // A step not begun has no check to run again, and neither has a step not run: the third area
    // names it, and its check is left alone.
    let wanted: Vec<(&Step, &seat::RecordedStep)> = rec
        .steps
        .iter()
        .filter(|s| {
            !matches!(
                s.outcome,
                Became::Pending | Became::Running | Became::Waits | Became::NotRun
            )
        })
        .filter_map(|s| {
            plan.iter()
                .find(|p| p.id == s.id && !p.check.is_empty())
                .map(|p| (s, p))
        })
        .collect();
    if wanted.is_empty() {
        found.checked.push("check");
        return Ok(());
    }
    let locks = Locks::of(tree);
    let Some(clone) = locks.try_clone_run()? else {
        let at = Holder::read(&locks.clone_run_path())
            .map(|h| format!(" in the tree {}", h.tree.display()))
            .unwrap_or_default();
        found.note(format!(
            "another process holds the clone's run lock, so no check was run: steps run{at}"
        ));
        return Ok(());
    };
    // A group a run that ended left in the lock's file is ended before this holder's first check.
    if let Some(line) = ended::taken_over(&locks.clone_run_path()) {
        found.note(line);
    }
    Holder {
        tree:  locks.git_dir().to_path_buf(),
        group: None,
    }
    .write(clone.file())?;
    let marked = Marked {
        file: clone.file(),
        tree: locks.git_dir(),
    };
    let needs = repos::Needs::of(
        cfg,
        manifest,
        &bound.composed.reads,
        &bound.composed.pushes,
        &bound.composed.repository_rows,
    );
    let sink = sink()?;
    let bound_of = Duration::from_secs(cfg.start.check_seconds());
    found.checked.push("check");
    for (step, planned) in wanted {
        let from = planned
            .within
            .as_deref()
            .and_then(|within| needs.directory(within))
            .unwrap_or_else(|| cfg.workspace.path.clone());
        // Only the check: a row with no `run` runs its check once.
        let mut row = planned.clone();
        row.run = Vec::new();
        let made = programs::make(&from, &marked, &row, &sink, bound_of)?;
        if made.outcome == Became::Passed {
            continue;
        }
        let last = made
            .lines
            .iter()
            .rev()
            .find(|l| !l.trim().is_empty())
            .map_or_else(String::new, |l| format!(": {}", l.trim()));
        found.fault(
            Some(filing::rehearsal_kind("check", &step.id)),
            format!(
                "the check of the step `{}` fails from this call, and the start recorded it {}{last}",
                step.id,
                recorded(step)
            ),
        );
    }
    Ok(())
}

/// A file the output of a check goes to and is not kept: the rehearsal writes no file of a step.
fn sink() -> Result<File> {
    let null = if cfg!(windows) { "NUL" } else { "/dev/null" };
    OpenOptions::new()
        .write(true)
        .open(null)
        .with_context(|| format!("opening {null}"))
}

/// `homma start rehearse`: exit 0 where it names nothing, 1 where it names anything, and 2 where the
/// tree has no start record.
///
/// # Errors
/// A file of the tree cannot be read or written.
pub fn rehearse(
    cfg: &Config,
    manifest: &Path,
    dir: Option<&Path>,
    planting: bool,
) -> Result<Outcome> {
    let tree = match record::judged(cfg, dir) {
        Ok(Some(tree)) => tree,
        Ok(None) => {
            println!("this tree is not the clone's, so no start is kept for it");
            return Ok(Outcome::Exit(2));
        },
        Err(why) => {
            println!("{}", held::unjudged(&why).line);
            return Ok(Outcome::Exit(2));
        },
    };
    let rec = match Record::load(&tree.record())? {
        Loaded::Record(rec) => rec,
        Loaded::Missing => {
            println!("no start ran in this tree, so there is nothing to rehearse");
            return Ok(Outcome::Exit(2));
        },
        Loaded::Unreadable(why) => {
            println!("the start record does not read ({why}), so run `homma start` again");
            return Ok(Outcome::Exit(2));
        },
    };
    let mut found = Found::default();
    // 1. The session.
    session(cfg, &rec, &mut found);
    // 2. The answer of `held`, through its one function.
    if let Some(said) = held::answer(cfg, &tree)? {
        found.fault(None, said.line);
    }
    // 3. The record.
    steps(&rec, &mut found);
    // 4. The environment of a call.
    environment(cfg, manifest, &tree, &rec, &mut found)?;
    // 4b. With `--plant`, the faults planted over the live rows.
    if planting {
        plant(cfg, manifest, &tree, &mut found)?;
    }
    // 5. The agents directory.
    agents_dir(cfg, manifest, &tree, &mut found)?;
    // 6. The check rows.
    checks(cfg, manifest, &tree, &rec, &mut found)?;
    // Handed on by their kinds, where `[start] file` names the program.
    if cfg.start.file.is_some() {
        let files = filing::Files::of(&tree);
        let seen = filing::of_rehearsal(&files, std::mem::take(&mut found.failed), &found.checked)?;
        let hand = filing::Hand {
            start: &cfg.start,
            root:  &cfg.workspace.path,
            files: &files,
        };
        let said = filing::hand_on(&hand, seen)?;
        found.lines.extend(said);
    }
    for line in &found.lines {
        println!("{line}");
    }
    write(&tree.rehearsal(), &found.lines)?;
    Ok(if found.faults == 0 { Outcome::Ok } else { Outcome::Exit(1) })
}

/// The rehearsal's file, made new: one line a line.
fn write(path: &Path, lines: &[String]) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).with_context(|| format!("making {}", dir.display()))?;
    }
    let mut file = File::create(path).with_context(|| format!("making {}", path.display()))?;
    for line in lines {
        writeln!(file, "{line}").with_context(|| format!("writing {}", path.display()))?;
    }
    Ok(())
}
