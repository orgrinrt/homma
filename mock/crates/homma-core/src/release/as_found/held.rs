//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What lies at a path and the mode it has, read so that both can be there again.

use std::collections::{BTreeMap, HashSet};
use std::fs::{File, Metadata, Permissions};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use super::before::{Before, Id, id_of, names_of, private};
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

    /// What is at `at` now, nothing where the way there is none any more. The very file that was held
    /// is opened to its owner where a command took from everybody the right to read it.
    fn now(&self, at: &Path, before: &Before) -> Result<Self, ReleaseError> {
        if before.way_to(at).is_err() {
            return Ok(Held::Nothing);
        }
        let read = Held::at(at);
        let is_it =
            |there: Metadata| there.is_file() && self.id().is_some() && id_of(&there) == self.id();
        if read.is_err() && std::fs::symlink_metadata(at).is_ok_and(is_it) {
            std::fs::set_permissions(at, owners_alone(at, 0o600)?)?;
            return Held::at(at);
        }
        read
    }

    /// The text that was at `at` written beside it where it is not there as it was, before anything is
    /// taken away; and what nothing puts back known as that, a link that leads elsewhere among it.
    pub(super) fn save(&self, at: &Path, before: &Before) {
        // what cannot be read is not as it was either
        let there = self.now(at, before).ok();
        match self {
            Held::File(bytes, _, id) => {
                let same =
                    matches!(&there, Some(Held::File(now, _, is)) if now == bytes && is == id);
                if !same || before.is_kept(at) {
                    let _ = before.beside(at, bytes, *id);
                }
            },
            Held::Link(to, id) if !matches!(&there, Some(Held::Link(now, _)) if now == to) => {
                before.lost(*id);
            },
            _ => {},
        }
    }

    /// How many bytes more what is at `at` takes once the text that was there is back, less than none
    /// where the command made it larger.
    pub(super) fn grows(&self, at: &Path) -> i128 {
        let Held::File(bytes, ..) = self else {
            return 0;
        };
        let there = std::fs::symlink_metadata(at).ok().filter(Metadata::is_file);
        let now = there.map_or(0, |there| i128::from(there.len()));
        i128::try_from(bytes.len()).unwrap_or(i128::MAX) - now
    }

    /// What was there, at `at` again, over what the step made there. Where something of `before` lies
    /// there, or where its directory was, that stays and so does a file's text beside it, which the
    /// refusal says.
    pub(super) fn put_at(&self, at: &Path, before: &Before) -> Result<(), ReleaseError> {
        let there = self.now(at, before).map_err(|why| before.told(at, why))?;
        if there == *self {
            // another name of it was written, or nothing of it had changed
            return Ok(before.is_back(at, self.id())?);
        }
        match self {
            Held::Nothing => before.cleared_new(at),
            Held::File(bytes, mode, id) => {
                // the very file is written where it lies, so nothing else is written with it; one
                // written beside can have the number of a file that was deleted
                let (now, open, same) = match &there {
                    Held::File(now, is, which) => {
                        let same = id.is_some() && which == id && !before.is_kept(at);
                        (Some(now), is == mode && !is.readonly(), same)
                    },
                    _ => (None, false, false),
                };
                if same && now == Some(bytes) {
                    given(at, mode).map_err(|why| before.told(at, why))?;
                    return Ok(before.is_back(at, *id)?);
                }
                let beside = before.beside(at, bytes, *id);
                let done = if same {
                    written_over(at, bytes, open, beside.as_deref().ok(), before)
                } else {
                    moved_in(at, bytes, beside.as_deref().ok(), before)
                };
                match done.and_then(|()| given(at, mode)) {
                    Ok(()) => Ok(before.is_back(at, *id)?),
                    Err(why) => Err(before.told(at, why)),
                }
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

/// `bytes` written into the file at `at`, its owner's alone meanwhile but where it is `open`, which is
/// that it has its own mode and can be written. Where that fails and the text is `beside`, that one
/// takes the place, for which there is always room; but the file is emptied where it has another
/// name, since the two would come apart and half a text takes the room of the next.
fn written_over(
    at: &Path,
    bytes: &[u8],
    open: bool,
    beside: Option<&Path>,
    before: &Before,
) -> Result<(), ReleaseError> {
    if !open {
        std::fs::set_permissions(at, owners_alone(at, 0o600)?)?;
    }
    let mut file = File::options().write(true).truncate(true).open(at)?;
    let Err(why) = (before.disk.write)(&mut file, bytes) else {
        return Ok(());
    };
    if let Some(beside) = beside {
        if names_of(&file.metadata()?) == 1 && std::fs::rename(beside, at).is_ok() {
            return Ok(());
        }
        file.set_len(0)?;
    }
    Err(why.into())
}

/// A file of `bytes` at `at`, over what the step made there: the one they were written in `beside`, or
/// a new one where there is none or it cannot be moved there.
fn moved_in(
    at: &Path,
    bytes: &[u8],
    beside: Option<&Path>,
    before: &Before,
) -> Result<(), ReleaseError> {
    before.cleared(at)?;
    if let Some(dir) = at.parent() {
        std::fs::create_dir_all(dir)?;
    }
    if beside.is_some_and(|beside| std::fs::rename(beside, at).is_ok()) {
        return Ok(());
    }
    let done = (before.disk.write)(&mut private(at)?, bytes);
    if done.is_err() {
        // half a text is none, and the file is this one's own
        std::fs::remove_file(at)?;
    }
    Ok(done?)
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

    /// Every path of a file or a directory it has a mode of, at `root`.
    pub(super) fn paths<'m>(&'m self, root: &'m Path) -> impl Iterator<Item = PathBuf> + 'm {
        self.dirs
            .keys()
            .chain(self.files.keys())
            .map(|path| root.join(path))
    }

    /// Every directory that is there still at `root` and whose mode is not its own its owner's alone,
    /// so that what was in it can be put back unseen. Then each that could not be, with why, and each
    /// in whose place another lies that was there before: that one has the mode of both, so that
    /// nothing in it is open to more than could read it. Nothing is taken away for it.
    pub(super) fn open_dirs(
        &self,
        root: &Path,
        before: &Before,
    ) -> (Vec<(String, ReleaseError)>, HashSet<&Path>) {
        let mut others = HashSet::new();
        let mut open = |dir, was: &Permissions, id: &Option<Id>| -> Result<(), ReleaseError> {
            let at = root.join::<&Path>(dir);
            let there = std::fs::symlink_metadata(&at)?;
            if id_of(&there) != *id && before.is_older(&there) != Some(false) {
                others.insert(dir);
                let is = there.permissions();
                let both = of_both(&is, was);
                if both != is {
                    std::fs::set_permissions(&at, both.clone())?;
                }
                if both != *was {
                    let named =
                        "a directory that was there before is there, with less let to others";
                    return Err(std::io::Error::other(named).into());
                }
                return Ok(());
            }
            Ok(std::fs::set_permissions(&at, owners_alone(&at, 0o700)?)?)
        };
        let moved = self.dirs.iter().filter(|(dir, (mode, _))| {
            let at = root.join(dir);
            before.is_dir_of_its_own(&at) && !has(&at, mode)
        });
        let left = failed(moved.map(|(dir, (mode, id))| (dir, open(dir.as_path(), mode, id))));
        (left, others)
    }

    /// Every other directory made again at `root`, its owner's alone, over what the step made in its
    /// place; and each that could not be, with why.
    pub(super) fn make_dirs(&self, root: &Path, before: &Before) -> Vec<(String, ReleaseError)> {
        let make = |at: &Path| -> Result<(), ReleaseError> {
            before.gone_new(at)?;
            std::fs::create_dir(at)?;
            Ok(std::fs::set_permissions(at, owners_alone(at, 0o700)?)?)
        };
        let absent = self
            .dirs
            .keys()
            .filter(|dir| !before.is_dir_of_its_own(&root.join(dir)));
        failed(absent.map(|dir| (dir, make(&root.join(dir)))))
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

/// What is at `at` given the mode `mode` where it has another, which its owner alone may do.
fn given(at: &Path, mode: &Permissions) -> Result<(), ReleaseError> {
    if !has(at, mode) {
        std::fs::set_permissions(at, mode.clone())?;
    }
    Ok(())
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
