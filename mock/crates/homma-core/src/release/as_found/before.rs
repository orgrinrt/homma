//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What tells a file that was there before a step from one the step made, so that none of the first
//! is taken away, written over or reached through a link.

use std::cell::RefCell;
use std::collections::HashSet;
use std::ffi::OsString;
use std::fs::{File, Metadata, Permissions};
use std::io::{ErrorKind, Write as _};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::release::run::ReleaseError;

/// Which file one is on this machine, whatever its name: its device and its number there.
pub(super) type Id = (u64, u64);

/// Which file `there` is of, none where the machine says it otherwise.
pub(super) fn id_of(there: &Metadata) -> Option<Id> {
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

/// Which file or link is at `at`, where one is.
pub(super) fn id_at(at: &Path) -> Option<Id> {
    let there = std::fs::symlink_metadata(at).ok()?;
    (!there.is_dir()).then(|| id_of(&there)).flatten()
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

/// A new file at `at` that nobody but its owner may read, whatever is written into it.
pub(super) fn private(at: &Path) -> std::io::Result<File> {
    let mut how = File::options();
    how.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut how, 0o600);
    how.open(at)
}

/// Why a directory stays that something was moved into.
const HOLDS: &str = "a directory is there, with files that were there before under another name";

/// What a file of a clone is told by that was there before a step and is none the step made: it is
/// older than the step, which a rename does not change.
pub(super) struct Before {
    /// The root of the clone.
    root:            PathBuf,
    start:           SystemTime,
    /// When a file was made, where the disk says so.
    pub(super) made: fn(&Metadata) -> std::io::Result<SystemTime>,
    /// Every file whose text is put back in its own place, so that one that was moved is no loss.
    known:           RefCell<HashSet<Id>>,
    /// Each file that was written beside another, in the place of whose name something lies.
    kept:            RefCell<Vec<PathBuf>>,
}

impl Before {
    /// What was there before `start` in the clone at `root`, where the files `known` are put back.
    pub(super) fn since(start: SystemTime, root: &Path, known: impl Iterator<Item = Id>) -> Self {
        Self {
            root: root.to_path_buf(),
            start,
            made: Metadata::created,
            known: RefCell::new(known.collect()),
            kept: RefCell::default(),
        }
    }

    /// The file `id` is put back nowhere, so its text is where the command moved it to alone.
    pub(super) fn lost(&self, id: Option<Id>) {
        if let Some(id) = id {
            self.known.borrow_mut().remove(&id);
        }
    }

    /// Whether `there` was there before the step and is put back by nothing, whatever names it has.
    /// None where the machine does not say when it was made, or which it is.
    pub(super) fn is_older(&self, there: &Metadata) -> Option<bool> {
        let id = id_of(there)?;
        if self.known.borrow().contains(&id) {
            return Some(false);
        }
        Some((self.made)(there).ok()? < self.start)
    }

    /// Whether what is at `at` is a file or a link that was there before, one more name of it too.
    pub(super) fn was_there(&self, at: &Path) -> bool {
        std::fs::symlink_metadata(at)
            .is_ok_and(|there| !there.is_dir() && self.is_older(&there) == Some(true))
    }

    /// Whether taking the name `at` away would lose something that was there before, or a text that
    /// was written beside.
    pub(super) fn holds(&self, at: &Path) -> bool {
        self.is_kept(at)
            || (self.was_there(at)
                && std::fs::symlink_metadata(at).is_ok_and(|there| names_of(&there) == 1))
    }

    /// Whether the refusal wrote the text of another file at `at`.
    pub(super) fn is_kept(&self, at: &Path) -> bool {
        self.kept.borrow().iter().any(|kept| kept == at)
    }

    /// Why the directory `at` cannot be taken away with what is in it, or none where the step made it
    /// all. All the names of a file can be in there, so one that has another counts.
    fn stays(&self, at: &Path) -> std::io::Result<Option<&'static str>> {
        for one in std::fs::read_dir(at)? {
            let one = one?.path();
            let there = std::fs::symlink_metadata(&one)?;
            let why = if there.is_dir() {
                self.stays(&one)?
            } else if self.is_kept(&one) {
                Some(HOLDS)
            } else {
                match self.is_older(&there) {
                    Some(true) => Some(HOLDS),
                    Some(false) => None,
                    None => {
                        Some("a directory is there, and the disk does not say when it was filled")
                    },
                }
            };
            if why.is_some() {
                return Ok(why);
            }
        }
        Ok(None)
    }

    /// Whether `at` is a directory of its own, and no link to one.
    fn is_dir(&self, at: &Path) -> bool {
        at == self.root || std::fs::symlink_metadata(at).is_ok_and(|there| there.is_dir())
    }

    /// Nothing, where every directory `at` lies in is one or is not there; else what is in the way. git
    /// takes that away to write a path below it, and a link leads whatever is written elsewhere.
    pub(super) fn way_to(&self, at: &Path) -> Result<(), ReleaseError> {
        if at == self.root {
            return Ok(());
        }
        let above = at.ancestors().skip(1).take_while(|dir| *dir != self.root);
        let no_dir =
            |dir: &&Path| std::fs::symlink_metadata(dir).is_ok_and(|there| !there.is_dir());
        match above.filter(no_dir).last() {
            Some(dir) => {
                let dir = dir.strip_prefix(&self.root).unwrap_or(dir).display();
                Err(std::io::Error::other(format!("{dir} is no directory any more")).into())
            },
            None => Ok(()),
        }
    }

    /// A new file nobody but its owner may read, as near to `at` as can be, and where it is.
    pub(super) fn made_beside(&self, at: &Path) -> std::io::Result<(File, PathBuf)> {
        let none = || std::io::Error::other("there is no directory to write it in");
        let mut above = at.ancestors().skip(1);
        let dir = above
            .find(|dir| self.is_dir(dir) && self.way_to(dir).is_ok())
            .ok_or_else(none)?;
        let mut name = at.file_name().map_or_else(OsString::new, OsString::from);
        loop {
            name.push(".was");
            let to = dir.join(&name);
            match private(&to) {
                Err(e) if e.kind() == ErrorKind::AlreadyExists => {},
                made => return Ok((made?, to)),
            }
        }
    }

    /// `bytes`, which were at `at`, in a file with the mode `mode` as near to there as can be, and what
    /// it is called.
    pub(super) fn beside(
        &self,
        at: &Path,
        bytes: &[u8],
        mode: &Permissions,
    ) -> std::io::Result<String> {
        let (mut file, to) = self.made_beside(at)?;
        file.write_all(bytes)?;
        std::fs::set_permissions(&to, mode.clone())?;
        let said = to.display().to_string();
        self.kept.borrow_mut().push(to);
        Ok(said)
    }

    /// The file or the link at `at` taken away, where there is one and it was not there before.
    pub(super) fn gone(&self, at: &Path) -> Result<(), ReleaseError> {
        self.way_to(at)?;
        if self.is_kept(at) {
            let kept = "it holds the text of a file that could not be put back in its place";
            return Err(std::io::Error::other(kept).into());
        }
        if self.holds(at) {
            let moved = "it was there before under another name, and git did not list it";
            return Err(std::io::Error::other(moved).into());
        }
        match std::fs::remove_file(at) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(e.into()),
            _ => Ok(()),
        }
    }

    /// The same of whatever is at `at`, a directory with all that is in it.
    pub(super) fn cleared(&self, at: &Path) -> Result<(), ReleaseError> {
        if !std::fs::symlink_metadata(at).is_ok_and(|there| there.is_dir()) {
            return self.gone(at);
        }
        self.way_to(at)?;
        if let Some(why) = self.stays(at)? {
            return Err(std::io::Error::other(why).into());
        }
        Ok(std::fs::remove_dir_all(at)?)
    }
}
