//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! How a removal's path is walked, in one place. Each path is opened from its resolved root one
//! level at a time by held directory handles, a link at any level never followed: a level that is a
//! link fails the path, and the last level, where it is a link, is unlinked. Each entry is asked of
//! the one function of what is protected before anything under it is opened for removal. A
//! directory taken away whole is walked by the same handles: a link in it is unlinked, and an entry
//! the function protects is left with every directory above it. A path that is absent is nothing to
//! do.

use std::ffi::{OsStr, OsString};
use std::os::fd::{AsFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::{Component, Path, PathBuf};

use homma_org::seats::{FileId, Guarded, Holds, Reached, protection};
use rustix::fs::{AtFlags, Dir, FileType, Mode, OFlags, Stat, openat, statat, unlinkat};
use rustix::io::Errno;

use super::super::removed::PathOutcome;
use super::facts::Mounts;

/// What the walk reads beside the paths: the files it guards and the mount points the table names.
pub(super) struct Walk<'a> {
    /// The files guarded by device and inode.
    pub(super) guarded: &'a Guarded,
    /// The mount points the mount table names, by path.
    pub(super) mounts:  &'a Mounts,
}

/// What became of a path: its outcome, with which protection refused it or which error failed it.
pub(super) type Became = (PathOutcome, Option<String>);

/// The kind of the error `e`, as a word.
fn kind(e: Errno) -> String {
    format!("{:?}", std::io::Error::from(e).kind())
}

/// A directory opened from `dir` by its `name`, following no link.
fn open_dir(dir: impl AsFd, name: &OsStr) -> Result<OwnedFd, Errno> {
    openat(
        dir,
        name,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )
}

/// The names the directory `fd` holds, `.` and `..` left out.
fn names(fd: &OwnedFd) -> Result<Vec<OsString>, Errno> {
    let mut out = Vec::new();
    for entry in Dir::read_from(fd)? {
        let entry = entry?;
        let name = entry.file_name().to_bytes();
        if name != b"." && name != b".." {
            out.push(OsStr::from_bytes(name).to_os_string());
        }
    }
    Ok(out)
}

/// The file `st` describes.
fn id(st: &Stat) -> FileId {
    FileId::new(st.st_dev, st.st_ino)
}

impl Walk<'_> {
    /// The words of the protection of the entry `name` at `path`, described by `st`, lying in a
    /// directory of device `parent`, and holding `holds`; none where a removal may take it.
    fn protected(
        &self,
        path: &Path,
        name: &OsStr,
        st: &Stat,
        parent: u64,
        holds: Holds,
    ) -> Option<String> {
        let reached = Reached {
            name,
            file: id(st),
            parent_device: parent,
            marked: self.mounts.contains(path),
            holds,
        };
        protection(&reached, self.guarded).map(|p| p.said().to_string())
    }

    /// The path `rel` under the resolved root `root`, taken away where nothing protects it.
    pub(super) fn take(&self, root: &Path, rel: &Path) -> Became {
        let levels: Vec<&OsStr> = rel
            .components()
            .filter_map(|c| {
                match c {
                    Component::Normal(n) => Some(n),
                    _ => None,
                }
            })
            .collect();
        let Some((last, middle)) = levels.split_last() else {
            return (PathOutcome::Refused, Some("the root itself".to_string()));
        };
        let opened = rustix::fs::open(
            root,
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
            Mode::empty(),
        );
        let mut dir = match opened {
            Ok(fd) => fd,
            Err(Errno::NOENT) => return (PathOutcome::Absent, None),
            Err(e) => return (PathOutcome::Failed, Some(kind(e))),
        };
        let mut at = root.to_path_buf();
        let mut device = match rustix::fs::fstat(&dir) {
            Ok(st) => st.st_dev,
            Err(e) => return (PathOutcome::Failed, Some(kind(e))),
        };
        for name in middle {
            at.push(name);
            let st = match statat(&dir, *name, AtFlags::SYMLINK_NOFOLLOW) {
                Ok(st) => st,
                Err(Errno::NOENT) => return (PathOutcome::Absent, None),
                Err(e) => return (PathOutcome::Failed, Some(kind(e))),
            };
            match FileType::from_raw_mode(st.st_mode) {
                FileType::Directory => {},
                FileType::Symlink => {
                    return (PathOutcome::Failed, Some("a level is a link".to_string()));
                },
                _ => return (PathOutcome::Absent, None),
            }
            let next = match open_dir(&dir, name) {
                Ok(fd) => fd,
                Err(e) => return (PathOutcome::Failed, Some(kind(e))),
            };
            let holds = match names(&next) {
                Ok(n) => Holds::of(n.iter().map(OsString::as_os_str)),
                Err(e) => return (PathOutcome::Failed, Some(kind(e))),
            };
            if let Some(why) = self.protected(&at, name, &st, device, holds) {
                return (PathOutcome::Refused, Some(why));
            }
            device = st.st_dev;
            dir = next;
        }
        at.push(last);
        self.last(&dir, &at, last, device)
    }

    /// The last level `name` of a path at `path`, in the directory `dir` of device `device`.
    fn last(&self, dir: &OwnedFd, path: &Path, name: &OsStr, device: u64) -> Became {
        let st = match statat(dir, name, AtFlags::SYMLINK_NOFOLLOW) {
            Ok(st) => st,
            Err(Errno::NOENT) => return (PathOutcome::Absent, None),
            Err(e) => return (PathOutcome::Failed, Some(kind(e))),
        };
        if FileType::from_raw_mode(st.st_mode) != FileType::Directory {
            if let Some(why) = self.protected(path, name, &st, device, Holds::default()) {
                return (PathOutcome::Refused, Some(why));
            }
            return match unlinkat(dir, name, AtFlags::empty()) {
                Ok(()) | Err(Errno::NOENT) => (PathOutcome::Removed, None),
                Err(e) => (PathOutcome::Failed, Some(kind(e))),
            };
        }
        let fd = match open_dir(dir, name) {
            Ok(fd) => fd,
            Err(e) => return (PathOutcome::Failed, Some(kind(e))),
        };
        let held = match names(&fd) {
            Ok(n) => n,
            Err(e) => return (PathOutcome::Failed, Some(kind(e))),
        };
        let holds = Holds::of(held.iter().map(OsString::as_os_str));
        if let Some(why) = self.protected(path, name, &st, device, holds) {
            return (PathOutcome::Refused, Some(why));
        }
        match self.whole(&fd, path, st.st_dev, &held) {
            Some(left) => left,
            None => {
                match unlinkat(dir, name, AtFlags::REMOVEDIR) {
                    Ok(()) | Err(Errno::NOENT) => (PathOutcome::Removed, None),
                    Err(e) => (PathOutcome::Failed, Some(kind(e))),
                }
            },
        }
    }

    /// Everything the directory `fd` at `path`, of device `device`, holds by the names `held`,
    /// taken away, a link unlinked and never followed: none where all of it went, else what was
    /// left and why, the first entry left naming it.
    fn whole(&self, fd: &OwnedFd, path: &Path, device: u64, held: &[OsString]) -> Option<Became> {
        let mut left = None;
        for name in held {
            let at: PathBuf = path.join(name);
            let became = self.entry(fd, &at, name, device);
            if became.0 != PathOutcome::Removed && left.is_none() {
                left = Some(became);
            }
        }
        left
    }

    /// One entry `name` at `path` of a directory taken away whole, `fd` of device `device`.
    fn entry(&self, fd: &OwnedFd, path: &Path, name: &OsStr, device: u64) -> Became {
        let st = match statat(fd, name, AtFlags::SYMLINK_NOFOLLOW) {
            Ok(st) => st,
            Err(Errno::NOENT) => return (PathOutcome::Removed, None),
            Err(e) => return (PathOutcome::Failed, Some(kind(e))),
        };
        if FileType::from_raw_mode(st.st_mode) == FileType::Directory {
            return self.last(fd, path, name, device);
        }
        if let Some(why) = self.protected(path, name, &st, device, Holds::default()) {
            return (PathOutcome::Refused, Some(why));
        }
        match unlinkat(fd, name, AtFlags::empty()) {
            Ok(()) | Err(Errno::NOENT) => (PathOutcome::Removed, None),
            Err(e) => (PathOutcome::Failed, Some(kind(e))),
        }
    }
}
