//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The hand-over of a tree's steps to a process of the steps, by a start or a prompt that holds the
//! tree's start lock and has written its steps, and the one line a start returns with.
//!
//! The queue lock is taken by the bounded take the record's writers use. Where it is taken, it is
//! handed on unix to the one process this starts, as an open descriptor whose number is an argument,
//! before the start lock goes, so no moment shows the tree's steps owed with all three of the
//! tree's locks free. Where the take ends with the lock still held, a process waits in the queue and
//! reads the record once it holds the tree's run lock, so runs the steps just written; the take is
//! made once more, since the waiter may have read before the write, and where it succeeds a process
//! is started. So at most one process of a tree's steps runs and at most one waits.

use std::path::Path;

use anyhow::{Context, Result};

use super::locks::{Holder, Locks};
use super::record::{self, Judged, LOCK_WAIT, Record};

/// The step that runs, for a line: its id and the time it began.
#[derive(Debug, Clone)]
pub(crate) struct Running {
    id:    String,
    began: Option<String>,
}

impl Running {
    /// The step `step`, as it runs.
    pub(crate) fn of(step: &record::Step) -> Self {
        Self {
            id:    step.id.clone(),
            began: step.began.clone(),
        }
    }

    /// The step and when it began, for a line.
    fn said(&self) -> String {
        match &self.began {
            Some(began) => format!("`{}`, begun at {began}", self.id),
            None => format!("`{}`", self.id),
        }
    }
}

/// The steps written into the record handed on to a process of the steps, the queue lock handed
/// with it where it was taken.
///
/// # Errors
/// A lock file cannot be made or locked, or the process cannot be started.
pub(crate) fn on(manifest: &Path, tree: &Judged, locks: &Locks) -> Result<()> {
    for _ in 0 .. 2 {
        if let Some(queue) = locks.queue(LOCK_WAIT)? {
            return spawn(manifest, tree.root(), queue);
        }
    }
    Ok(())
}

/// `homma start run` called in a process of its own, left to run when this one ends, handed the
/// queue lock `queue`. It is started in this process's group: it starts a session and a group of
/// its own itself, which a process leading a group cannot. It is given the root of the tree the
/// start judged by `--dir`, which names that tree wherever the variable of the project directory is
/// not set, so the process of the steps judges the tree it was started for and no other.
fn spawn(manifest: &Path, root: &Path, queue: crate::files::Lock) -> Result<()> {
    use std::process::{Command, Stdio};
    let exe = std::env::current_exe().context("the engine's own path")?;
    let mut command = Command::new(exe);
    command
        .arg("--config")
        .arg(manifest)
        .arg("--dir")
        .arg(root)
        .args(["start", "run"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(unix)]
    let handed = {
        let (file, fd) = super::locks::handed(queue)?;
        command.arg("--queue").arg(fd.to_string());
        file
    };
    // Off unix no descriptor is handed to a child: the queue lock goes here and the process takes
    // the tree's run lock itself.
    #[cfg(not(unix))]
    drop(queue);
    command
        .spawn()
        .context("starting the process of the steps")?;
    // The process holds the lock by its own descriptor of the same opening now.
    #[cfg(unix)]
    drop(handed);
    Ok(())
}

/// The line a start that handed its steps on returns with: where the clone's run lock is held by a
/// process of another tree, or of this tree running a step of the run before, its steps run once
/// those end, naming the tree, the step that runs and when it began, and `homma start wait`;
/// otherwise that the steps run. `before` is the step that ran in this tree as the start began.
pub(crate) fn line(tree: &Judged, locks: &Locks, before: Option<&Running>) -> String {
    behind(tree, locks, before).unwrap_or_else(|| {
        "the steps of the start run: wait for them with `homma start wait`".to_string()
    })
}

/// The line of steps that wait on the steps another process runs on this clone, none where the
/// clone's run lock is free or its file names no tree.
fn behind(tree: &Judged, locks: &Locks, before: Option<&Running>) -> Option<String> {
    if !locks.clone_run_held().ok()? {
        return None;
    }
    let holder = Holder::read(&locks.clone_run_path())?;
    let running = if same(&holder.tree, tree.git_dir()) {
        Some(before?.clone())
    } else {
        Record::read(&record::record_in(&holder.tree))
            .ok()
            .flatten()
            .and_then(|r| r.running_step().map(Running::of))
    };
    let at = running.map_or_else(String::new, |r| format!(" at {}", r.said()));
    Some(format!(
        "the steps of this start run once the steps that run on this clone end: the tree {} runs \
         its steps{at}; wait for them all with `homma start wait`",
        holder.tree.display()
    ))
}

/// Whether `a` and `b` name one directory, each resolved where it can be.
pub(crate) fn same(a: &Path, b: &Path) -> bool {
    let resolve = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    resolve(a) == resolve(b)
}
