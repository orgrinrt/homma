//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! A clone's tree and index as a step found them, so a step that writes, stages and is then
//! refused can put both back, and can tell what it changed from what was there.

use std::io::ErrorKind;
use std::path::Path;

use super::git::{self, StatusEntry};
use super::run::ReleaseError;

/// The status of every file apart, a rename read as the file gone and the file made, and what git
/// ignores, a directory by its own name only where a rule names it.
const EACH_FILE: [&str; 3] = ["--untracked-files=all", "--no-renames", "--ignored=matching"];

/// What git marks a file it does not track with, and one it ignores.
const UNTRACKED: &str = "??";
const IGNORED: &str = "!!";

/// What was at a path before the step.
#[derive(PartialEq, Eq)]
enum Held {
    Bytes(Vec<u8>),
    Nothing,
    /// A link or a directory, which no step of the release writes: it is left as it is.
    NoFile,
}

/// What git said of a clone before a step's first write, and what each file it named held.
pub struct AsFound<'a> {
    root:    &'a Path,
    /// The tree the index held.
    index:   String,
    /// Every file that was changed or new.
    status:  Vec<StatusEntry>,
    /// Every file and directory git ignored, a directory with a slash at its end.
    ignored: Vec<String>,
    held:    Vec<(String, Held)>,
}

impl<'a> AsFound<'a> {
    /// The clone at `root` as it is now, with `beside`, a file git may ignore that the step writes.
    pub fn read(root: &'a Path, beside: Option<&str>) -> Result<Self, ReleaseError> {
        let index = git::staged_tree(root)?;
        let (ignored, status): (Vec<_>, Vec<_>) = git::status_entries(root, &EACH_FILE)?
            .into_iter()
            .partition(|e| e.xy == IGNORED);
        let mut held = Vec::new();
        for entry in &status {
            held.push((entry.path.clone(), at_path(&root.join(&entry.path))?));
        }
        if let Some(path) = beside {
            // a link is written through, so what it names is what is held
            held.push((
                path.to_string(),
                Held::Bytes(std::fs::read(root.join(path))?),
            ));
        }
        Ok(Self {
            root,
            index,
            status,
            ignored: ignored.into_iter().map(|e| e.path).collect(),
            held,
        })
    }

    /// The index brought back to what it held, what is set on an entry the step left alone kept.
    pub fn set_index(&self) -> Result<(), ReleaseError> {
        Ok(git::set_index(self.root, &self.index)?)
    }

    /// The files that are changed or new now and were not when this was read, none git ignored then
    /// among them.
    pub fn changed_since(&self) -> Result<Vec<String>, ReleaseError> {
        Ok(self.gained()?.into_iter().map(|e| e.path).collect())
    }

    /// `done` as it is where the step went through; where it was refused, the refusal once the tree
    /// is put back, with what could not be.
    pub fn unless<T>(&self, done: Result<T, ReleaseError>) -> Result<T, ReleaseError> {
        done.map_err(|refusal| {
            let left = self.put_back();
            if left.is_empty() {
                return refusal;
            }
            ReleaseError::NotAsFound {
                left,
                stopped: Box::new(refusal),
            }
        })
    }

    fn holds(&self, path: &str) -> bool {
        self.held.iter().any(|(p, _)| p == path)
    }

    fn ignored(&self, path: &str) -> bool {
        self.ignored
            .iter()
            .any(|i| path == i || (i.ends_with('/') && path.starts_with(i.as_str())))
    }

    /// What git finds changed or new now.
    fn now(&self) -> Result<Vec<StatusEntry>, ReleaseError> {
        let mut now = git::status_entries(self.root, &EACH_FILE)?;
        now.retain(|e| e.xy != IGNORED);
        Ok(now)
    }

    fn gained(&self) -> Result<Vec<StatusEntry>, ReleaseError> {
        let mut now = self.now()?;
        now.retain(|e| !self.holds(&e.path) && !self.ignored(&e.path));
        Ok(now)
    }

    /// The index and every file as they were, and what could not be brought there, each named: one
    /// that fails does not keep the rest from being put back. Only a file git does not track that
    /// it neither listed nor ignored before is taken away.
    fn put_back(&self) -> Vec<String> {
        let mut left = Vec::new();
        let mut tried = |what: &str, done: Result<(), ReleaseError>| {
            if let Err(why) = done {
                left.push(format!("{what} ({why})"));
            }
        };
        tried("the index", self.set_index());
        for (path, was) in &self.held {
            tried(path, was.put_at(&self.root.join(path)));
        }
        // a file git ignored is told by rules that may be in a tracked file, so those go first
        tried("the files git tracks", self.tracked_from_index());
        match self.gained() {
            Ok(made) => {
                for made in made.iter().filter(|e| e.xy == UNTRACKED) {
                    tried(&made.path, gone(&self.root.join(&made.path)));
                }
            },
            Err(why) => tried("the files the step made", Err(why)),
        }
        match (self.now(), git::staged_tree(self.root)) {
            (Ok(now), Ok(index)) => {
                let differs = |one: &[StatusEntry], other: &[StatusEntry]| -> Vec<String> {
                    one.iter()
                        .filter(|e| !other.contains(e))
                        .map(|e| e.path.clone())
                        .collect()
                };
                for path in [differs(&now, &self.status), differs(&self.status, &now)].concat() {
                    if !left.iter().any(|said| said.starts_with(&path)) {
                        left.push(path);
                    }
                }
                if index != self.index && left.is_empty() {
                    left.push("the index".to_string());
                }
            },
            (now, index) => {
                let why = now.err().or(index.err().map(ReleaseError::from));
                left.extend(why.map(|why| format!("what git says of the tree ({why})")));
            },
        }
        left
    }

    /// Every tracked file that is not as the index holds it, and was, written from it.
    fn tracked_from_index(&self) -> Result<(), ReleaseError> {
        let specs: Vec<String> = self
            .gained()?
            .into_iter()
            .filter(|e| e.xy != UNTRACKED && !e.xy.ends_with(' '))
            .map(|e| git::literal(&e.path))
            .collect();
        if specs.is_empty() {
            return Ok(());
        }
        let specs: Vec<&str> = specs.iter().map(String::as_str).collect();
        Ok(git::from_index(self.root, &specs)?)
    }
}

impl Held {
    /// What was there, at `at` again.
    fn put_at(&self, at: &Path) -> Result<(), ReleaseError> {
        match self {
            Held::Nothing => gone(at),
            Held::Bytes(bytes) if std::fs::read(at).ok().as_ref() != Some(bytes) => {
                if let Some(dir) = at.parent() {
                    std::fs::create_dir_all(dir)?;
                }
                Ok(std::fs::write(at, bytes)?)
            },
            Held::Bytes(_) | Held::NoFile => Ok(()),
        }
    }
}

/// What is at `at`, a link read as itself.
fn at_path(at: &Path) -> Result<Held, ReleaseError> {
    match std::fs::symlink_metadata(at) {
        Ok(there) if there.is_file() => Ok(Held::Bytes(std::fs::read(at)?)),
        Ok(_) => Ok(Held::NoFile),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Held::Nothing),
        Err(e) => Err(e.into()),
    }
}

/// The file at `at` taken away, where there is one.
fn gone(at: &Path) -> Result<(), ReleaseError> {
    match std::fs::remove_file(at) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(e.into()),
        _ => Ok(()),
    }
}
