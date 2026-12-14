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
use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result};
use homma_core::Config;

use super::ended::Marked;
use super::inside::TREE_VAR;
use super::programs;
use super::record::{Outcome as Became, Record};
use crate::cmd::{Outcome, seat};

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
/// variable every program of the steps is given and the row and the bound seat from the binding
/// record, and exits 0 where every path of the row was taken away or absent, 1 otherwise, with one
/// line.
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
    let Some(bound) = seat::bound_record(&cfg.workspace.path)? else {
        return said(format!("the removal `{id}` is not run: no seat is bound"));
    };
    if !bound.composed.removals_run().iter().any(|r| r == id) {
        return said(format!(
            "the removal `{id}` is not run: the bound seat does not run it"
        ));
    }
    let rows = bound.rows(cfg)?;
    let Some(_row) = rows.removals().get(id) else {
        return said(format!(
            "the removal `{id}` is not run: the binding record holds no row of it"
        ));
    };
    let _ = tree;
    said(format!("the walk of the removal `{id}` is not built"))
}

#[cfg(test)]
#[path = "removal_tests.rs"]
mod tests;
