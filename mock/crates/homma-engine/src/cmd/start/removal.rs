//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A start's removals. The process of the steps runs each removal the record holds pending, before
//! the first step, as a child of its own by the runner every program of a step is run by: the
//! engine's own executable run as `homma start removal <id>`, in a group of its own, ended with its
//! group past the removal's `limit`. The child reads the row and the bound seat from the binding
//! record and the tree from the variable every program of the steps is given, and writes each
//! path's outcome into the tree's record.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result};
use homma_core::Config;
use homma_org::seats::read_written;

use super::ended::Marked;
use super::inside::{RUN_VAR, TREE_VAR};
use super::programs;
use super::record::{Outcome as Became, Record};
use super::removed::{PathOutcome, TakenPath};
use crate::cmd::{Outcome, seat};

#[cfg(unix)]
mod facts;
#[cfg(unix)]
mod walk;

#[cfg(unix)]
use walk::{System, Walk};

/// The words a start runs a removal's child by, after the engine's own executable.
fn argv(exe: &Path, id: &str) -> Vec<String> {
    let mut argv = vec![exe.display().to_string()];
    argv.extend(
        homma_org::seats::REMOVAL_VERB
            .iter()
            .map(ToString::to_string),
    );
    argv.push(id.to_string());
    argv
}

/// The limit of each removal row the binding record of the clone at `cfg`'s root holds, by its id.
fn limits(cfg: &Config) -> Result<BTreeMap<String, u64>> {
    let Some(bound) = seat::bound_record(&cfg.workspace.path)? else {
        return Ok(BTreeMap::new());
    };
    let rows = bound.rows(cfg)?;
    Ok(rows
        .removals()
        .values()
        .map(|r| (r.id.clone(), u64::try_from(r.limit).unwrap_or(0)))
        .collect())
}

/// The removal `id` run by the process of the steps under the run count `run`, and what came of it
/// written into the record at `path` where the count is still that: marked running with the time it
/// began, then its child run by the runner of a step's programs under its `limit`, its lines kept
/// in the record and its output into a file of no name, which leaves nothing in the tree.
pub(super) fn run_one(
    cfg: &Config,
    path: &Path,
    marked: &Marked<'_>,
    id: &str,
    run: u64,
) -> Result<()> {
    let limit = limits(cfg)?.get(id).copied().filter(|l| *l > 0);
    let began = jiff::Timestamp::now().to_string();
    let marked_running = Record::update(path, |rec| {
        if rec.run != run {
            return false;
        }
        rec.removal_mut(id).is_some_and(|r| {
            r.outcome = Became::Running;
            r.began = Some(began.clone());
            true
        })
    })?;
    if !marked_running {
        return Ok(());
    }
    let Some(limit) = limit else {
        // The binding record was bound again since the start wrote its removals: the removal has
        // no row to run, so it fails, as a step whose row is gone is named and not run.
        let line = format!("the removal `{id}` is not run: it is not in the binding record");
        return settle(path, run, id, Became::Failed, vec![line], 0.0);
    };
    let exe = std::env::current_exe().context("the engine's own executable")?;
    let file = tempfile::tempfile().context("the file of the removal's output")?;
    let taken = programs::take(
        &cfg.workspace.path,
        marked,
        id,
        run,
        &argv(&exe, id),
        Duration::from_secs(limit),
        &file,
    )?;
    settle(path, run, id, taken.outcome, taken.lines, taken.seconds)
}

/// What came of the removal `id` written into the record at `path`, only where its run count is
/// still `run`; the paths its child wrote stay.
fn settle(
    path: &Path,
    run: u64,
    id: &str,
    outcome: Became,
    lines: Vec<String>,
    seconds: f64,
) -> Result<()> {
    Record::update(path, |rec| {
        if rec.run != run {
            return;
        }
        if let Some(r) = rec.removal_mut(id) {
            r.outcome = outcome;
            r.lines = lines;
            r.seconds = seconds;
        }
    })
}

/// `homma start removal <id>`: the child a start runs a removal by. It reads the tree from the
/// variable every program of the steps is given, the run count it was started under from the
/// variable the start's own children are given, and the row and the bound seat from the binding
/// record. It writes each path's outcome into the record only where the record's run count is still
/// the one it was started under, and exits 0 where every path of the row was taken away or absent,
/// 1 otherwise, with one line.
///
/// # Errors
/// The binding record or the record cannot be read or written.
pub fn removal(cfg: &Config, id: &str) -> Result<Outcome> {
    let said = |line: String| {
        println!("{line}");
        Ok(Outcome::Exit(1))
    };
    let Some(tree) = std::env::var_os(TREE_VAR).filter(|v| !v.is_empty()) else {
        return said(format!(
            "the removal `{id}` is run by a start's steps, which name their tree in `{TREE_VAR}`, \
             and it is unset"
        ));
    };
    let Some(run) = started_under() else {
        return said(format!(
            "the removal `{id}` is run by a start's steps, which name the run count it is started \
             under in `{RUN_VAR}`, and it is unset or no count"
        ));
    };
    let Some(bound) = seat::bound_record(&cfg.workspace.path)? else {
        return said(format!("the removal `{id}` is not run: no seat is bound"));
    };
    if !bound.composed.removals_run().iter().any(|r| r == id) {
        return said(format!(
            "the removal `{id}` is not run: the bound seat does not run it"
        ));
    }
    let rows = bound.rows(cfg)?;
    let Some(row) = rows.removals().get(id) else {
        return said(format!(
            "the removal `{id}` is not run: the binding record holds no row of it"
        ));
    };
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let roots: Vec<PathBuf> = cfg
        .start
        .removal_roots
        .iter()
        .flatten()
        .filter_map(|r| read_written(r, home.as_deref()))
        .collect();
    if roots.is_empty() {
        return said(format!(
            "the removal `{id}` is not run: `[start] removal_roots` names no root"
        ));
    }
    let taken = paths_taken(cfg, &row.paths, home.as_deref(), &roots);
    let record = super::record::record_in(Path::new(&tree));
    // A start that bound since this child was started began the record afresh under a raised
    // count, and nothing of this run is written into it.
    Record::update(&record, |rec| {
        if rec.run != run {
            return;
        }
        if let Some(r) = rec.removal_mut(id) {
            r.paths.clone_from(&taken);
        }
    })?;
    let mut passed = true;
    for path in &taken {
        if matches!(path.outcome, PathOutcome::Refused | PathOutcome::Failed) {
            passed = false;
            println!(
                "the removal `{id}` left `{}`: {}",
                path.path,
                path.why.as_deref().unwrap_or("")
            );
        }
    }
    Ok(if passed { Outcome::Ok } else { Outcome::Exit(1) })
}

/// The run count a child of the start's own was started under, as the process of the steps names
/// it; none where the variable is unset or names no count.
pub(super) fn started_under() -> Option<u64> {
    std::env::var(RUN_VAR).ok()?.parse().ok()
}

/// Each of `paths`, as the row wrote them, taken from under the roots `roots` by the walk, over the
/// files guarded and the mount points the table names, read here at the run.
#[cfg(unix)]
fn paths_taken(
    cfg: &Config,
    paths: &[String],
    home: Option<&Path>,
    roots: &[PathBuf],
) -> Vec<TakenPath> {
    let built = crate::cmd::dirs::root::<renki_dirs::Cache>().ok();
    let floor = cfg.start.floor_programs.clone().unwrap_or_default();
    let guarded = facts::guarded(
        &floor,
        std::env::var_os("PATH").as_deref(),
        built.as_deref(),
    );
    let mounts = facts::mounts();
    let walk = Walk {
        guarded: &guarded,
        mounts:  &mounts,
        opens:   System,
    };
    paths
        .iter()
        .map(|written| {
            let (outcome, why) = match read_written(written, home) {
                None => {
                    (
                        PathOutcome::Failed,
                        Some("unreadable as written".to_string()),
                    )
                },
                Some(path) => taken_under(&walk, roots, &path),
            };
            TakenPath {
                path: written.clone(),
                outcome,
                why,
            }
        })
        .collect()
}

/// Each of `paths` failed: a removal is walked by the handles of a unix system alone.
#[cfg(not(unix))]
fn paths_taken(
    _cfg: &Config,
    paths: &[String],
    _home: Option<&Path>,
    _roots: &[PathBuf],
) -> Vec<TakenPath> {
    paths
        .iter()
        .map(|written| {
            TakenPath {
                path:    written.clone(),
                outcome: PathOutcome::Failed,
                why:     Some("a removal runs on unix alone".to_string()),
            }
        })
        .collect()
}

/// The path `path` taken from under the root among `roots` it lies under, the narrowest: that root
/// resolved first, a root that is a link taken as its target, and failed where that target lies under
/// no root named.
#[cfg(unix)]
fn taken_under(walk: &Walk<'_>, roots: &[PathBuf], path: &Path) -> (PathOutcome, Option<String>) {
    let Some(root) = roots
        .iter()
        .filter(|r| path.starts_with(r) && path != r.as_path())
        .max_by_key(|r| r.components().count())
    else {
        return (
            PathOutcome::Failed,
            Some("it lies under no root".to_string()),
        );
    };
    let resolved = match std::fs::canonicalize(root) {
        Ok(resolved) => resolved,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (PathOutcome::Absent, None),
        Err(e) => return (PathOutcome::Failed, Some(format!("{:?}", e.kind()))),
    };
    if resolved != *root && !roots.iter().any(|r| resolved.starts_with(r)) {
        return (
            PathOutcome::Failed,
            Some("its root is a link to a target under no root".to_string()),
        );
    }
    let rel = path.strip_prefix(root).unwrap_or(path);
    walk.take(&resolved, rel)
}

#[cfg(test)]
#[path = "removal_tests.rs"]
mod tests;
