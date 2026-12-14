//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The walk over directories planted under one temporary directory, with no privilege and no mount
//! made: every root and every path it is handed lies under that directory, asserted before it runs.

use std::cell::Cell;
use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::os::fd::{BorrowedFd, OwnedFd};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use homma_org::seats::{FileId, Guard, Guarded};
use rustix::io::Errno;

use super::super::super::removed::PathOutcome;
use super::{Opens, System, Walk};

/// An opening that, the first time it is asked for `name`, moves the directory at `place` to
/// `aside` and puts the directory `swapped` in its place, then opens as the system does: a directory
/// changed between a read of its name and its opening.
struct Swapping {
    name:    OsString,
    place:   PathBuf,
    swapped: PathBuf,
    aside:   PathBuf,
    done:    Cell<bool>,
}

impl Swapping {
    fn of(base: &Path, place: &Path, swapped: &Path) -> Self {
        let aside = base.join("aside");
        for p in [place, swapped, aside.as_path()] {
            assert!(
                p.starts_with(base),
                "{} lies outside the temporary directory",
                p.display()
            );
        }
        Self {
            name: place.file_name().unwrap().to_os_string(),
            place: place.to_path_buf(),
            swapped: swapped.to_path_buf(),
            aside,
            done: Cell::new(false),
        }
    }
}

impl Opens for Swapping {
    fn open(&self, dir: BorrowedFd<'_>, name: &OsStr) -> Result<OwnedFd, Errno> {
        if name == self.name && !self.done.replace(true) {
            std::fs::rename(&self.place, &self.aside).unwrap();
            std::fs::rename(&self.swapped, &self.place).unwrap();
        }
        System.open(dir, name)
    }
}

/// A temporary directory and its path, resolved.
fn temporary() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().canonicalize().unwrap();
    (dir, base)
}

/// The file `path` written, its directories made.
fn plant(path: &Path) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, "planted").unwrap();
}

/// The directory `dir` guarded by its device and inode, as the run guards a floor program.
fn guarding(dir: &Path) -> Guarded {
    let meta = std::fs::metadata(dir).unwrap();
    let mut guarded = Guarded::new();
    guarded.guard(FileId::new(meta.dev(), meta.ino()), Guard::Floor);
    guarded
}

// Fails where the protection of a directory taken away whole is asked of the facts its name gave
// before it was opened: the guarded directory put in its place between the two is then emptied and
// taken.
#[test]
fn removal_walk_asks_the_protection_of_the_directory_it_opened_whole() {
    let (_tmp, base) = temporary();
    let root = base.join("root");
    let target = root.join("target");
    let guarded_dir = base.join("guarded");
    plant(&target.join("loose.txt"));
    plant(&guarded_dir.join("kept.txt"));
    let guarded = guarding(&guarded_dir);
    let walk = Walk {
        guarded: &guarded,
        mounts:  &BTreeSet::new(),
        opens:   Swapping::of(&base, &target, &guarded_dir),
    };
    let became = walk.take(&root, Path::new("target"));
    assert_eq!(
        became,
        (PathOutcome::Refused, Some("a floor program".to_string()))
    );
    assert!(
        target.join("kept.txt").exists(),
        "the guarded directory put in the place is left whole"
    );
}

// Fails where the protection of a middle level of a path is asked of the facts its name gave
// before it was opened: the walk then goes into the guarded directory put in its place and takes
// the file in it.
#[test]
fn removal_walk_asks_the_protection_of_the_level_it_opened() {
    let (_tmp, base) = temporary();
    let root = base.join("root");
    let target = root.join("target");
    let guarded_dir = base.join("guarded");
    plant(&target.join("inner.txt"));
    plant(&guarded_dir.join("inner.txt"));
    let guarded = guarding(&guarded_dir);
    let walk = Walk {
        guarded: &guarded,
        mounts:  &BTreeSet::new(),
        opens:   Swapping::of(&base, &target, &guarded_dir),
    };
    let became = walk.take(&root, Path::new("target/inner.txt"));
    assert_eq!(
        became,
        (PathOutcome::Refused, Some("a floor program".to_string()))
    );
    assert!(
        target.join("inner.txt").exists(),
        "the file in the guarded directory put in the place is left"
    );
}
