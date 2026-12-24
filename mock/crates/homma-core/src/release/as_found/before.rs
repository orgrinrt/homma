//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What tells a file that was there before a step from one the step made, so that none of the first
//! is taken away, written over or reached through a link.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashSet};
use std::fs::{File, Metadata};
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
pub(super) fn names_of(there: &Metadata) -> u64 {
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

/// What is asked of the disk, each a function a test gives another for.
pub(super) struct Disk {
    /// When a file was made, where the disk says so.
    pub(super) made:  fn(&Metadata) -> std::io::Result<SystemTime>,
    /// A text written into a file, whole or not at all said.
    pub(super) write: fn(&mut File, &[u8]) -> std::io::Result<()>,
}

impl Disk {
    /// The machine's own.
    const MACHINE: Self = Self {
        made:  Metadata::created,
        write: |file, bytes| file.write_all(bytes),
    };
}

/// What a file of a clone is told by that was there before a step and is none the step made: it is
/// older than the step, which a rename does not change.
pub(super) struct Before {
    /// The root of the clone.
    root:              PathBuf,
    start:             SystemTime,
    pub(super) disk:   Disk,
    /// Every file whose text is put back in its own place, so that one that was moved is no loss.
    known:             RefCell<HashSet<Id>>,
    /// Every path of a file or a directory that is put back in its own place, whose name is taken.
    named:             HashSet<PathBuf>,
    /// Where the text of the file at each path was written beside it, or why it could not be.
    beside:            RefCell<BTreeMap<PathBuf, Result<PathBuf, String>>>,
    /// What was taken away that was new, and whether the disk said no time for one of it.
    away:              RefCell<Vec<PathBuf>>,
    pub(super) untold: Cell<bool>,
}

impl Before {
    /// What was there before `start` in the clone at `root`, where the files `known` are put back,
    /// and what is at each of `named`.
    pub(super) fn since(
        start: SystemTime,
        root: &Path,
        known: impl Iterator<Item = Id>,
        named: impl Iterator<Item = PathBuf>,
    ) -> Self {
        Self {
            root: root.to_path_buf(),
            start,
            disk: Disk::MACHINE,
            known: RefCell::new(known.collect()),
            named: named.collect(),
            beside: RefCell::default(),
            away: RefCell::default(),
            untold: Cell::default(),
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
        Some((self.disk.made)(there).ok()? < self.start)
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
        let is = |beside: &Result<PathBuf, String>| beside.as_deref().is_ok_and(|to| to == at);
        self.beside.borrow().values().any(is)
    }

    /// Whether a file or a link is at `at` of which the machine does not say when it was made.
    pub(super) fn is_unsure(&self, at: &Path) -> bool {
        std::fs::symlink_metadata(at)
            .is_ok_and(|there| !there.is_dir() && self.is_older(&there).is_none())
    }

    /// Whether a directory is at `at` that was there before and is none of `but`.
    pub(super) fn was_directory(&self, at: &Path, but: &HashSet<Id>) -> bool {
        std::fs::symlink_metadata(at).is_ok_and(|there| {
            let one_of_those = id_of(&there).is_some_and(|id| but.contains(&id));
            there.is_dir() && !one_of_those && self.is_older(&there) == Some(true)
        })
    }

    /// What was taken away that was new, each by its path in the clone.
    pub(super) fn taken_away(&self) -> Vec<String> {
        let away = self.away.borrow();
        let path = |at: &PathBuf| {
            at.strip_prefix(&self.root)
                .unwrap_or(at)
                .display()
                .to_string()
        };
        away.iter().map(path).collect()
    }

    /// `at`, which was new, is taken away.
    fn note_away(&self, at: &Path) {
        let mut away = self.away.borrow_mut();
        if !away.iter().any(|noted| noted == at) {
            away.push(at.to_path_buf());
        }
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

    /// Whether `at` is such a directory and the way there is one of directories.
    pub(super) fn is_dir_of_its_own(&self, at: &Path) -> bool {
        self.is_dir(at) && self.way_to(at).is_ok()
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

    /// A new file nobody but its owner may read, as near to `at` as can be, and where it is. Its name
    /// is none that something is put back at, and is cut where the disk takes no name so long.
    pub(super) fn made_beside(&self, at: &Path) -> std::io::Result<(File, PathBuf)> {
        let none = || std::io::Error::other("there is no directory to write it in");
        let mut above = at.ancestors().skip(1);
        let dir = above
            .find(|dir| self.is_dir_of_its_own(dir))
            .ok_or_else(none)?;
        let mut name = at
            .file_name()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
        let mut after = ".was".to_string();
        loop {
            let to = dir.join(format!("{name}{after}"));
            if self.named.contains(&to) {
                after.push_str(".was");
                continue;
            }
            match private(&to) {
                Err(e) if e.kind() == ErrorKind::AlreadyExists => after.push_str(".was"),
                Err(e) if e.kind() == ErrorKind::InvalidFilename && name.pop().is_some() => {},
                made => return Ok((made?, to)),
            }
        }
    }

    /// `bytes`, which were at `at`, in a file beside it, written at the first call for `at`, and where
    /// that is; or why it could not be, by which the file `id`, which had them, is put back nowhere.
    /// It is its owner's alone whatever the mode of that file, since the directory it is in can let in
    /// more than the one the file was in.
    pub(super) fn beside(
        &self,
        at: &Path,
        bytes: &[u8],
        id: Option<Id>,
    ) -> Result<PathBuf, String> {
        if let Some(beside) = self.beside.borrow().get(at) {
            return beside.clone();
        }
        let written = || {
            let (mut file, to) = self.made_beside(at)?;
            if let Err(e) = (self.disk.write)(&mut file, bytes) {
                // half a text is none, and the file is this one's own
                std::fs::remove_file(&to)?;
                return Err(e);
            }
            Ok(to)
        };
        let beside = written().map_err(|e: std::io::Error| e.to_string());
        if beside.is_err() {
            self.lost(id);
        }
        let mut all = self.beside.borrow_mut();
        all.insert(at.to_path_buf(), beside.clone());
        beside
    }

    /// `why` the file at `at` could not be put back, with where its text is, or that it is nowhere.
    pub(super) fn told(&self, at: &Path, why: ReleaseError) -> ReleaseError {
        let more = match self.beside.borrow().get(at) {
            Some(Ok(to)) if to.symlink_metadata().is_ok() => {
                format!("what was there is in {}", to.display())
            },
            Some(Err(e)) => format!("what was there could not be kept: {e}"),
            _ => return why,
        };
        std::io::Error::other(format!("{why}; {more}")).into()
    }

    /// Whether the text of the file at `at` could not be written beside it.
    pub(super) fn is_unsaved(&self, at: &Path) -> bool {
        matches!(self.beside.borrow().get(at), Some(Err(_)))
    }

    /// The text of the file at `at`, which could not be written beside it, is tried once more.
    pub(super) fn again(&self, at: &Path) {
        self.beside.borrow_mut().remove(at);
    }

    /// The file `id` is in its place at `at` again, so its text is needed nowhere else.
    pub(super) fn is_back(&self, at: &Path, id: Option<Id>) -> std::io::Result<()> {
        self.known.borrow_mut().extend(id);
        match self.beside.borrow_mut().remove(at) {
            Some(Ok(beside)) if beside.symlink_metadata().is_ok() => std::fs::remove_file(beside),
            _ => Ok(()),
        }
    }

    /// The same as [`Before::gone`] of what git lists as new, which is said.
    pub(super) fn gone_new(&self, at: &Path) -> Result<(), ReleaseError> {
        let there = std::fs::symlink_metadata(at).is_ok();
        self.gone(at)?;
        if there {
            self.note_away(at);
        }
        Ok(())
    }

    /// The file or the link at `at` taken away, where there is one and it was not there before.
    pub(super) fn gone(&self, at: &Path) -> Result<(), ReleaseError> {
        self.way_to(at)?;
        if self.is_kept(at) {
            let kept = "it holds the text of a file that could not be put back in its place";
            return Err(std::io::Error::other(kept).into());
        }
        if self.holds(at) {
            let moved = "it was there before under another name";
            return Err(std::io::Error::other(moved).into());
        }
        let unsure = self.is_unsure(at);
        match std::fs::remove_file(at) {
            Err(e) if e.kind() != ErrorKind::NotFound => return Err(e.into()),
            _ => {},
        }
        if unsure {
            self.untold.set(true);
            self.note_away(at);
        }
        Ok(())
    }

    /// The same as [`Before::cleared`] of a place that nothing was in, so that what goes is new.
    pub(super) fn cleared_new(&self, at: &Path) -> Result<(), ReleaseError> {
        if self.is_dir(at) { self.cleared(at) } else { self.gone_new(at) }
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
        let empty = std::fs::read_dir(at)?.next().is_none();
        if let Err(e) = std::fs::remove_dir_all(at) {
            // it goes a file at a time, and does not say how far it came
            let halfway = format!("{e}; what was new in it may be gone in part");
            return Err(std::io::Error::other(halfway).into());
        }
        if !empty {
            self.note_away(at);
        }
        Ok(())
    }
}
