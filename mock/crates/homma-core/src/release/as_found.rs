//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! A clone's tree and index as a step found them, so a step that writes, stages and is then
//! refused can put both back.

use std::io::ErrorKind;
use std::path::Path;

use super::git;
use super::run::ReleaseError;

/// The status of every file apart, a rename read as the file gone and the file made.
const EACH_FILE: [&str; 2] = ["--untracked-files=all", "--no-renames"];

/// What was at a path before the step.
#[derive(PartialEq, Eq)]
enum Held {
    Bytes(Vec<u8>),
    Nothing,
    /// A link or a directory, which no step of the release writes: it is left as it is.
    NoFile,
}

/// What the index held, and what each file held that git found changed or new.
pub struct AsFound<'a> {
    root:  &'a Path,
    /// The tree the index held.
    index: String,
    held:  Vec<(String, Held)>,
}

impl<'a> AsFound<'a> {
    /// The clone at `root` as it is now, with the files `beside` that git may ignore looked at too.
    pub fn read(root: &'a Path, beside: &[String]) -> Result<Self, ReleaseError> {
        let index = git::staged_tree(root)?;
        let mut held = Vec::new();
        for path in changed(root)?.iter().chain(beside) {
            held.push((path.clone(), at_path(&root.join(path))?));
        }
        Ok(Self {
            root,
            index,
            held,
        })
    }

    /// The files git finds changed or new now and did not when this was read.
    pub fn changed_since(&self) -> Result<Vec<String>, ReleaseError> {
        let mut now = changed(self.root)?;
        now.retain(|p| !self.holds(p));
        Ok(now)
    }

    /// `done` as it is where the step went through; where it was refused, the refusal once the tree
    /// is put back, and both where it could not be.
    pub fn unless<T>(&self, done: Result<T, ReleaseError>) -> Result<T, ReleaseError> {
        done.map_err(|refusal| {
            match self.put_back() {
                Ok(()) => refusal,
                Err(why) => {
                    ReleaseError::NotAsFound {
                        why:     why.to_string(),
                        stopped: Box::new(refusal),
                    }
                },
            }
        })
    }

    fn holds(&self, path: &str) -> bool {
        self.held.iter().any(|(p, _)| p == path)
    }

    /// The index and every file as they were. The files git tracks go first, what it ignores being
    /// read off some of them, so a file it ignored before the step is not taken for one the step
    /// made.
    fn put_back(&self) -> Result<(), ReleaseError> {
        git::set_index(self.root, &self.index)?;
        for (path, was) in &self.held {
            let at = self.root.join(path);
            match was {
                Held::Bytes(bytes) if at_path(&at)? != *was => {
                    if let Some(dir) = at.parent() {
                        std::fs::create_dir_all(dir)?;
                    }
                    std::fs::write(&at, bytes)?;
                },
                Held::Nothing => gone(&at)?,
                Held::Bytes(_) | Held::NoFile => {},
            }
        }
        let tracked: Vec<String> = git::modified(self.root)?
            .into_iter()
            .filter(|p| !self.holds(p))
            .map(|p| git::literal(&p))
            .collect();
        if !tracked.is_empty() {
            let tracked: Vec<&str> = tracked.iter().map(String::as_str).collect();
            git::from_index(self.root, &tracked)?;
        }
        for made in self.changed_since()? {
            gone(&self.root.join(made))?;
        }
        Ok(())
    }
}

/// Every file git finds changed or new.
fn changed(root: &Path) -> Result<Vec<String>, ReleaseError> {
    Ok(git::status_entries(root, &EACH_FILE)?
        .into_iter()
        .map(|e| e.path)
        .collect())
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
