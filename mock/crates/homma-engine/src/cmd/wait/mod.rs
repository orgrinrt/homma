//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma wait`: one call that blocks until one named thing is so, for at most a time.
//!
//! A thing is a lock, a process by its number, or a file. A command line is none, so a waiter whose
//! own words hold the awaited name has nothing to find itself by.

use std::fs::Metadata;
use std::io::{ErrorKind, Write as _};
use std::path::Path;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use homma_api::WaitConfig;
use homma_core::Config;
use serde::Serialize;

use crate::cli::values::ProcessId;
use crate::cmd::Outcome;
use crate::cmd::more::{self, Answer, Cut};
use crate::files::Lock;

#[cfg(unix)]
mod process;

/// How often a wait looks at what does not wake it.
#[derive(Debug, Clone, Copy)]
struct Pace {
    /// Between two looks.
    poll:  Duration,
    /// Before the look at a lock found held at the limit, since what held it may have been another's
    /// look.
    again: Duration,
}

impl Pace {
    /// A look every `poll`, and at a held lock once more ten milliseconds after the limit.
    const fn of(poll: Duration) -> Self {
        Self {
            poll,
            again: Duration::from_millis(10),
        }
    }
}

/// What a path is waited on for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sought {
    /// No process holds the system's lock on what is there.
    Free,
    /// A file is there.
    There,
    /// Nothing has the name.
    Gone,
}

/// What a wait is on.
#[derive(Debug, Clone, Copy)]
pub enum Awaited<'a> {
    /// The process of this number, until it has ended.
    Process(ProcessId),
    /// What is at this path.
    At(Sought, &'a Path),
}

/// How a wait came to its end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct End {
    /// Whether the thing came, and not the limit.
    came:  bool,
    /// Whether there was anything to wait on when the wait began. A file that is to come always is.
    found: bool,
}

/// What is at `path`, asked of it by `ask`, none where nothing is.
fn look(path: &Path, ask: fn(&Path) -> std::io::Result<Metadata>) -> Result<Option<Metadata>> {
    match ask(path) {
        Ok(there) => Ok(Some(there)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e).with_context(|| format!("looking for {}", path.display())),
    }
}

impl Sought {
    /// Whether `path` is so now, and whether there is anything there to wait on.
    fn now(self, path: &Path) -> Result<End> {
        let (came, found) = match self {
            Self::Free => {
                match look(path, |path| std::fs::metadata(path))? {
                    None => (true, false),
                    // opening anything else may never end
                    Some(there) if there.is_file() || there.is_dir() => {
                        (Lock::is_free(path)?, true)
                    },
                    Some(_) => {
                        bail!(
                            "{} is no file and no directory, so nothing locks it",
                            path.display()
                        )
                    },
                }
            },
            Self::There => (look(path, |path| std::fs::metadata(path))?.is_some(), true),
            Self::Gone => {
                let there = look(path, |path| std::fs::symlink_metadata(path))?.is_some();
                (!there, there)
            },
        };
        Ok(End {
            came,
            found,
        })
    }

    /// Block until `path` is so, for at most `limit`, and look once more at the limit.
    fn wait(self, path: &Path, limit: Duration, pace: Pace) -> Result<End> {
        let start = Instant::now();
        let left = || limit.saturating_sub(start.elapsed());
        let first = self.now(path)?;
        let mut last = first;
        while !last.came && !left().is_zero() {
            std::thread::sleep(pace.poll.min(left()));
            last = self.now(path)?;
        }
        if !last.came && self == Self::Free {
            std::thread::sleep(pace.again);
            last = self.now(path)?;
        }
        Ok(End {
            came:  last.came,
            found: first.found,
        })
    }
}

impl Awaited<'_> {
    /// What it is on, by its flag, and the name it was given.
    fn named(&self) -> (&'static str, String) {
        match self {
            Self::Process(pid) => ("pid", pid.to_string()),
            Self::At(sought, path) => {
                let flag = match sought {
                    Sought::Free => "lock",
                    Sought::There => "file",
                    Sought::Gone => "gone",
                };
                (flag, path.display().to_string())
            },
        }
    }

    /// The line that says how a wait on it came to its end after `seconds`.
    fn line(&self, end: End, seconds: u64) -> String {
        let (_, name) = self.named();
        let so = match (self, end.came) {
            (Self::Process(_), true) if !end.found => {
                return format!("no process has the number {name}");
            },
            (Self::At(Sought::Free, _), true) if !end.found => {
                return format!("{name} is not there, so nobody holds it");
            },
            (Self::At(Sought::Gone, _), true) if !end.found => {
                return format!("{name} was not there");
            },
            (Self::Process(_), true) => "has ended",
            (Self::Process(_), false) => "still runs",
            (Self::At(Sought::Free, _), true) => "is free",
            (Self::At(Sought::Free, _), false) => "is still held",
            (Self::At(Sought::There, _), true) => "is there",
            (Self::At(Sought::There, _), false) => "is not there",
            (Self::At(Sought::Gone, _), true) => "is gone",
            (Self::At(Sought::Gone, _), false) => "is still there",
        };
        format!("{name} {so} after {seconds}s")
    }

    /// Block until it is so, for at most `limit`.
    fn wait(&self, limit: Duration, pace: Pace) -> Result<End> {
        match self {
            Self::At(sought, path) => sought.wait(path, limit, pace),
            #[cfg(unix)]
            Self::Process(pid) => ended(*pid, limit, pace),
            #[cfg(not(unix))]
            Self::Process(never) => match *never {},
        }
    }
}

/// Block until the process of the number `pid` has ended, for at most `limit`.
#[cfg(unix)]
fn ended(pid: ProcessId, limit: Duration, pace: Pace) -> Result<End> {
    let start = Instant::now();
    let left = || limit.saturating_sub(start.elapsed());
    let Some(process) = process::Process::of(pid)? else {
        return Ok(End {
            came:  true,
            found: false,
        });
    };
    loop {
        let came = process.ended_within(left(), pace.poll)?;
        if came || left().is_zero() {
            return Ok(End {
                came,
                found: true,
            });
        }
    }
}

/// The answer under `--output json`.
#[derive(Debug, Serialize)]
struct Document {
    on:      &'static str,
    name:    String,
    came:    bool,
    found:   bool,
    seconds: u64,
}

/// The `[wait]` table of `cfg`, its defaults where there is no manifest or no table.
fn settings(cfg: Option<&Config>) -> Result<WaitConfig> {
    match cfg.and_then(|cfg| cfg.wait.as_ref()) {
        Some(table) => table.clone().try_into().context("reading `[wait]`"),
        None => Ok(WaitConfig::default()),
    }
}

/// `homma wait`: block on `on` for at most `limit` seconds, the table's where none is given,
/// answered through the frame of the workspace at `root`.
///
/// # Errors
/// The thing cannot be looked at, a table does not read, or standard output cannot be written.
pub fn run(
    root: &Path,
    cfg: Option<&Config>,
    on: Awaited<'_>,
    limit: Option<u32>,
    json: bool,
) -> Result<Outcome> {
    let (more, table) = (more::settings(cfg)?, settings(cfg)?);
    let limit = Duration::from_secs(limit.map_or(table.limit_seconds, u64::from));
    let start = Instant::now();
    let end = on.wait(
        limit,
        Pace::of(Duration::from_millis(table.poll_millis.get())),
    )?;
    let seconds = start.elapsed().as_secs();
    let line = on.line(end, seconds);
    if json {
        let (kind, name) = on.named();
        let document = Document {
            on: kind,
            name,
            came: end.came,
            found: end.found,
            seconds,
        };
        let text = serde_json::to_string_pretty(&document)? + "\n";
        more::said(root, &more, Cut::Never, &Answer::of(text))?;
    } else if end.came {
        more::said(root, &more, Cut::Never, &Answer::of(line + "\n"))?;
    } else {
        // the exit says it too, to a caller that has closed the stream
        let _ = writeln!(std::io::stderr(), "homma: {line}");
    }
    Ok(if end.came { Outcome::Ok } else { Outcome::Exit(1) })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Mutation that fails it: a lock found held at the limit told as held with no second look, which
    // another wait's look is enough for.
    #[test]
    fn a_lock_held_at_the_limit_is_looked_at_once_more() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lock");
        let held = std::fs::File::create(&path).unwrap();
        held.lock().unwrap();
        let let_go = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(300));
            drop(held);
        });
        let pace = Pace {
            again: Duration::from_secs(3),
            ..Pace::of(Duration::from_millis(1))
        };
        let end = Sought::Free.wait(&path, Duration::ZERO, pace).unwrap();
        assert!(end.came);
        let_go.join().unwrap();
    }
}
