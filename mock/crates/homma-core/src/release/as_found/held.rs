//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What lies at a path and the mode it has, read so that both can be there again, and what no step
//! may take away.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashSet};
use std::ffi::OsString;
use std::fs::{File, Metadata, Permissions};
use std::io::{ErrorKind, Write as _};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::release::git;
use crate::release::run::ReleaseError;

/// Which file one is on this machine, whatever its name: its device and its number there.
type Id = (u64, u64);

/// Which file `there` is of, none where the machine says it otherwise.
fn id_of(there: &Metadata) -> Option<Id> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        Some((there.dev(), there.ino()))
    }
    #[cfg(not(unix))]
    {
        let _ = there;
        None
    }
}

/// What was at a path before the step.
#[derive(PartialEq, Eq)]
pub(super) enum Held {
    /// A file, with its mode and which file it is.
    File(Vec<u8>, Permissions, Option<Id>),
    Nothing,
    /// A link to there, which no step of the release makes: it is not made again and is named where
    /// it is another.
    Link(PathBuf),
    /// A directory, with the commit it is at where it is a repository of its own. That is none a
    /// step of the release moves, so it is named where it is at another.
    Directory(Option<String>),
}

impl Held {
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
            Ok(there) if there.is_symlink() => Ok(Held::Link(std::fs::read_link(at)?)),
            Ok(_) => Ok(Held::Directory(commit_of(at))),
            // one below what is a file now is not there either
            Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
                Ok(Held::Nothing)
            },
            Err(e) => Err(e.into()),
        }
    }

    /// What was there, at `at` again, over what the step made there. Where something of `before` lies
    /// there, that stays and a file's text is written beside it, which the refusal says.
    pub(super) fn put_at(&self, at: &Path, before: &Before) -> Result<(), ReleaseError> {
        let there = Held::at(at)?;
        if there == *self {
            return Ok(());
        }
        match self {
            Held::Nothing => before.cleared(at),
            Held::File(bytes, mode, id) => {
                match &there {
                    // the very file, so nothing else is written with it
                    Held::File(now, is_mode, is) if id.is_some() && is == id => {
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
                                Err(e) => format!("{why}; what was there could not be kept: {e}"),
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
            Held::Link(to) => {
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

/// A new file at `at` that nobody but its owner may read, whatever is written into it.
fn private(at: &Path) -> std::io::Result<File> {
    let mut how = File::options();
    how.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut how, 0o600);
    how.open(at)
}

/// A file of `bytes` made at `at`, over what the step made there.
fn made_again(at: &Path, bytes: &[u8], before: &Before) -> Result<(), ReleaseError> {
    before.cleared(at)?;
    if let Some(dir) = at.parent() {
        std::fs::create_dir_all(dir)?;
    }
    Ok(private(at)?.write_all(bytes)?)
}

/// How many names the file `there` is of has, one where the machine does not say.
fn names_of(there: &Metadata) -> u64 {
    #[cfg(unix)]
    {
        std::os::unix::fs::MetadataExt::nlink(there)
    }
    #[cfg(not(unix))]
    {
        let _ = there;
        1
    }
}

/// What a file of a clone is told by that was there before a step and is none the step made: it is
/// older than the step, which a rename does not change.
pub(super) struct Before {
    start: SystemTime,
    /// Every file that git tracks or that was held. Its text is put back in any case, so one that was
    /// moved is no loss.
    known: HashSet<Id>,
    /// Each file that was written beside another, in the place of whose name something lies.
    kept:  RefCell<Vec<PathBuf>>,
}

impl Before {
    /// What was there before `start`, where the files at `known`, from `root`, are put back in any
    /// case.
    pub(super) fn since<'p>(
        start: SystemTime,
        root: &Path,
        known: impl Iterator<Item = &'p String>,
    ) -> Self {
        let known = known.filter_map(|path| {
            let there = std::fs::symlink_metadata(root.join(path)).ok()?;
            id_of(&there)
        });
        Self {
            start,
            known: known.collect(),
            kept: RefCell::default(),
        }
    }

    /// Whether `there`, which is no directory, is of a file that was there before, has this name
    /// alone and is put back by nothing. A machine that does not say when a file was made, or which
    /// it is, has none.
    fn has(&self, there: &Metadata) -> bool {
        there.created().is_ok_and(|made| made < self.start)
            && names_of(there) == 1
            && id_of(there).is_some_and(|id| !self.known.contains(&id))
    }

    /// Whether what is at `at` is such a file, or one that was written beside another.
    pub(super) fn holds(&self, at: &Path) -> bool {
        self.kept.borrow().iter().any(|kept| kept == at)
            || std::fs::symlink_metadata(at).is_ok_and(|there| !there.is_dir() && self.has(&there))
    }

    /// Whether such a file is in the directory `at`, however deep.
    fn holds_in(&self, at: &Path) -> std::io::Result<bool> {
        for one in std::fs::read_dir(at)? {
            let one = one?;
            let within = one.file_type()?.is_dir() && self.holds_in(&one.path())?;
            if within || self.holds(&one.path()) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// `bytes`, which were at `at`, in a file with the mode `mode` as near to there as can be, and what
    /// it is called.
    fn beside(&self, at: &Path, bytes: &[u8], mode: &Permissions) -> std::io::Result<String> {
        let none = || std::io::Error::other("there is no directory to write it in");
        let mut above = at.ancestors().skip(1);
        let dir = above.find(|dir| dir.is_dir()).ok_or_else(none)?;
        let mut name = at.file_name().map_or_else(OsString::new, OsString::from);
        loop {
            name.push(".was");
            let to = dir.join(&name);
            match private(&to) {
                Ok(mut file) => {
                    file.write_all(bytes)?;
                    std::fs::set_permissions(&to, mode.clone())?;
                    let said = to.display().to_string();
                    self.kept.borrow_mut().push(to);
                    return Ok(said);
                },
                Err(e) if e.kind() == ErrorKind::AlreadyExists => {},
                Err(e) => return Err(e),
            }
        }
    }

    /// The file or the link at `at` taken away, where there is one and it was not there before.
    pub(super) fn gone(&self, at: &Path) -> Result<(), ReleaseError> {
        if self.holds(at) {
            let moved = "it was there before under another name, and git did not list it";
            return Err(std::io::Error::other(moved).into());
        }
        match std::fs::remove_file(at) {
            Err(e) if !matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
                Err(e.into())
            },
            _ => Ok(()),
        }
    }

    /// The same of whatever is at `at`, a directory with all that is in it.
    pub(super) fn cleared(&self, at: &Path) -> Result<(), ReleaseError> {
        if !std::fs::symlink_metadata(at).is_ok_and(|there| there.is_dir()) {
            return self.gone(at);
        }
        if self.holds_in(at)? {
            let holds =
                "a directory is there, with files that were there before under another name";
            return Err(std::io::Error::other(holds).into());
        }
        Ok(std::fs::remove_dir_all(at)?)
    }
}

/// The modes of the files and the directories of a tree, each by its path from the root of it.
#[derive(Default)]
pub(super) struct Modes {
    /// In the order of their paths, by which each comes after the one it lies in.
    dirs:  BTreeMap<PathBuf, Permissions>,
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
                self.dirs.insert(dir.to_path_buf(), there.permissions());
            }
        }
    }

    /// Every directory there again at `root`, over what the step made in its place, and one whose
    /// mode is not its own its owner's alone, so that what was in it can be put back unseen; and each
    /// that could not be, with why.
    pub(super) fn open_dirs(&self, root: &Path, before: &Before) -> Vec<(String, ReleaseError)> {
        let open = |dir: &Path| -> Result<(), ReleaseError> {
            let at = root.join(dir);
            if !std::fs::symlink_metadata(&at).is_ok_and(|there| there.is_dir()) {
                before.gone(&at)?;
                std::fs::create_dir(&at)?;
            }
            Ok(std::fs::set_permissions(&at, owners_alone(&at, 0o700)?)?)
        };
        let moved = self
            .dirs
            .iter()
            .filter(|(dir, mode)| !has(&root.join(dir), mode));
        failed(moved.map(|(dir, _)| (dir, open(dir))))
    }

    /// The mode each had, given to what is there at `root`, a directory after what lies in it; and
    /// each that could not be given its own, with why.
    pub(super) fn put_back(&self, root: &Path, before: &Before) -> Vec<(String, ReleaseError)> {
        // what lies in the place of one, where that could not be put back, keeps its own
        let is = |path: &Path, kind: fn(&Metadata) -> bool| {
            let at = root.join(path);
            std::fs::symlink_metadata(&at).is_ok_and(|there| kind(&there)) && !before.holds(&at)
        };
        let files = self
            .files
            .iter()
            .filter(|(path, _)| is(path, Metadata::is_file));
        let dirs = self
            .dirs
            .iter()
            .rev()
            .filter(|(path, _)| is(path, Metadata::is_dir));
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
