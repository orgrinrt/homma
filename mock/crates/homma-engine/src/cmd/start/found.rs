//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The listing of what is found under the roots. After the removals, the process of the steps runs
//! one more child by the runner every program of a step is run by, under `[start] found_seconds`:
//! the engine's own executable run as `homma start found`, in a group of its own, ended with its
//! group past the key's bound. The child reads the roots from the config, the removal rows from the
//! binding record and the tree from the variable every program of the steps is given, and writes
//! into the tree's record, per root, each entry found there directly that no removal and no keep
//! names. It opens nothing for writing and follows no link out of a root.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result};
use homma_core::Config;
use homma_org::seats::read_written;

use super::ended::Marked;
use super::inside::{RUN_VAR, TREE_VAR};
use super::programs;
use super::record::{Outcome as Became, Record};
use super::removed::{FoundRoot, UNLISTED};
use crate::cmd::{Outcome, seat};

/// The words a start runs the listing's child by, after the engine's own executable.
fn argv(exe: &Path) -> Vec<String> {
    let mut argv = vec![exe.display().to_string()];
    argv.extend(homma_org::seats::FOUND_VERB.iter().map(ToString::to_string));
    argv
}

/// The listing run by the process of the steps under the run count `run`, and what came of it
/// written into the record at `path` where the count is still that: marked running, then its child
/// run under `[start] found_seconds`, its lines kept in the record and its output into a file of no
/// name, which leaves nothing in the tree. Where the key is unset now, nothing is listed and the
/// record says so.
pub(super) fn run_listing(cfg: &Config, path: &Path, marked: &Marked<'_>, run: u64) -> Result<()> {
    let limit = cfg.start.found_seconds;
    let marked_running = Record::update(path, |rec| {
        if rec.run != run {
            return false;
        }
        if limit.is_none() {
            rec.found = None;
            rec.unlisted = Some(UNLISTED.to_string());
            return false;
        }
        rec.found.as_mut().is_some_and(|f| {
            f.outcome = Became::Running;
            true
        })
    })?;
    let (true, Some(limit)) = (marked_running, limit) else {
        return Ok(());
    };
    let exe = std::env::current_exe().context("the engine's own executable")?;
    let file = tempfile::tempfile().context("the file of the listing's output")?;
    let taken = programs::list(
        &cfg.workspace.path,
        marked,
        run,
        &argv(&exe),
        Duration::from_secs(limit),
        &file,
    )?;
    Record::update(path, |rec| {
        if rec.run != run {
            return;
        }
        if let Some(f) = rec.found.as_mut() {
            f.outcome = taken.outcome;
            f.lines = taken.lines;
            f.seconds = taken.seconds;
        }
    })
}

/// `homma start found`: the child a start lists what is found under the roots by. It reads the tree
/// from the variable every program of the steps is given, the run count it was started under from
/// the variable the start's own children are given, the roots from `[start] removal_roots` and the
/// removal rows from the binding record, writes per root the entries no row names into the tree's
/// record where the record's run count is still the one it was started under, and exits 0, or 1
/// with one line where it cannot run.
///
/// # Errors
/// The binding record or the record cannot be read or written.
pub fn found(cfg: &Config) -> Result<Outcome> {
    let said = |line: String| {
        println!("{line}");
        Ok(Outcome::Exit(1))
    };
    let Some(tree) = std::env::var_os(TREE_VAR).filter(|v| !v.is_empty()) else {
        return said(format!(
            "the listing of what is found is run by a start's steps, which name their tree in \
             `{TREE_VAR}`, and it is unset"
        ));
    };
    let Some(run) = super::removal::started_under() else {
        return said(format!(
            "the listing of what is found is run by a start's steps, which name the run count it is \
             started under in `{RUN_VAR}`, and it is unset or no count"
        ));
    };
    let Some(bound) = seat::bound_record(&cfg.workspace.path)? else {
        return said("nothing is listed: no seat is bound".to_string());
    };
    let rows = bound.rows(cfg)?;
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let named: BTreeSet<PathBuf> = rows
        .removals()
        .values()
        .flat_map(|r| r.paths.iter())
        .filter_map(|p| read_written(p, home.as_deref()))
        .collect();
    let written: Vec<(String, PathBuf)> = cfg
        .start
        .removal_roots
        .iter()
        .flatten()
        .filter_map(|r| read_written(r, home.as_deref()).map(|p| (r.clone(), p)))
        .collect();
    let roots: Vec<PathBuf> = written.iter().map(|(_, p)| p.clone()).collect();
    let listed: Vec<FoundRoot> = written
        .iter()
        .map(|(as_written, root)| {
            let (entries, unread) = match entries(root, &roots, &named) {
                Ok(entries) => (entries, None),
                Err(why) => (Vec::new(), Some(why)),
            };
            FoundRoot {
                root: as_written.clone(),
                entries,
                unread,
            }
        })
        .collect();
    let record = super::record::record_in(Path::new(&tree));
    // A start that bound since this child was started began the record afresh under a raised
    // count, and nothing of this run is written into it.
    Record::update(&record, |rec| {
        if rec.run != run {
            return;
        }
        if let Some(f) = rec.found.as_mut() {
            f.roots = listed;
        }
    })?;
    Ok(Outcome::Ok)
}

/// The names of the entries found directly in `root` whose path no removal row names, sorted. A
/// root that is a link is read as its target, and refused where that target lies under none of
/// `roots`; a root that is absent holds nothing. The directory is opened for reading alone and no
/// entry of it is followed.
fn entries(
    root: &Path,
    roots: &[PathBuf],
    named: &BTreeSet<PathBuf>,
) -> Result<Vec<String>, String> {
    let resolved = match std::fs::canonicalize(root) {
        Ok(resolved) => resolved,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("{:?}", e.kind())),
    };
    if resolved != root && !roots.iter().any(|r| resolved.starts_with(r)) {
        return Err("it is a link to a target under no root".to_string());
    }
    let dir = std::fs::read_dir(&resolved).map_err(|e| format!("{:?}", e.kind()))?;
    let mut found: Vec<String> = dir
        .flatten()
        .map(|e| e.file_name())
        .filter(|name| !named.contains(&root.join(name)))
        .map(|name| name.to_string_lossy().into_owned())
        .collect();
    found.sort();
    Ok(found)
}
