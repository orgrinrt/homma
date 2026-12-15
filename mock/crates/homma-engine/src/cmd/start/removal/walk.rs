//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! How a removal's path is walked, in one place. Each path is opened from its resolved root one
//! level at a time by held directory handles, a link at any level never followed: a level that is a
//! link fails the path, and the last level, where it is a link, is unlinked. The root and each
//! directory above it are asked first, of the git kinds and of the files the run guards, and where
//! one is either, every path under the root is refused; no mount point is asked there. Each entry
//! is asked of the one function of what is protected before anything under it is opened for
//! removal. A directory is asked of the function by the handle the walk opened, its device and inode
//! read from that handle, so a directory put in its place since a name was read meets the
//! protections as it is opened. A directory taken away whole is walked by the same handles: a link
//! in it is unlinked, and an entry the function protects is left with every directory above it. A
//! path that is absent is nothing to do.

use std::ffi::{OsStr, OsString};
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::{Component, Path, PathBuf};

use homma_org::seats::{FileId, Guarded, Holds, Reached, protection};
use rustix::fs::{AtFlags, Dir, FileType, Mode, OFlags, Stat, fstat, openat, statat, unlinkat};
use rustix::io::Errno;

use super::super::removed::PathOutcome;
use super::facts::Mounts;

/// How the walk opens the directory named at a level, by the handle of the directory that holds it
/// and following no link.
pub(super) trait Opens {
    /// The directory `name` in `dir`, opened following no link.
    ///
    /// # Errors
    /// The system's error where it is no directory, is a link, is absent or does not open.
    fn open(&self, dir: BorrowedFd<'_>, name: &OsStr) -> Result<OwnedFd, Errno>;
}

/// The system's own opening of a directory, by a held handle and following no link.
pub(super) struct System;

impl Opens for System {
    fn open(&self, dir: BorrowedFd<'_>, name: &OsStr) -> Result<OwnedFd, Errno> {
        openat(
            dir,
            name,
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::empty(),
        )
    }
}

/// What the walk reads beside the paths: the files it guards, the mount points the table names,
/// and how it opens a directory.
pub(super) struct Walk<'a, O: Opens = System> {
    /// The files guarded by device and inode.
    pub(super) guarded: &'a Guarded,
    /// The mount points the mount table names, by path.
    pub(super) mounts:  &'a Mounts,
    /// How a directory at a level is opened.
    pub(super) opens:   O,
}

/// What became of a path: its outcome, with which protection refused it or which error failed it.
pub(super) type Became = (PathOutcome, Option<String>);

/// The kind of the error `e`, as a word.
fn kind(e: Errno) -> String {
    format!("{:?}", std::io::Error::from(e).kind())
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

/// A device the system keeps as a signed 32 bit integer, as the 64 bit identity the guarded files
/// carry: sign-extended, as the standard library reads the same field, so the walk and the files
/// guarded from metadata agree for every device, one with its high bit set included.
#[cfg(any(test, target_vendor = "apple"))]
fn widened(raw: i32) -> u64 {
    i64::from(raw).cast_unsigned()
}

/// The device of the file `st` describes, as the identity the protection answers over, read as
/// the standard library reads it.
#[cfg(target_vendor = "apple")]
fn device_of(st: &Stat) -> u64 {
    widened(st.st_dev)
}

/// The device of the file `st` describes, as the identity the protection answers over.
#[cfg(not(target_vendor = "apple"))]
fn device_of(st: &Stat) -> u64 {
    st.st_dev
}

/// The file `st` describes.
fn id(st: &Stat) -> FileId {
    FileId::new(device_of(st), st.st_ino)
}

/// What the one function of what is protected answers of the directory at `path`, opened as `fd`,
/// by its name, the names it holds and its device and inode read from that handle: a git directory,
/// a git working tree or a directory among `guarded`, none where it is none of them. No mount point
/// is asked here: the directory is given its own device as its parent's and no mark of the table.
fn root_kind(path: &Path, fd: &OwnedFd, guarded: &Guarded) -> Result<Option<String>, Errno> {
    let st = fstat(fd)?;
    let held = names(fd)?;
    let reached = Reached {
        name:          path.file_name().unwrap_or(OsStr::new("/")),
        file:          id(&st),
        parent_device: device_of(&st),
        marked:        false,
        holds:         Holds::of(held.iter().map(OsString::as_os_str)),
    };
    Ok(protection(&reached, guarded).map(|p| p.said().to_string()))
}

/// Why every path under the resolved root `root`, opened as `fd`, is refused: the root is a git
/// directory, a git working tree or a directory the run guards, or a directory above it is one;
/// none where none is.
fn root_refused(root: &Path, fd: &OwnedFd, guarded: &Guarded) -> Result<Option<String>, Errno> {
    if let Some(kind) = root_kind(root, fd, guarded)? {
        return Ok(Some(format!("its root is {kind}")));
    }
    for above in root.ancestors().skip(1) {
        let fd = rustix::fs::open(
            above,
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
            Mode::empty(),
        )?;
        if let Some(kind) = root_kind(above, &fd, guarded)? {
            return Ok(Some(format!("its root lies in {kind}")));
        }
    }
    Ok(None)
}

impl<O: Opens> Walk<'_, O> {
    /// The directory `name` at a middle level of a path, in `dir`, opened by a held handle following
    /// no link, with its device and inode read from that handle. Where it does not open, what became
    /// of the path: a level that is a link fails it, and a level that is absent or no directory
    /// leaves nothing to do.
    fn opened(&self, dir: &OwnedFd, name: &OsStr) -> Result<(OwnedFd, Stat), Became> {
        let fd = match self.opens.open(dir.as_fd(), name) {
            Ok(fd) => fd,
            Err(Errno::NOENT) => return Err((PathOutcome::Absent, None)),
            Err(e @ (Errno::NOTDIR | Errno::LOOP)) => {
                // Read only to say why it did not open; nothing is asked of it or opened by it.
                return Err(match statat(dir, name, AtFlags::SYMLINK_NOFOLLOW) {
                    Ok(st) if FileType::from_raw_mode(st.st_mode) == FileType::Symlink => {
                        (PathOutcome::Failed, Some("a level is a link".to_string()))
                    },
                    Ok(st) if FileType::from_raw_mode(st.st_mode) == FileType::Directory => {
                        (PathOutcome::Failed, Some(kind(e)))
                    },
                    Ok(_) | Err(Errno::NOENT) => (PathOutcome::Absent, None),
                    Err(e) => (PathOutcome::Failed, Some(kind(e))),
                });
            },
            Err(e) => return Err((PathOutcome::Failed, Some(kind(e)))),
        };
        match fstat(&fd) {
            Ok(st) => Ok((fd, st)),
            Err(e) => Err((PathOutcome::Failed, Some(kind(e)))),
        }
    }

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
        let mut device = match fstat(&dir) {
            Ok(st) => device_of(&st),
            Err(e) => return (PathOutcome::Failed, Some(kind(e))),
        };
        // The root's own entries and its own file, and those of each directory above it, are asked
        // before anything under the root is opened.
        match root_refused(root, &dir, self.guarded) {
            Ok(None) => {},
            Ok(Some(why)) => return (PathOutcome::Refused, Some(why)),
            Err(e) => return (PathOutcome::Failed, Some(kind(e))),
        }
        for name in middle {
            at.push(name);
            let (next, st) = match self.opened(&dir, name) {
                Ok(opened) => opened,
                Err(became) => return became,
            };
            let holds = match names(&next) {
                Ok(n) => Holds::of(n.iter().map(OsString::as_os_str)),
                Err(e) => return (PathOutcome::Failed, Some(kind(e))),
            };
            if let Some(why) = self.protected(&at, name, &st, device, holds) {
                return (PathOutcome::Refused, Some(why));
            }
            device = device_of(&st);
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
        let fd = match self.opens.open(dir.as_fd(), name) {
            Ok(fd) => fd,
            Err(Errno::NOENT) => return (PathOutcome::Absent, None),
            Err(e) => return (PathOutcome::Failed, Some(kind(e))),
        };
        // What is asked of the function is what the opened handle reads of itself, not what the
        // name read above.
        let st = match fstat(&fd) {
            Ok(st) => st,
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
        match self.whole(&fd, path, device_of(&st), &held) {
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

#[cfg(test)]
#[path = "walk_tests.rs"]
mod tests;
