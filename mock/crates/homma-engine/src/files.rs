//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A file written whole while others may read or write it.
//!
//! A writer holds a lock file beside it, created exclusively and retried for a
//! bounded time, and writes to a temporary file of its own in the same
//! directory, renamed over the file. A reader sees the old file or the new one
//! and never a half, and two writers at once both land.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};

/// A lock file, removed when dropped.
#[derive(Debug)]
pub struct Lock(PathBuf);

impl Lock {
    /// Create `path` exclusively, retrying until `wait` is spent. `who` names
    /// the writer that holds such a lock, for the refusal.
    pub fn take(path: PathBuf, wait: Duration, who: &str) -> Result<Self> {
        let start = Instant::now();
        loop {
            match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(_) => return Ok(Self(path)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    if start.elapsed() >= wait {
                        bail!(
                            "{} is held; another {who} is writing, or one died holding it and \
                             the file can be removed",
                            path.display()
                        );
                    }
                    std::thread::sleep(Duration::from_millis(10));
                },
                Err(e) => return Err(e).with_context(|| format!("creating {}", path.display())),
            }
        }
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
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
