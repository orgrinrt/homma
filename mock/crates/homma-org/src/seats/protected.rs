//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Whether an entry a removal reaches at the run is protected, answered by one function over the
//! facts the run reads there and hands it: the entry's name, its device and inode and its parent's
//! device, the names it holds where it is a directory, whether the mount table names it, and the
//! files the run guards by device and inode. It opens no file and needs no privilege, so every
//! protected kind and every kind of mount is tested over facts alone.

use std::collections::BTreeMap;
use std::ffi::OsStr;

/// A file as the system knows it, whichever path reaches it: its device and its inode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FileId {
    device: u64,
    inode:  u64,
}

impl FileId {
    /// The file of `inode` on `device`.
    #[must_use]
    pub const fn new(device: u64, inode: u64) -> Self {
        Self {
            device,
            inode,
        }
    }

    /// The device the file lies on.
    #[must_use]
    pub const fn device(self) -> u64 {
        self.device
    }
}

/// Why the run guards a file by its device and inode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Guard {
    /// The file the running engine was started from.
    Engine,
    /// The directory the launcher builds and keeps the engine in.
    Built,
    /// The launcher's own executable, or a link passed on the way to it, resolved as a floor
    /// program is.
    Launcher,
    /// The file a floor program resolves to through the search path, or a link passed on the way.
    Floor,
}

impl Guard {
    /// The words that name it in a line and in the record.
    #[must_use]
    pub const fn said(self) -> &'static str {
        match self {
            Self::Engine => "the engine's own executable",
            Self::Built => "the directory the launcher builds the engine in",
            Self::Launcher => "the launcher's own executable",
            Self::Floor => "a floor program",
        }
    }
}

/// The files the run guards, each by its device and inode with why.
#[derive(Debug, Clone, Default)]
pub struct Guarded {
    files: BTreeMap<FileId, Guard>,
}

impl Guarded {
    /// Nothing guarded.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            files: BTreeMap::new(),
        }
    }

    /// `file` guarded for `why`; a file guarded already keeps the first reason it was given.
    pub fn guard(&mut self, file: FileId, why: Guard) {
        self.files.entry(file).or_insert(why);
    }

    /// Why `file` is guarded, none where it is not.
    #[must_use]
    pub fn of(&self, file: FileId) -> Option<Guard> {
        self.files.get(&file).copied()
    }
}

/// What a directory holds that tells a git directory or a git working tree, by its entries' names.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Holds {
    dot_git: bool,
    head:    bool,
    objects: bool,
    refs:    bool,
}

impl Holds {
    /// What the entries named `names` tell, the names a directory holds.
    pub fn of<'a>(names: impl IntoIterator<Item = &'a OsStr>) -> Self {
        let mut holds = Self::default();
        for name in names {
            match name.as_encoded_bytes() {
                b".git" => holds.dot_git = true,
                b"HEAD" => holds.head = true,
                b"objects" => holds.objects = true,
                b"refs" => holds.refs = true,
                _ => {},
            }
        }
        holds
    }
}

/// What the run read of one entry before it opens anything under it or takes it away.
#[derive(Debug, Clone, Copy)]
pub struct Reached<'a> {
    /// Its name in the directory that holds it.
    pub name:          &'a OsStr,
    /// The file it is, read without following it where it is a link.
    pub file:          FileId,
    /// The device of the directory that holds it.
    pub parent_device: u64,
    /// The mount table names its path as a mount point.
    pub marked:        bool,
    /// What it holds where it is a directory, nothing where it is not.
    pub holds:         Holds,
}

/// Why an entry is protected at the run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protection {
    /// An entry named `.git`, a file or a directory, or a directory holding `HEAD`, `objects` and
    /// `refs`: a bare repository or a separated git directory among them.
    GitDirectory,
    /// A directory holding an entry named `.git`: a git directory is protected with the directory
    /// it lies in.
    WorkingTree,
    /// A file the run guards by its device and inode.
    Guarded(Guard),
    /// A mount point: its device is not its parent's, or the mount table names it.
    MountPoint,
}

impl Protection {
    /// The words that name it in a line and in the record.
    #[must_use]
    pub const fn said(self) -> &'static str {
        match self {
            Self::GitDirectory => "a git directory",
            Self::WorkingTree => "a git working tree",
            Self::Guarded(why) => why.said(),
            Self::MountPoint => "a mount point",
        }
    }
}

/// Whether `entry` is protected at the run, and why, over the facts read there and the files
/// `guarded`; none where a removal may take it.
#[must_use]
pub fn protection(entry: &Reached<'_>, guarded: &Guarded) -> Option<Protection> {
    let holds = entry.holds;
    if entry.name.as_encoded_bytes() == b".git" || (holds.head && holds.objects && holds.refs) {
        return Some(Protection::GitDirectory);
    }
    if holds.dot_git {
        return Some(Protection::WorkingTree);
    }
    if let Some(why) = guarded.of(entry.file) {
        return Some(Protection::Guarded(why));
    }
    if entry.file.device() != entry.parent_device || entry.marked {
        return Some(Protection::MountPoint);
    }
    None
}
