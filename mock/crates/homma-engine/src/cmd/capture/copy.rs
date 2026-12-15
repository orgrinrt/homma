//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The capture's own copy of a session's transcript.
//!
//! The harness's file can lose lines, its start most often, inside one
//! machine's life. So every run first brings a copy of its own current from
//! the live file and reads that: the copy's lines in their order, then each
//! complete line of the live file the copy does not hold yet. What the live
//! file lost is then read from the copy as if it had never been lost. The
//! harness's file is never written.
//!
//! A run holds a lock beside the copy for as long as it uses it, so two runs
//! on one session never write over each other, and keeps beside it the
//! warnings it has said, so each is said once.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result};
use serde::Deserialize;

use crate::files::{self, Lock};

/// How long a run waits for another run's lock on the same copy.
pub const LOCK_WAIT: Duration = Duration::from_secs(60);

/// The writer named when the lock is held.
const WRITER: &str = "`homma capture` of this session";

/// A transcript read through its copy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Healed {
    /// The copy brought current: what a run reads.
    pub text:     String,
    /// The lines the copy holds that the live file lacks.
    pub restored: usize,
}

/// The one field two lines are told apart by.
#[derive(Deserialize)]
struct Id {
    uuid: Option<String>,
}

/// What makes two lines the same line: the `uuid` a line carries, and else
/// its text. The harness never rewrites a line, so a line with no `uuid` it
/// can read is the same line wherever its text is the same.
fn key(line: &str) -> String {
    match serde_json::from_str::<Id>(line).ok().and_then(|i| i.uuid) {
        Some(u) => format!("uuid {u}"),
        None => format!("text {line}"),
    }
}

/// The complete lines of `text`: a last line with no newline is still being
/// written.
fn complete(text: &str) -> impl Iterator<Item = &str> {
    text.rfind('\n')
        .map_or("", |i| &text[.. i])
        .split('\n')
        .filter(|l| !l.is_empty())
}

/// `copy` brought current from `live`.
///
/// The copy's lines first, in their order, then every complete line of `live`
/// the copy does not hold. Lines with the same key are counted, so a line
/// written twice stays twice.
pub fn heal(copy: &str, live: &str) -> Healed {
    let mut held: HashMap<String, usize> = HashMap::new();
    let mut text = String::new();
    for l in complete(copy) {
        *held.entry(key(l)).or_default() += 1;
        text.push_str(l);
        text.push('\n');
    }
    for l in complete(live) {
        match held.get_mut(&key(l)) {
            Some(n) if *n > 0 => *n -= 1,
            _ => {
                text.push_str(l);
                text.push('\n');
            },
        }
    }
    Healed {
        text,
        restored: held.values().sum(),
    }
}

/// Where the copy of `session` sits in `dir`.
pub fn path_of(dir: &Path, session: &str) -> PathBuf {
    dir.join(format!("{session}.jsonl"))
}

/// One run's hold on the copy of one session: the lock, taken before the copy
/// is read and released when this is dropped.
#[derive(Debug)]
pub struct Kept {
    dir:     PathBuf,
    session: String,
    _lock:   Lock,
}

impl Kept {
    /// Take the copy of `session` in `dir`, waiting up to `wait` for a run
    /// holding it. A directory this makes gets a `.gitignore` of `*`, so no
    /// repository it sits in commits the copies.
    pub fn take(dir: &Path, session: &str, wait: Duration) -> Result<Self> {
        if !dir.exists() {
            make_ignored(dir)?;
        }
        let lock = Lock::take(dir.join(format!("{session}.jsonl.lock")), wait, WRITER)?;
        Ok(Self {
            dir:     dir.to_path_buf(),
            session: session.to_string(),
            _lock:   lock,
        })
    }

    /// The copy brought current from `live`, written back when it moved.
    pub fn heal(&self, live: &str) -> Result<Healed> {
        let at = path_of(&self.dir, &self.session);
        let copy = read_or_empty(&at)?;
        let healed = heal(&copy, live);
        if healed.text != copy {
            files::write_atomic(
                &self.dir,
                &format!("{}.jsonl", self.session),
                &at,
                &healed.text,
            )?;
        }
        Ok(healed)
    }

    /// The warnings of `these` not said before for this session, in their
    /// order; they are noted as said.
    pub fn unsaid(&self, these: Vec<String>) -> Result<Vec<String>> {
        let name = format!("{}.said", self.session);
        let at = self.dir.join(&name);
        let before = read_or_empty(&at)?;
        let said: HashSet<&str> = before.lines().collect();
        // One line each, as they are kept.
        let fresh: Vec<String> = these
            .into_iter()
            .map(|w| w.replace('\n', " "))
            .filter(|w| !said.contains(w.as_str()))
            .collect();
        if !fresh.is_empty() {
            let mut all = before.clone();
            for w in &fresh {
                all.push_str(w);
                all.push('\n');
            }
            files::write_atomic(&self.dir, &name, &at, &all)?;
        }
        Ok(fresh)
    }
}

/// Make `dir` whole with a `.gitignore` of `*` in it: under a temporary name
/// beside it, renamed into place, so it never exists without the file. Where
/// another run made it first, that one stands and this one's is taken away.
fn make_ignored(dir: &Path) -> Result<()> {
    let (Some(parent), Some(name)) = (dir.parent(), dir.file_name()) else {
        anyhow::bail!("{} names no directory to make", dir.display());
    };
    std::fs::create_dir_all(parent).with_context(|| format!("making {}", parent.display()))?;
    // The process and a count within it name the making, which no lock covers.
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let making = parent.join(format!(
        ".{}.{}.{n}.making",
        name.to_string_lossy(),
        std::process::id()
    ));
    std::fs::create_dir(&making).with_context(|| format!("making {}", making.display()))?;
    let ignore = making.join(".gitignore");
    std::fs::write(&ignore, "*\n").with_context(|| format!("writing {}", ignore.display()))?;
    if let Err(e) = std::fs::rename(&making, dir) {
        let _ = std::fs::remove_dir_all(&making);
        if !dir.is_dir() {
            return Err(e).with_context(|| format!("making {}", dir.display()));
        }
    }
    Ok(())
}

fn read_or_empty(at: &Path) -> Result<String> {
    match std::fs::read_to_string(at) {
        Ok(t) => Ok(t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(e).with_context(|| format!("reading {}", at.display())),
    }
}
