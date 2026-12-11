//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The wrappers a regen writes and the stale ones it takes away, held until git has been asked of
//! every path to be written.
//!
//! The writers of the regen, the aggregate of each member, the workspace gate, the declared hooks
//! and the nudges, write and remove through this module. While a [`Hold`] is open on the thread
//! each write and removal is kept in order and done by [`Hold::release`], which first asks git of
//! every path to be written in one run: a path git does not ignore refuses the release with
//! nothing written and nothing taken away. With no hold open a write asks of its own path and
//! writes at once, which is how a writer called alone behaves.

use std::cell::RefCell;

use anyhow::{Context, Result};
use homma_api::{ContainedPath, Root};

/// One step of the run, in the order the writers gave it.
enum Step {
    Write(ContainedPath, String),
    Remove(ContainedPath),
    Dir(ContainedPath),
}

thread_local! {
    /// The steps held by the hold that is open on this thread, none where no hold is open.
    static HELD: RefCell<Option<Vec<Step>>> = const { RefCell::new(None) };
}

/// The hold of this thread's writes and removals. Dropped without a release, it discards them.
pub(crate) struct Hold;

impl Hold {
    /// A hold opened, holding nothing.
    pub(crate) fn enter() -> Self {
        HELD.with(|h| *h.borrow_mut() = Some(Vec::new()));
        Self
    }

    /// Ask git of every path held to be written, then do each step in the order it was held.
    ///
    /// # Errors
    /// A path git does not ignore, or git could not be asked, with nothing done; or a write that
    /// failed, which leaves the steps before it done.
    pub(crate) fn release(self, root: &Root) -> Result<()> {
        let steps = HELD.with(|h| h.borrow_mut().take()).unwrap_or_default();
        let tree = root.as_abs().as_path();
        let rels: Vec<String> = steps
            .iter()
            .filter_map(|s| {
                match s {
                    Step::Write(t, _) => {
                        t.as_path()
                            .strip_prefix(tree)
                            .ok()
                            .map(|r| r.to_string_lossy().into_owned())
                    },
                    Step::Remove(_) | Step::Dir(_) => None,
                }
            })
            .collect();
        let asked: Vec<&str> = rels.iter().map(String::as_str).collect();
        crate::cmd::ignored::require(tree, &asked)?;
        for step in steps {
            match step {
                Step::Write(target, body) => {
                    root.write_executable(&target, body)
                        .with_context(|| format!("write {}", target.as_path().display()))?;
                },
                Step::Remove(target) => {
                    root.remove_file(&target).ok();
                },
                Step::Dir(dir) => {
                    root.create_dir_all(&dir).ok();
                },
            }
        }
        Ok(())
    }
}

impl Drop for Hold {
    fn drop(&mut self) {
        HELD.with(|h| *h.borrow_mut() = None);
    }
}

/// Write the executable `body` at `target`: held where a hold is open, otherwise asked of git and
/// written at once.
///
/// # Errors
/// Where no hold is open, a path git does not ignore or a write that failed.
pub(crate) fn write_executable(root: &Root, target: &ContainedPath, body: String) -> Result<()> {
    let held = HELD.with(|h| {
        h.borrow_mut().as_mut().map(|steps| {
            steps.push(Step::Write(target.clone(), body.clone()));
        })
    });
    if held.is_some() {
        return Ok(());
    }
    crate::cmd::ignored::require_target(root, target)?;
    root.write_executable(target, body)
        .with_context(|| format!("write {}", target.as_path().display()))
}

/// Make the directory `dir`, and its parents: held where a hold is open, otherwise done at once.
/// One that cannot be made is left, as it always was.
pub(crate) fn create_dir_all(root: &Root, dir: &ContainedPath) {
    let held = HELD.with(|h| {
        h.borrow_mut().as_mut().map(|steps| {
            steps.push(Step::Dir(dir.clone()));
        })
    });
    if held.is_none() {
        root.create_dir_all(dir).ok();
    }
}

/// Take `target` away: held where a hold is open, otherwise done at once. A file that cannot be
/// removed is left, as it always was.
pub(crate) fn remove(root: &Root, target: &ContainedPath) {
    let held = HELD.with(|h| {
        h.borrow_mut().as_mut().map(|steps| {
            steps.push(Step::Remove(target.clone()));
        })
    });
    if held.is_none() {
        root.remove_file(target).ok();
    }
}
