//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What lies at a path and the mode it has, read so that both can be there again.

use std::collections::{BTreeMap, HashSet};
use std::fs::{Metadata, Permissions};
use std::io::{ErrorKind, Write as _};
use std::path::{Path, PathBuf};

use super::before::{Before, Id, id_of, private};
use crate::release::git;
use crate::release::run::ReleaseError;

/// What was at a path before the step.
#[derive(PartialEq, Eq)]
pub(super) enum Held {
    /// A file, with its mode and which file it is.
    File(Vec<u8>, Permissions, Option<Id>),
    Nothing,
    /// A link to there, which no step of the release makes: it is not made again and is named where
    /// it is another.
    Link(PathBuf, Option<Id>),
    /// A directory, with the commit it is at where it is a repository of its own. That is none a
    /// step of the release moves, so it is named where it is at another.
    Directory(Option<String>),
}

impl Held {
    /// Which file or link it is, where it is one.
    pub(super) fn id(&self) -> Option<Id> {
        match self {
            Held::File(_, _, id) | Held::Link(_, id) => *id,
            _ => None,
        }
    }

    /// What is at `at`, a link read as itself.
    pub(super) fn at(at: &Path) -> Result<Self, ReleaseError> {
        match std::fs::symlink_metadata(at) {
            Ok(there) if there.is_file() => {
                Ok(Held::File(
                    std::fs::read(at)?,
                    there.permissions(),
                    id_of(&there),
                ))
            },
            Ok(there) if there.is_symlink() => {
                Ok(Held::Link(std::fs::read_link(at)?, id_of(&there)))
            },
            Ok(_) => Ok(Held::Directory(commit_of(at))),
            // one below what is a file now is not there either
            Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
                Ok(Held::Nothing)
            },
            Err(e) => Err(e.into()),
        }
    }

    /// What was there, at `at` again, over what the step made there. Where something of `before` lies
    /// there, or where its directory was, that stays and a file's text is written beside it, which the
    /// refusal says.
    pub(super) fn put_at(&self, at: &Path, before: &Before) -> Result<(), ReleaseError> {
        let there = match before.way_to(at) {
            Ok(()) => Held::at(at)?,
            Err(_) => Held::Nothing,
        };
        if there == *self {
            return Ok(());
        }
        match self {
            Held::Nothing => before.cleared(at),
            Held::File(bytes, mode, id) => {
                match &there {
                    // the very file, so nothing else is written with it; one written beside can have
                    // the number of a file that was deleted
                    Held::File(now, is_mode, is)
                        if id.is_some() && is == id && !before.is_kept(at) =>
                    {
                        if now != bytes {
                            if is_mode != mode || is_mode.readonly() {
                                std::fs::set_permissions(at, owners_alone(at, 0o600)?)?;
                            }
                            std::fs::write(at, bytes)?;
                        }
                    },
                    _ => {
                        if let Err(why) = made_again(at, bytes, before) {
                            let kept = match before.beside(at, bytes, mode) {
                                Ok(name) => format!("{why}; what was there is in {name}"),
                                Err(e) => {
                                    before.lost(*id);
                                    format!("{why}; what was there could not be kept: {e}")
                                },
                            };
                            return Err(std::io::Error::other(kept).into());
                        }
                    },
                }
                if !has(at, mode) {
                    std::fs::set_permissions(at, mode.clone())?;
                }
                Ok(())
            },
            Held::Link(to, id) => {
                // one made again to lead to the same is as good
                if matches!(&there, Held::Link(now, _) if now == to) {
                    return Ok(());
                }
                before.lost(*id);
                let was = format!("it was a link to {}", to.display());
                Err(std::io::Error::other(was).into())
            },
            Held::Directory(Some(was)) => {
                let is = match there {
                    Held::Directory(Some(is)) => format!("is at {is}"),
                    _ => "is not checked out".to_string(),
                };
                Err(std::io::Error::other(format!("it was at {was} and {is}")).into())
            },
            Held::Directory(None) => Ok(()),
        }
    }
}

/// The commit the repository at `at` has checked out, none where the directory is none of its own.
fn commit_of(at: &Path) -> Option<String> {
    at.join(".git")
        .exists()
        .then(|| git::head(at).ok())
        .flatten()
}

/// A file of `bytes` made at `at`, over what the step made there.
fn made_again(at: &Path, bytes: &[u8], before: &Before) -> Result<(), ReleaseError> {
    before.cleared(at)?;
    if let Some(dir) = at.parent() {
        std::fs::create_dir_all(dir)?;
    }
    Ok(private(at)?.write_all(bytes)?)
}

/// The modes of the files and the directories of a tree, each by its path from the root of it.
#[derive(Default)]
pub(super) struct Modes {
    /// Which each is as well, in the order of their paths, by which each comes after the one it lies in.
    dirs:  BTreeMap<PathBuf, (Permissions, Option<Id>)>,
    files: BTreeMap<PathBuf, Permissions>,
}

impl Modes {
    /// The mode of each of `files` that is a file at `root`, and of every directory one of `files` or
    /// of `beside` lies in, the root among them.
    pub(super) fn read<'p>(
        root: &Path,
        files: impl Iterator<Item = &'p String>,
        beside: impl Iterator<Item = &'p String>,
    ) -> Self {
        let mut read = Self::default();
        for path in files.map(Path::new) {
            let there = std::fs::symlink_metadata(root.join(path));
            if let Some(there) = there.ok().filter(|there| there.is_file()) {
                read.files.insert(path.to_path_buf(), there.permissions());
            }
            read.dirs_of(root, path);
        }
        for path in beside.map(Path::new) {
            read.dirs_of(root, path);
        }
        read
    }

    /// The directories `path` lies in at `root`, but for those that were read before.
    fn dirs_of(&mut self, root: &Path, path: &Path) {
        for dir in path.ancestors().skip(1) {
            if self.dirs.contains_key(dir) {
                break;
            }
            let there = std::fs::symlink_metadata(root.join(dir));
            if let Some(there) = there.ok().filter(|there| there.is_dir()) {
                let is = (there.permissions(), id_of(&there));
                self.dirs.insert(dir.to_path_buf(), is);
            }
        }
    }

    /// Every directory there again at `root`, over what the step made in its place, and one whose
    /// mode is not its own its owner's alone, so that what was in it can be put back unseen. Then each
    /// that could not be, with why, and each in whose place another lies that was there before: that
    /// one has the mode of both, so that nothing in it is open to more than could read it.
    pub(super) fn open_dirs(
        &self,
        root: &Path,
        before: &Before,
    ) -> (Vec<(String, ReleaseError)>, HashSet<&Path>) {
        let mut others = HashSet::new();
        let mut open = |dir, was: &Permissions, id: &Option<Id>| -> Result<(), ReleaseError> {
            let at = root.join::<&Path>(dir);
            before.way_to(&at)?;
            match std::fs::symlink_metadata(&at) {
                Ok(there) if there.is_dir() => {
                    if id_of(&there) != *id && before.is_older(&there) != Some(false) {
                        others.insert(dir);
                        let is = there.permissions();
                        let both = of_both(&is, was);
                        if both != is {
                            std::fs::set_permissions(&at, both.clone())?;
                        }
                        if both != *was {
                            let named = "a directory that was there before is there, with less let to others";
                            return Err(std::io::Error::other(named).into());
                        }
                        return Ok(());
                    }
                },
                _ => {
                    before.gone(&at)?;
                    std::fs::create_dir(&at)?;
                },
            }
            Ok(std::fs::set_permissions(&at, owners_alone(&at, 0o700)?)?)
        };
        let moved = self
            .dirs
            .iter()
            .filter(|(dir, (mode, _))| !has(&root.join(dir), mode));
        let left = failed(moved.map(|(dir, (mode, id))| (dir, open(dir.as_path(), mode, id))));
        (left, others)
    }

    /// The mode each had, given to what is there at `root`, a directory after what lies in it and none
    /// of `others`; and each that could not be given its own, with why.
    pub(super) fn put_back(
        &self,
        root: &Path,
        before: &Before,
        others: &HashSet<&Path>,
    ) -> Vec<(String, ReleaseError)> {
        // what lies in the place of one, where that could not be put back, keeps its own
        let is = |path: &Path, kind: fn(&Metadata) -> bool| {
            let at = root.join(path);
            before.way_to(&at).is_ok()
                && std::fs::symlink_metadata(&at).is_ok_and(|there| kind(&there))
                && !before.was_there(&at)
        };
        let files = self
            .files
            .iter()
            .filter(|(path, _)| is(path, Metadata::is_file));
        let dirs = self
            .dirs
            .iter()
            .rev()
            .filter(|(path, _)| is(path, Metadata::is_dir) && !others.contains(path.as_path()))
            .map(|(path, (mode, _))| (path, mode));
        let moved = files
            .chain(dirs)
            .filter(|(path, mode)| !has(&root.join(path), mode));
        failed(moved.map(|(path, mode)| {
            let done = std::fs::set_permissions(root.join(path), mode.clone());
            (path, done.map_err(ReleaseError::from))
        }))
    }
}

/// Whether what is at `at` has the mode `mode`, and is no link.
fn has(at: &Path, mode: &Permissions) -> bool {
    std::fs::symlink_metadata(at)
        .is_ok_and(|there| !there.is_symlink() && there.permissions() == *mode)
}

/// The mode of what is at `at` made `bits`, which let nothing to anybody but its owner.
fn owners_alone(at: &Path, bits: u32) -> std::io::Result<Permissions> {
    let mut mode = std::fs::symlink_metadata(at)?.permissions();
    #[cfg(unix)]
    std::os::unix::fs::PermissionsExt::set_mode(&mut mode, bits);
    #[cfg(not(unix))]
    {
        let _ = bits;
        mode.set_readonly(false);
    }
    Ok(mode)
}

/// A mode that lets nobody do what either of `one` and `other` does not.
fn of_both(one: &Permissions, other: &Permissions) -> Permissions {
    let mut both = one.clone();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        both.set_mode(one.mode() & other.mode());
    }
    #[cfg(not(unix))]
    both.set_readonly(one.readonly() || other.readonly());
    both
}

/// Each of `done` that failed, by its path, the root by a name of its own.
fn failed<'p>(
    done: impl Iterator<Item = (&'p PathBuf, Result<(), ReleaseError>)>,
) -> Vec<(String, ReleaseError)> {
    done.filter_map(|(path, done)| {
        let named = path.to_string_lossy().into_owned();
        let named = if named.is_empty() { ".".to_string() } else { named };
        done.err().map(|why| (named, why))
    })
    .collect()
}

#[cfg(test)]
#[path = "../held_at_tests.rs"]
mod tests;
