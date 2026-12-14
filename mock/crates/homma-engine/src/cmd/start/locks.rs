//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The four locks that hold a clone's steps to one run at a time, each the system's lock on a file,
//! the piece the record's writers share, which ends with its holder however the holder ends and
//! is never removed:
//!
//! - the clone's run lock, under the clone's common git directory beside the binding record, held
//!   by the process of the steps of any tree of the clone while it runs steps;
//! - the tree's run lock, in the tree's git directory, held by the tree's process of the steps from
//!   when it stops waiting in the queue to its end, its wait for the clone's run lock included;
//! - the tree's queue lock, held by the one process of the tree's steps that waits, until it holds
//!   the tree's run lock, and for an instant by a start that hands it to that process;
//! - the tree's start lock, held by a start from just after its first write of the record until it
//!   has handed its steps on or ended, and by the prompt verb while it binds or releases steps.
//!
//! None is handed to a program a step runs: every descriptor the engine opens is closed on exec,
//! and the one handed across an exec is marked so again by the process that receives it.

use std::fs::File;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use super::record::Judged;
use crate::files::Lock;

/// The tree's run lock, under the tree's git directory.
const TREE_RUN: &str = "homma/start-run.lock";

/// The tree's queue lock, beside it.
const QUEUE: &str = "homma/start-queue.lock";

/// The tree's start lock, beside them.
const START: &str = "homma/start-start.lock";

/// The clone's run lock, under the common git directory beside the binding record. Its name differs
/// from the tree's, since the clone's own tree has the common directory as its git directory.
const CLONE_RUN: &str = "homma/start-clone-run.lock";

/// Where each of the tree's locks and the clone's run lock lie for one tree.
pub(crate) struct Locks {
    /// The tree's git directory.
    git_dir: PathBuf,
    /// The clone's common git directory.
    common:  PathBuf,
}

/// Whether each of the tree's three locks was free when it was tried, in the order they were
/// tried: the start lock, then the queue lock, then the run lock, the order a tree's steps are
/// handed along, so a run handed on while the probe ran is met at the lock it was handed to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Probe {
    /// The start lock is held: a start's own part runs, or a prompt binds or releases steps.
    pub(crate) start: bool,
    /// The queue lock is held: a process of the tree's steps waits.
    pub(crate) queue: bool,
    /// The run lock is held: a process of the tree's steps runs, or waits for the clone's.
    pub(crate) run:   bool,
}

impl Probe {
    /// Whether no lock of the tree was held: no process will run steps the record owes.
    pub(crate) const fn all_free(self) -> bool {
        !(self.start || self.queue || self.run)
    }
}

impl Locks {
    /// The locks of the tree `tree`.
    pub(crate) fn of(tree: &Judged) -> Self {
        Self {
            git_dir: tree.git_dir().to_path_buf(),
            common:  tree.common_dir().to_path_buf(),
        }
    }

    /// The tree's git directory, the one `HOMMA_START_TREE` names and the clone's run lock's file
    /// names while the tree's process holds it.
    pub(crate) fn git_dir(&self) -> &Path {
        &self.git_dir
    }

    fn tree(&self, name: &str) -> PathBuf {
        self.git_dir.join(name)
    }

    /// Where the clone's run lock lies.
    pub(crate) fn clone_run_path(&self) -> PathBuf {
        self.common.join(CLONE_RUN)
    }

    /// Each of the tree's three locks tried once and let go at once, in the order of [`Probe`],
    /// none taken and none made.
    ///
    /// # Errors
    /// A lock file is there and cannot be opened or locked.
    pub(crate) fn probe(&self) -> Result<Probe> {
        let held = |name: &str| Lock::is_free(&self.tree(name)).map(|free| !free);
        Ok(Probe {
            start: held(START)?,
            queue: held(QUEUE)?,
            run:   held(TREE_RUN)?,
        })
    }

    /// Whether the clone's run lock is held, tried once and let go at once.
    ///
    /// # Errors
    /// Its file is there and cannot be opened or locked.
    pub(crate) fn clone_run_held(&self) -> Result<bool> {
        Lock::is_free(&self.clone_run_path()).map(|free| !free)
    }

    /// The tree's start lock, waited for with no bound.
    ///
    /// # Errors
    /// Its file cannot be made, opened or locked.
    pub(crate) fn start(&self) -> Result<Lock> {
        self.made()?;
        Lock::wait_for(&self.tree(START))
    }

    /// The tree's queue lock by the bounded take of the record's writers, none where it is still
    /// held at its end.
    ///
    /// # Errors
    /// Its file cannot be made, opened or locked.
    pub(crate) fn queue(&self, wait: std::time::Duration) -> Result<Option<Lock>> {
        self.made()?;
        Lock::take_within(&self.tree(QUEUE), wait)
    }

    /// The tree's run lock, waited for with no bound.
    ///
    /// # Errors
    /// Its file cannot be made, opened or locked.
    pub(crate) fn run(&self) -> Result<Lock> {
        self.made()?;
        Lock::wait_for(&self.tree(TREE_RUN))
    }

    /// The clone's run lock, waited for with no bound, with its file.
    ///
    /// # Errors
    /// Its file cannot be made, opened or locked.
    pub(crate) fn clone_run(&self) -> Result<Lock> {
        let path = self.clone_run_path();
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).with_context(|| format!("making {}", dir.display()))?;
        }
        Lock::wait_for(&path)
    }

    /// The clone's run lock tried once, none where another holds it.
    ///
    /// # Errors
    /// Its file cannot be made, opened or locked.
    pub(crate) fn try_clone_run(&self) -> Result<Option<Lock>> {
        let path = self.clone_run_path();
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).with_context(|| format!("making {}", dir.display()))?;
        }
        Lock::take_within(&path, std::time::Duration::ZERO)
    }

    /// The directory of the tree's locks, made where it is not there.
    fn made(&self) -> Result<()> {
        let dir = self.git_dir.join("homma");
        std::fs::create_dir_all(&dir).with_context(|| format!("making {}", dir.display()))
    }
}

/// What the file of the clone's run lock names: the git directory of the tree whose process of the
/// steps holds the lock, and, while a step runs, the group its program leads.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Holder {
    /// The git directory of the holder's tree.
    pub(crate) tree:  PathBuf,
    /// The group of the step that runs, none between steps.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) group: Option<Group>,
}

/// The process group of a step that runs, as the file of the clone's run lock names it: the step,
/// the group's number, the start time of its leader and the boot, so a later reader can tell the
/// leader from a process that took its number after it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Group {
    /// The id of the step whose program leads the group.
    pub(crate) step:    String,
    /// The group's number, which is its leader's process number.
    pub(crate) number:  i32,
    /// The start time of the leader as the system reports it, none where it reports none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) started: Option<u64>,
    /// The system's boot id, none where it reports none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) boot:    Option<String>,
}

/// What a reader finds in the file of the clone's run lock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Named {
    /// No file, or one made and not yet written: it names nothing.
    Nothing,
    /// A file that does not read, half written by a writer the reader did not wait for or torn by a
    /// writer ended in the middle: it names no tree and no group.
    Unread,
    /// What the file names.
    Holder(Holder),
}

impl Holder {
    /// What the file at `path` names, none where it names nothing or does not read.
    pub(crate) fn read(path: &Path) -> Option<Self> {
        match Self::named(path) {
            Named::Holder(holder) => Some(holder),
            Named::Nothing | Named::Unread => None,
        }
    }

    /// What the file at `path` holds. A group numbered 1 or below is none a step's program leads,
    /// since every such program is a child the engine started, so a file naming one does not read.
    pub(crate) fn named(path: &Path) -> Named {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Named::Nothing,
            Err(_) => return Named::Unread,
        };
        if text.is_empty() {
            return Named::Nothing;
        }
        match toml::from_str::<Self>(&text) {
            Ok(holder) if holder.group.as_ref().is_none_or(|g| g.number > 1) => {
                Named::Holder(holder)
            },
            _ => Named::Unread,
        }
    }

    /// This written whole into `file`, the open file the clone's run lock is on, in place: the lock
    /// is on that file, so it cannot be renamed into place. The text is written over the start of
    /// the file and the file then cut to its length, so a writer ended in the middle leaves a file
    /// that does not read or the one before, never an empty one.
    ///
    /// # Errors
    /// The file cannot be written.
    pub(crate) fn write(&self, file: &File) -> Result<()> {
        use std::io::{Seek, Write};
        let text = toml::to_string(self).context("the file of the clone's run lock")?;
        let len = u64::try_from(text.len()).context("the length of the clone's run lock's file")?;
        let mut file = file;
        file.rewind()
            .and_then(|()| file.write_all(text.as_bytes()))
            .and_then(|()| file.set_len(len))
            .and_then(|()| file.flush())
            .context("writing the file of the clone's run lock")
    }
}

/// The open descriptor of `lock`'s file made one a process this one starts receives across its
/// exec, and its number: the hand-over of the queue lock to the process of the steps. The file
/// stays open here until the caller drops it, after the start, and the receiver's descriptor
/// of the same opening holds the lock after that.
///
/// # Errors
/// The descriptor's flags cannot be read or set.
#[cfg(unix)]
pub(crate) fn handed(lock: Lock) -> Result<(File, i32)> {
    use std::os::fd::AsRawFd;
    let file = lock.into_file();
    rustix::io::fcntl_setfd(&file, rustix::io::FdFlags::empty())
        .context("handing the tree's queue lock on")?;
    let fd = file.as_raw_fd();
    Ok((file, fd))
}

/// The descriptor `fd` a start handed this process across its exec taken up, and marked closed on
/// exec again so no program a step runs holds it; none where it is no open descriptor above the
/// three standard ones.
#[cfg(unix)]
pub(crate) fn received(fd: i32) -> Option<File> {
    use std::os::fd::{BorrowedFd, FromRawFd};
    if fd < 3 {
        return None;
    }
    // SAFETY: borrowed only to read its flags, which fails without touching anything where the
    // number is no open descriptor.
    let borrowed = unsafe { BorrowedFd::borrow_raw(fd) };
    rustix::io::fcntl_getfd(borrowed).ok()?;
    // SAFETY: the number is the descriptor the start handed this process across its exec, checked
    // open above, and nothing else in this process owns it, so the file taking it is its one owner.
    let file = unsafe { File::from_raw_fd(fd) };
    rustix::io::fcntl_setfd(&file, rustix::io::FdFlags::CLOEXEC).ok()?;
    Some(file)
}
