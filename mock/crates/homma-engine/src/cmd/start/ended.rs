//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A run whose process ended: steps the record owes with the tree's three locks free were left by a
//! process of the steps ended from outside before them, and no process will run them.
//!
//! The next start that binds begins the record afresh and runs the plan again. A start that keeps
//! the binding, finding the steps owed and no process of the tree's steps there, marks them left,
//! says the run ended before them, and runs only the steps its own source selects; the steps left
//! stay owed until a start binds. The record is the only state that says where a run ended.
//!
//! The group of the step that ran is the clone's to end: the file of the clone's run lock names it
//! while the step runs, so the next process of the steps of any tree of the clone, once it holds
//! that lock and before its first step, ends a group the file still names, only where the process
//! of the group's number is its leader under the same boot, and says what it found in its own
//! tree's record.

use std::fs::File;
use std::path::Path;

use anyhow::Result;

use super::locks::{Group, Holder, Named};
use super::record::{Outcome, Record, Step};
use crate::cmd::util::bounded::group;

impl Record {
    /// Whether a process of the steps takes the step `id`: it is pending, and no run that ended
    /// left it.
    pub(crate) fn takes(&self, id: &str) -> bool {
        self.steps
            .iter()
            .any(|s| s.id == id && s.outcome == Outcome::Pending && !s.left)
    }

    /// The first step a process of the steps takes, in the record's order.
    pub(crate) fn next_to_run(&self) -> Option<&Step> {
        self.steps
            .iter()
            .find(|s| s.outcome == Outcome::Pending && !s.left)
    }

    /// Every removal and every step the record owes marked left by a run that ended, and the removal
    /// or the step that run was at, a removal first since removals run first; none where nothing is
    /// owed.
    pub(crate) fn left_by_an_ended_run(&mut self) -> Option<String> {
        let removal = self.removals_left_by_an_ended_run();
        let at = self.owed_at().map(|s| s.id.clone());
        for step in &mut self.steps {
            if matches!(step.outcome, Outcome::Pending | Outcome::Running) {
                step.left = true;
            }
        }
        removal.or(at)
    }
}

/// The line of a start that keeps the binding where the record holds steps a run that ended left at
/// the step `at`.
pub(crate) fn line(at: &str) -> String {
    format!(
        "the run of the steps ended before them at `{at}`: their process was ended; `homma start` \
         runs them again, and this start runs only the steps its source selects"
    )
}

/// What the file of the clone's run lock at `path` says to the process of the steps that has just
/// taken the lock, before it writes the file: a group a run that ended left there ended where its
/// leader is there under the same boot, or left, or a file that did not read, each in one line;
/// none where the file names no group.
pub(crate) fn taken_over(path: &Path) -> Option<String> {
    let holder = match Holder::named(path) {
        Named::Nothing => return None,
        Named::Unread => {
            return Some(format!(
                "the file of the clone's run lock {} did not read, so it names no group a run that \
                 ended left",
                path.display()
            ));
        },
        Named::Holder(holder) => holder,
    };
    let group = holder.group?;
    let said = |what: &str| {
        format!(
            "the process of the steps of the tree {} ended while its step `{}` ran, and the step's \
             group {} {what}",
            holder.tree.display(),
            group.step,
            group.number
        )
    };
    Some(match leader_there(&group) {
        Ok(()) => {
            group::end(group.number);
            said("was ended")
        },
        Err(why) => said(&format!("was left: {why}")),
    })
}

/// Whether the process of the group's number is its leader under the same boot: it has the start
/// time the file holds, and the system's boot id, where it reports one, is the one the file holds.
/// Why not, where it is not.
fn leader_there(recorded: &Group) -> Result<(), &'static str> {
    let boot = group::boot();
    if boot.is_some() && boot != recorded.boot {
        return Err("it was recorded under another boot");
    }
    let Some(started) = recorded.started else {
        return Err("it was recorded where the system reports no start time");
    };
    match group::started(recorded.number) {
        None => Err("no process has its number"),
        Some(now) if now != started => Err("the process of its number has another start time"),
        Some(_) => Ok(()),
    }
}

/// The file of the clone's run lock as the process of the steps keeps it while a step runs: its
/// tree, and the group of the step's program from when it begins to when it ends.
pub(crate) struct Marked<'a> {
    /// The open file the clone's run lock is on.
    pub(crate) file: &'a File,
    /// The git directory of the holder's tree.
    pub(crate) tree: &'a Path,
}

impl Marked<'_> {
    /// The file naming the tree and the group `number` the program of the step `step` leads, with
    /// its leader's start time and the boot.
    ///
    /// # Errors
    /// The file cannot be written.
    pub(crate) fn begun(&self, step: &str, number: u32) -> Result<()> {
        let group = i32::try_from(number).ok().map(|number| {
            Group {
                step: step.to_string(),
                number,
                started: group::started(number),
                boot: group::boot(),
            }
        });
        self.write(group)
    }

    /// The file naming the tree and no group, as a step's program ends, whole or failed.
    ///
    /// # Errors
    /// The file cannot be written.
    pub(crate) fn ended(&self) -> Result<()> {
        self.write(None)
    }

    fn write(&self, group: Option<Group>) -> Result<()> {
        Holder {
            tree: self.tree.to_path_buf(),
            group,
        }
        .write(self.file)
    }
}
