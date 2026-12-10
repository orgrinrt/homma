//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A file written whole while others may read or write it.
//!
//! A writer holds the operating system's lock on a file beside it, retried for
//! a bounded time, and writes to a temporary file of its own in the same
//! directory, renamed over the file. A reader sees the old file or the new one
//! and never a half, and two writers at once both land.
//!
//! The lock is the system's on the open file, so it ends with the process that
//! holds it however that process ends, and a writer killed while holding it
//! blocks nobody after it. The lock's file is never removed: a writer removing
//! it could leave a waiter holding a lock on a file nobody else can see while a
//! third makes a new one.

use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};

/// The refusal of a platform that gives no lock on a directory: no writer of a place can write
/// there, which a start says and goes on over.
#[derive(Debug)]
pub struct NoDirectoryLock {
    line: String,
}

impl NoDirectoryLock {
    /// The refusal for `dir`, written by `who`, on the platform this runs on. Made only where
    /// there is no lock to take, and by the test that tells it from any other refusal.
    #[cfg(any(not(unix), test))]
    pub fn of(dir: &Path, who: &str) -> Self {
        Self {
            line: format!(
                "{} is not written: the {who} locks a place's directory, and {} gives no lock on a \
                 directory",
                dir.display(),
                std::env::consts::OS
            ),
        }
    }
}

impl std::fmt::Display for NoDirectoryLock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.line)
    }
}

impl std::error::Error for NoDirectoryLock {}

/// The system's lock on a file, held until this is dropped or the process
/// ends.
#[derive(Debug)]
pub struct Lock {
    _held: File,
}

impl Lock {
    /// Lock `path`, made empty where it is not there, retrying until `wait`
    /// is spent. `who` names the writer that holds such a lock, for the
    /// refusal.
    pub fn take(path: PathBuf, wait: Duration, who: &str) -> Result<Self> {
        let file = File::options()
            .write(true)
            .create(true)
            .truncate(false)
            .open(&path)
            .with_context(|| format!("opening {}", path.display()))?;
        Self::held(file, &path, wait, who)
    }

    /// Lock the directory `dir` through a handle of it, made first by `make`
    /// where it is not there, retrying until `wait` is spent, so nothing is
    /// made beside what the holder writes. Where the platform opens no
    /// directory as a file, there is no such lock, and the refusal names the
    /// platform before anything is made.
    #[cfg(unix)]
    pub fn on_dir(
        dir: &Path,
        wait: Duration,
        who: &str,
        make: impl FnOnce() -> Result<()>,
    ) -> Result<Self> {
        if !dir.is_dir() {
            make()?;
        }
        let handle = File::open(dir).with_context(|| format!("opening {}", dir.display()))?;
        Self::held(handle, dir, wait, who)
    }

    /// The refusal of a platform that gives no lock on a directory, made
    /// before anything is.
    #[cfg(not(unix))]
    pub fn on_dir(
        dir: &Path,
        _wait: Duration,
        who: &str,
        _make: impl FnOnce() -> Result<()>,
    ) -> Result<Self> {
        Err(NoDirectoryLock::of(dir, who).into())
    }

    /// The lock on the open `file` at `path`, retried until `wait` is spent.
    fn held(file: File, path: &Path, wait: Duration, who: &str) -> Result<Self> {
        let start = Instant::now();
        loop {
            match file.try_lock() {
                Ok(()) => {
                    return Ok(Self {
                        _held: file,
                    });
                },
                Err(TryLockError::WouldBlock) => {
                    if start.elapsed() >= wait {
                        bail!(
                            "{} is held; another {who} is writing, and its lock ends with it",
                            path.display()
                        );
                    }
                    std::thread::sleep(Duration::from_millis(10));
                },
                Err(TryLockError::Error(e)) => {
                    return Err(e).with_context(|| format!("locking {}", path.display()));
                },
            }
        }
    }
}

/// Write `text` to a temporary file of this writer's own in `dir`, named after
/// `name` and the process, which [`commit`] renames into place. Writers of one
/// file hold its [`Lock`], so within a process one writes at a time, and no
/// two processes share a name.
pub fn stage(dir: &Path, name: &str, text: &str) -> Result<PathBuf> {
    let tmp = dir.join(format!("{name}.{}.tmp", std::process::id()));
    std::fs::write(&tmp, text).with_context(|| format!("writing {}", tmp.display()))?;
    Ok(tmp)
}

/// Rename a staged file over `path`, removing it where that fails.
pub fn commit(tmp: &Path, path: &Path) -> Result<()> {
    std::fs::rename(tmp, path).with_context(|| {
        let _ = std::fs::remove_file(tmp);
        format!("replacing {}", path.display())
    })
}

/// Write `text` over `path` through a temporary file in `dir` named after `name`.
pub fn write_atomic(dir: &Path, name: &str, path: &Path, text: &str) -> Result<()> {
    commit(&stage(dir, name, text)?, path)
}

#[cfg(test)]
#[path = "files_tests.rs"]
mod tests;
