//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The record of checks passed: one file in the tree's own git directory, beside the start record,
//! that holds for each step with `inputs` whose check passed what that pass rests on. It is the law
//! of the generation record in a file of its own: the step as composed in the one form `homma-org`
//! defines, the engine's revision, the file the check's first item resolves to with the path it
//! was found at, and for each input its size, modification time and inode, a directory taken whole
//! with the listing of every directory under it and the same of every file and directory there, an
//! input that is not there held as absent, and a link held as the link and never followed.
//!
//! Where every one of these is as held, and no entry's modification time is not older than the
//! record's own last write, the check is not run. Any difference runs it, and only a pass is kept:
//! a step whose check did not pass is taken out. Only the process of the steps writes the file, one
//! step at a time under the clone's run lock, so the write is a whole file renamed over the old one.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use homma_org::agents::{Digest, Revision, Stat, listing};
use serde::{Deserialize, Serialize};

use crate::cmd::seat::RecordedStep as Planned;

/// Where the record lies under the tree's own git directory, beside the start record.
const RECORD: &str = "homma/checks-passed.toml";

/// Where the record of checks passed lies for the tree whose git directory is `git_dir`.
pub(crate) fn record_in(git_dir: &Path) -> PathBuf {
    git_dir.join(RECORD)
}

/// A path as last seen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "is", rename_all = "lowercase")]
enum Seen {
    /// There was nothing at the path, so its coming to be is a change.
    Absent,
    /// A file: its size, its modification time and its inode.
    File {
        stat: Stat,
    },
    /// A directory: the same of it, and the names it lists.
    Dir {
        stat:  Stat,
        names: Vec<String>,
    },
    /// A link, held as the link: its own entry and the path it names.
    Link {
        stat: Stat,
        to:   String,
    },
}

impl Seen {
    /// The entry of `path` as it is now, a link not followed.
    fn of(path: &Path) -> Self {
        let Some(stat) = Stat::of_link(path) else {
            return Self::Absent;
        };
        let Ok(meta) = std::fs::symlink_metadata(path) else {
            return Self::Absent;
        };
        if meta.is_symlink() {
            let to = std::fs::read_link(path)
                .map(|t| t.to_string_lossy().into_owned())
                .unwrap_or_default();
            Self::Link {
                stat,
                to,
            }
        } else if meta.is_dir() {
            Self::Dir {
                stat,
                names: listing(path),
            }
        } else {
            Self::File {
                stat,
            }
        }
    }

    /// Whether the entry was modified at or after `written`, so its bytes may have changed within
    /// the tick of the record's own write with nothing here to show it.
    fn touched(&self, written: &Stat) -> bool {
        match self {
            Self::Absent => false,
            Self::File {
                stat,
            }
            | Self::Dir {
                stat,
                ..
            }
            | Self::Link {
                stat,
                ..
            } => stat.not_older_than(written),
        }
    }
}

/// `path` and, under a directory, everything below it, each by its key, the path as the step wrote
/// it and then the names below it joined by `/`.
fn walk(path: &Path, key: &str, out: &mut BTreeMap<String, Seen>) {
    let seen = Seen::of(path);
    let names = match &seen {
        Seen::Dir {
            names,
            ..
        } => names.clone(),
        _ => Vec::new(),
    };
    out.insert(key.to_string(), seen);
    for name in names {
        walk(&path.join(&name), &format!("{key}/{name}"), out);
    }
}

/// The program a check's first item names, found as the check is found: a path as it is where it
/// holds a `/`, from the directory the step runs from, and a bare name on the session's path.
fn found(from: &Path, first: &str) -> Option<PathBuf> {
    let is_file = |p: &PathBuf| std::fs::metadata(p).is_ok_and(|m| m.is_file());
    if first.contains('/') {
        return Some(from.join(first)).filter(is_file);
    }
    std::env::split_paths(&std::env::var_os("PATH")?)
        .map(|dir| from.join(dir).join(first))
        .find(is_file)
}

/// What the pass of one step's check rests on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Held {
    /// The digest of the step as composed, in its one form.
    form:    Digest,
    /// The path the check's program was found at.
    program: String,
    /// The program's file as last seen.
    file:    Seen,
    /// Every input and everything under a directory among them, by key.
    inputs:  BTreeMap<String, Seen>,
}

impl Held {
    /// What the pass of `step`'s check would rest on now, its inputs and its program read from
    /// `from`; none for a step that has no check or no inputs, or whose program is not found.
    fn of(step: &Planned, from: &Path) -> Option<Self> {
        if step.check.is_empty() || step.inputs.is_empty() {
            return None;
        }
        let form = step.form().text().ok()?;
        let program = found(from, step.check.first()?)?;
        let file = Seen::of(&program);
        let mut inputs = BTreeMap::new();
        for input in &step.inputs {
            walk(&from.join(input), input, &mut inputs);
        }
        Some(Self {
            form: Digest::of(form.as_bytes()),
            program: program.to_string_lossy().into_owned(),
            file,
            inputs,
        })
    }

    /// Whether anything held was modified at or after `written`.
    fn touched(&self, written: &Stat) -> bool {
        self.file.touched(written) || self.inputs.values().any(|s| s.touched(written))
    }
}

/// The record: the engine that wrote it and what each kept pass rests on.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Passed {
    /// The revision of the engine that wrote it.
    engine: Revision,
    /// The kept passes, by the step's id.
    steps:  BTreeMap<String, Held>,
}

/// The record at `at` as this engine may read it: none where there is no file, where it does not
/// read, and where another engine's revision wrote it.
fn read(at: &Path) -> Option<Passed> {
    let text = std::fs::read_to_string(at).ok()?;
    let record: Passed = toml::from_str(&text).ok()?;
    (record.engine == Revision::of(crate::cli::VERSION)).then_some(record)
}

/// The record written whole beside its file and renamed over it.
fn write(at: &Path, record: &Passed) -> Result<()> {
    let dir = at
        .parent()
        .context("the record of checks passed has a directory")?;
    std::fs::create_dir_all(dir).with_context(|| format!("making {}", dir.display()))?;
    let text = toml::to_string(record).context("the record of checks passed")?;
    let new = at.with_extension(format!("toml.{}.new", std::process::id()));
    std::fs::write(&new, text).with_context(|| format!("writing {}", new.display()))?;
    std::fs::rename(&new, at).with_context(|| format!("writing {}", at.display()))
}

/// Whether the check of `step` need not run: the record of the tree whose git directory is
/// `git_dir` holds a pass of it, everything the pass rests on is as held, and no entry's
/// modification time is not older than the record's own last write.
pub(super) fn held(git_dir: &Path, step: &Planned, from: &Path) -> bool {
    let at = record_in(git_dir);
    let Some(record) = read(&at) else {
        return false;
    };
    let (Some(was), Some(written), Some(now)) = (
        record.steps.get(&step.id),
        Stat::of(&at),
        Held::of(step, from),
    ) else {
        return false;
    };
    now == *was && !was.touched(&written)
}

/// The pass of `step`'s check kept, as it rests on what `from` holds now; a step that has no
/// inputs or no check keeps none.
///
/// # Errors
/// The record cannot be written.
pub(super) fn keep(git_dir: &Path, step: &Planned, from: &Path) -> Result<()> {
    let Some(now) = Held::of(step, from) else {
        return Ok(());
    };
    let at = record_in(git_dir);
    let mut record = read(&at).unwrap_or_else(|| {
        Passed {
            engine: Revision::of(crate::cli::VERSION),
            steps:  BTreeMap::new(),
        }
    });
    record.steps.insert(step.id.clone(), now);
    write(&at, &record)
}

/// The step `id` taken out of the record, where the record holds it: its check did not pass.
///
/// # Errors
/// The record cannot be written.
pub(super) fn forget(git_dir: &Path, id: &str) -> Result<()> {
    let at = record_in(git_dir);
    let Some(mut record) = read(&at) else {
        return Ok(());
    };
    if record.steps.remove(id).is_none() {
        return Ok(());
    }
    write(&at, &record)
}
