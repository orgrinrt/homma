//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Where the rest of an answer is kept: a file named by its number under `homma/more/` in the common
//! git directory of the workspace root's repository, which every worktree of a clone shares.
//!
//! A number is the next of one count, the file `next`. The count is read, the entry made and the
//! count written back under an exclusive lock of the file `lock`, so no number is given twice while
//! the store stands, and what is past its time or over the store's size is taken away under the same
//! lock.

use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// The file that holds the count.
const NEXT: &str = "next";
/// The file a call holds locked while it counts and writes.
const LOCK: &str = "lock";
/// A new store's count starts at a number drawn from this one, over [`DRAWN_SPAN`] numbers.
const DRAWN_FROM: u64 = 100;
/// How many numbers a new store's first is drawn among: 100 to 999.
const DRAWN_SPAN: u64 = 900;

/// How long and how much is kept.
#[derive(Clone, Copy, Debug)]
pub struct Bounds {
    /// An entry written longer ago than this is taken away.
    pub expire:    Duration,
    /// The entries longest unwritten are taken away until the whole is at most this.
    pub max_bytes: u64,
}

/// The store of one clone.
#[derive(Clone, Debug)]
pub struct Store {
    dir: PathBuf,
}

impl Store {
    /// The store under `dir`, made as it is first written.
    #[must_use]
    pub const fn at(dir: PathBuf) -> Self {
        Self {
            dir,
        }
    }

    /// The store of the repository at `root`.
    ///
    /// # Errors
    /// Git's words where `root` is not in a repository.
    pub fn of_workspace(root: &Path) -> Result<Self, String> {
        crate::cmd::util::homma_common_dir(root, "more").map(Self::at)
    }

    /// Keep `text` and give the number it is kept under, taking away first what `bounds` no longer
    /// keeps at `now`.
    ///
    /// # Errors
    /// Why the store could not be written.
    pub fn keep(&self, text: &str, now: SystemTime, bounds: Bounds) -> Result<u64, String> {
        let said = |what: &Path, e: std::io::Error| format!("{}: {e}", what.display());
        fs::create_dir_all(&self.dir).map_err(|e| said(&self.dir, e))?;
        let lock_path = self.dir.join(LOCK);
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&lock_path)
            .map_err(|e| said(&lock_path, e))?;
        lock.lock().map_err(|e| said(&lock_path, e))?;
        let room = bounds.max_bytes.saturating_sub(text.len() as u64);
        self.sweep(now, bounds.expire, room);
        let mut n = self.count(now);
        let entry = loop {
            let path = self.dir.join(n.to_string());
            match OpenOptions::new().create_new(true).write(true).open(&path) {
                Ok(file) => break (file, path),
                // An entry the count did not know of: the count is behind, and goes past it.
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => n += 1,
                Err(e) => return Err(said(&path, e)),
            }
        };
        let (mut file, path) = entry;
        file.write_all(text.as_bytes())
            .map_err(|e| said(&path, e))?;
        let next = self.dir.join(NEXT);
        // Written beside and renamed over, so a count is never read half written.
        let beside = self.dir.join(format!(".{NEXT}.{}", std::process::id()));
        fs::write(&beside, (n + 1).to_string()).map_err(|e| said(&beside, e))?;
        fs::rename(&beside, &next).map_err(|e| said(&next, e))?;
        drop(lock);
        Ok(n)
    }

    /// What is kept under `n`, nothing where no entry is.
    ///
    /// # Errors
    /// Why the entry that is there could not be read.
    pub fn kept(&self, n: u64) -> Result<Option<String>, String> {
        let path = self.dir.join(n.to_string());
        match fs::read_to_string(&path) {
            Ok(text) => Ok(Some(text)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(format!("{}: {e}", path.display())),
        }
    }

    /// The number the next entry takes: the count where it reads, never at or under an entry that
    /// is there; above the highest entry where it does not read; and for a store that holds
    /// neither, a number drawn from the time, so two stores seldom hold the same small number.
    fn count(&self, now: SystemTime) -> u64 {
        let highest = self.entries().into_iter().map(|e| e.number).max();
        let read: Option<u64> = fs::read_to_string(self.dir.join(NEXT))
            .ok()
            .and_then(|text| text.trim().parse().ok());
        match (read, highest) {
            (Some(count), Some(highest)) => count.max(highest + 1),
            (Some(count), None) => count,
            (None, Some(highest)) => highest + 1,
            (None, None) => {
                let nanos = now
                    .duration_since(UNIX_EPOCH)
                    .map_or(0, |since| u64::from(since.subsec_nanos()));
                DRAWN_FROM + nanos % DRAWN_SPAN
            },
        }
    }

    /// Every entry of the store: a file whose name is a number.
    fn entries(&self) -> Vec<Entry> {
        let Ok(read) = fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        read.flatten()
            .filter_map(|e| {
                let number: u64 = e.file_name().to_str()?.parse().ok()?;
                let meta = e.metadata().ok()?;
                meta.is_file().then(|| {
                    Entry {
                        written: meta.modified().unwrap_or(UNIX_EPOCH),
                        number,
                        bytes: meta.len(),
                        path: e.path(),
                    }
                })
            })
            .collect()
    }

    /// Take away every entry written more than `expire` before `now`, then the longest unwritten,
    /// the lowest number first among those of one time, until the whole is at most `max_bytes`. An
    /// entry that cannot be removed is left where it is.
    fn sweep(&self, now: SystemTime, expire: Duration, max_bytes: u64) {
        let mut kept: Vec<Entry> = Vec::new();
        for entry in self.entries() {
            if now
                .duration_since(entry.written)
                .is_ok_and(|age| age > expire)
            {
                let _ = fs::remove_file(&entry.path);
            } else {
                kept.push(entry);
            }
        }
        let mut total: u64 = kept.iter().map(|e| e.bytes).sum();
        kept.sort();
        for entry in kept {
            if total <= max_bytes {
                break;
            }
            if fs::remove_file(&entry.path).is_ok() {
                total -= entry.bytes;
            }
        }
    }
}

/// An entry of the store, ordered by when it was written and then by its number.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Entry {
    written: SystemTime,
    number:  u64,
    bytes:   u64,
    path:    PathBuf,
}

#[cfg(test)]
#[path = "store_tests.rs"]
mod tests;
