//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! A clone's tree and index as a step found them, so a step that writes, stages and is then
//! refused can put both back, and can tell what it changed from what was there.

use std::fs::Permissions;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use super::git::{self, StatusEntry};
use super::run::ReleaseError;

/// The status of every file apart, a rename read as the file gone and the file made, and what git
/// ignores, a directory by its own name only where a rule names it.
const EACH_FILE: [&str; 3] = ["--untracked-files=all", "--no-renames", "--ignored=matching"];

/// What git marks a file it does not track with, and one it ignores.
const UNTRACKED: &str = "??";
const IGNORED: &str = "!!";

/// What git marks a file with that the index names as one to be added, and holds nothing of.
const INTENDED: &str = " A";

/// What the index is called where it is named among what is not as it was.
const INDEX: &str = "the index";

/// What was at a path before the step.
#[derive(PartialEq, Eq)]
enum Held {
    /// A file, with its mode.
    File(Vec<u8>, Permissions),
    Nothing,
    /// A link to there, which no step of the release makes: it is not made again and is named where
    /// it is another.
    Link(PathBuf),
    /// A directory, a repository of its own.
    Directory,
}

/// Something that could not be put back: its path, or what it is, and why where that is known.
type Left = (String, Option<String>);

/// What git said of a clone before a step's first write, and what each file it named held.
pub struct AsFound<'a> {
    root:    &'a Path,
    /// The commit that was checked out, and the branch.
    head:    (String, Option<String>),
    /// What was under way, a merge say, in git's word for it.
    begun:   Option<&'static str>,
    /// The tree the index held.
    index:   String,
    /// Every file that was changed or new.
    status:  Vec<StatusEntry>,
    /// Every file and directory git ignored, a directory with a slash at its end.
    ignored: Vec<String>,
    /// Every tracked file git was told to pass over a change in.
    passed:  Vec<String>,
    held:    Vec<(String, Held)>,
}

impl<'a> AsFound<'a> {
    /// The clone at `root` as it is now, with `beside`, a file git may ignore that the step writes.
    pub fn read(root: &'a Path, beside: Option<&str>) -> Result<Self, ReleaseError> {
        let index = git::staged_tree(root)?;
        let (ignored, status): (Vec<_>, Vec<_>) = git::status_entries(root, &EACH_FILE)?
            .into_iter()
            .partition(|e| e.xy == IGNORED);
        // an edit git is told to pass over is listed nowhere, so those files are held as well
        let passed = git::passed_over(root, &[])?;
        let listed = status.iter().map(|e| &e.path);
        let mut held = Vec::new();
        for path in listed.chain(&passed) {
            held.push((path.clone(), at_path(&root.join(path))?));
        }
        if let Some(path) = beside {
            // a link is written through, so what it names is what is held
            let at = root.join(path).canonicalize()?;
            held.push((at.to_string_lossy().into_owned(), at_path(&at)?));
        }
        Ok(Self {
            root,
            head: checked_out(root)?,
            begun: git::under_way(root),
            index,
            status,
            passed,
            ignored: ignored.into_iter().map(|e| e.path).collect(),
            held,
        })
    }

    /// The index brought back to what it held, what is set on an entry the step left alone kept. A
    /// file that is not there now cannot be named as one to be added.
    pub fn set_index(&self) -> Result<(), ReleaseError> {
        git::set_index(self.root, &self.index)?;
        // the tree of an index holds nothing of an entry that is only meant to be added
        let intended: Vec<String> = self
            .status
            .iter()
            .filter(|e| e.xy == INTENDED && self.root.join(&e.path).symlink_metadata().is_ok())
            .map(|e| git::literal(&e.path))
            .collect();
        if intended.is_empty() {
            return Ok(());
        }
        let intended: Vec<&str> = intended.iter().map(String::as_str).collect();
        Ok(git::intend_to_add(self.root, &intended)?)
    }

    /// The files that are changed or new now and were not when this was read, none git ignored or was
    /// told to pass over then among them.
    pub fn changed_since(&self) -> Result<Vec<String>, ReleaseError> {
        Ok(self.gained()?.into_iter().map(|e| e.path).collect())
    }

    /// `done` as it is where the step went through; where it was refused, the refusal once the tree
    /// is put back, with what could not be that the refusal does not say itself.
    pub fn unless<T>(&self, done: Result<T, ReleaseError>) -> Result<T, ReleaseError> {
        done.map_err(|refusal| {
            let mut left = self.put_back();
            if let ReleaseError::PreReleaseLeft {
                left: said,
                ..
            } = &refusal
            {
                left.retain(|(what, _)| what != said);
            }
            if left.is_empty() {
                return refusal;
            }
            let said = |(what, why): Left| {
                match why {
                    Some(why) => format!("{what} ({why})"),
                    None => what,
                }
            };
            ReleaseError::NotAsFound {
                left:    left.into_iter().map(said).collect(),
                stopped: Box::new(refusal),
            }
        })
    }

    /// How the commit checked out moved since this was read, or none where it did not.
    pub fn moved(&self) -> Result<Option<String>, ReleaseError> {
        let now = checked_out(self.root)?;
        let named = |(sha, branch): &(String, Option<String>)| {
            format!("{sha} on {}", branch.as_deref().unwrap_or("no branch"))
        };
        Ok((now != self.head).then(|| {
            // a reset where another branch is checked out would take the commit off that one
            let back = match &self.head {
                (_, branch) if *branch == now.1 => format!("reset --soft {}", self.head.0),
                (_, Some(branch)) => format!("switch {branch}"),
                (sha, None) => format!("switch --detach {sha}"),
            };
            format!(
                "the commit checked out was {} and is {}; `git {back}` goes back",
                named(&self.head),
                named(&now),
            )
        }))
    }

    /// What is under way now that was not when this was read, in git's word for it.
    pub fn begun(&self) -> Option<&'static str> {
        git::under_way(self.root).filter(|_| self.begun.is_none())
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
        now.retain(|e| {
            // a tracked file may lie in a directory git ignores
            let ignored = e.xy == UNTRACKED && self.ignored(&e.path);
            !(self.holds(&e.path) || self.passed.contains(&e.path) || ignored)
        });
        Ok(now)
    }

    /// The index and every file as they were, and what could not be brought there, each named: one
    /// that fails does not keep the rest from being put back. Only a file git does not track that
    /// it neither listed nor ignored before is taken away.
    fn put_back(&self) -> Vec<Left> {
        let mut left: Vec<Left> = Vec::new();
        let mut tried = |what: &str, done: Result<(), ReleaseError>| {
            if let Err(why) = done {
                left.push((what.to_string(), Some(why.to_string())));
            }
        };
        if let Some(what) = self.begun() {
            let forgotten = git::forget_begun(self.root, what);
            tried(&under_way(what), forgotten.map_err(ReleaseError::from));
        }
        for (path, was) in &self.held {
            tried(path, was.put_at(&self.root.join(path)));
        }
        // after the files, since an entry that is meant to be added is made of one that is there
        tried(INDEX, self.set_index());
        // a file git ignored is told by rules that may be in a tracked file, so those go first
        match self.gained() {
            Ok(changed) => {
                let tracked: Vec<&str> = changed
                    .iter()
                    .filter(|e| e.xy != UNTRACKED && !e.xy.ends_with(' '))
                    .map(|e| e.path.as_str())
                    .collect();
                if self.write_tracked(&tracked).is_err() {
                    // one that git cannot be asked for by name fails them all
                    for path in tracked {
                        tried(path, self.write_tracked(&[path]));
                    }
                }
            },
            Err(why) => tried("the files git tracks", Err(why)),
        }
        match self.gained() {
            Ok(made) => {
                for made in made.iter().filter(|e| e.xy == UNTRACKED) {
                    tried(&made.path, gone(&self.root.join(&made.path)));
                }
            },
            Err(why) => tried("the files the step made", Err(why)),
        }
        match self.differs() {
            Ok(differs) => {
                for what in differs {
                    if !left.iter().any(|(named, _)| *named == what) {
                        left.push((what, None));
                    }
                }
            },
            Err(why) => left.push(("what git says of the tree".into(), Some(why.to_string()))),
        }
        left
    }

    /// Everything that does not read as it did: each path, the index and the commit checked out.
    fn differs(&self) -> Result<Vec<String>, ReleaseError> {
        let now = self.now()?;
        let apart = |one: &[StatusEntry], other: &[StatusEntry]| -> Vec<String> {
            one.iter()
                .filter(|e| !other.contains(e))
                .map(|e| e.path.clone())
                .collect()
        };
        let mut out = [apart(&now, &self.status), apart(&self.status, &now)].concat();
        out.dedup();
        if git::staged_tree(self.root)? != self.index {
            out.push(INDEX.to_string());
        }
        let passed = git::passed_over(self.root, &[])?;
        for path in self.passed.iter().filter(|p| !passed.contains(p)) {
            out.push(format!("{path}, which git no longer is told to pass over"));
        }
        out.extend(self.begun().map(under_way));
        out.extend(self.moved()?);
        Ok(out)
    }

    /// The tracked files at `paths` written as the index holds them.
    fn write_tracked(&self, paths: &[&str]) -> Result<(), ReleaseError> {
        if paths.is_empty() {
            return Ok(());
        }
        let specs: Vec<String> = paths.iter().map(|p| git::literal(p)).collect();
        let specs: Vec<&str> = specs.iter().map(String::as_str).collect();
        Ok(git::from_index(self.root, &specs)?)
    }
}

impl Held {
    /// What was there, at `at` again.
    fn put_at(&self, at: &Path) -> Result<(), ReleaseError> {
        match self {
            Held::Nothing => gone(at),
            Held::File(bytes, mode) => {
                let there = at_path(at)?;
                if !matches!(&there, Held::File(now, _) if now == bytes) {
                    // a link there now is not written through, and one that cannot be written is
                    // made again
                    if matches!(there, Held::Link(_))
                        || matches!(&there, Held::File(_, now) if now.readonly())
                    {
                        gone(at)?;
                    }
                    if let Some(dir) = at.parent() {
                        std::fs::create_dir_all(dir)?;
                    }
                    std::fs::write(at, bytes)?;
                }
                if there != *self {
                    std::fs::set_permissions(at, mode.clone())?;
                }
                Ok(())
            },
            Held::Link(to) if std::fs::read_link(at).ok().as_ref() != Some(to) => {
                let was = format!("it was a link to {}", to.display());
                Err(std::io::Error::other(was).into())
            },
            Held::Link(_) | Held::Directory => Ok(()),
        }
    }
}

/// What `what`, which git calls something begun, is said as.
pub fn under_way(what: &str) -> String {
    format!("a {what} is under way that was not")
}

/// The commit checked out at `root`, and the branch it is on.
fn checked_out(root: &Path) -> Result<(String, Option<String>), ReleaseError> {
    Ok((git::head(root)?, git::current_branch(root)?))
}

/// What is at `at`, a link read as itself.
fn at_path(at: &Path) -> Result<Held, ReleaseError> {
    match std::fs::symlink_metadata(at) {
        Ok(there) if there.is_file() => Ok(Held::File(std::fs::read(at)?, there.permissions())),
        Ok(there) if there.is_symlink() => Ok(Held::Link(std::fs::read_link(at)?)),
        Ok(_) => Ok(Held::Directory),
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
