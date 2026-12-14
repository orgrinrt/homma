//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The matrix of what is protected at the run of a removal and of the mounts, over the facts the
//! run hands the one function: no file is made or opened and no privilege is needed.

use std::ffi::OsStr;

use homma_org::seats::{FileId, Guard, Guarded, Holds, Protection, Reached, protection};

/// The device of the directory every entry here lies in.
const PARENT: u64 = 7;

/// An entry named `name` of inode `inode` on the parent's device, holding the entries `holds`, which
/// the mount table does not name.
fn plain<'a>(name: &'a str, inode: u64, holds: &[&str]) -> Reached<'a> {
    Reached {
        name:          OsStr::new(name),
        file:          FileId::new(PARENT, inode),
        parent_device: PARENT,
        marked:        false,
        holds:         Holds::of(holds.iter().map(OsStr::new)),
    }
}

/// The files a run guards: the engine's executable, the directory the launcher builds in, the
/// launcher's executable and a floor program, each on the parent's device.
fn guarded() -> Guarded {
    let mut g = Guarded::new();
    g.guard(FileId::new(PARENT, 100), Guard::Engine);
    g.guard(FileId::new(PARENT, 101), Guard::Built);
    g.guard(FileId::new(PARENT, 102), Guard::Launcher);
    g.guard(FileId::new(PARENT, 103), Guard::Floor);
    g
}

// Fails where a file or a directory named `.git` is not taken for a git directory.
#[test]
fn protected_an_entry_named_dot_git_is_a_git_directory_a_file_or_a_directory() {
    let g = guarded();
    let file = plain(".git", 1, &[]);
    let dir = plain(".git", 2, &["HEAD", "config"]);
    assert_eq!(protection(&file, &g), Some(Protection::GitDirectory));
    assert_eq!(protection(&dir, &g), Some(Protection::GitDirectory));
}

// Fails where a directory holding `HEAD`, `objects` and `refs` is not a git directory, or where two
// of the three are taken for one.
#[test]
fn protected_a_directory_holding_head_objects_and_refs_is_a_git_directory_and_two_of_them_are_not()
{
    let g = guarded();
    let bare = plain("project.git", 3, &["HEAD", "objects", "refs", "config"]);
    assert_eq!(protection(&bare, &g), Some(Protection::GitDirectory));
    for two in [["HEAD", "objects"], ["HEAD", "refs"], ["objects", "refs"]] {
        let not = plain("project", 4, &two);
        assert_eq!(protection(&not, &g), None, "{two:?}");
    }
}

// Fails where a directory holding an entry named `.git` is not protected with it.
#[test]
fn protected_a_directory_holding_a_dot_git_entry_is_a_working_tree() {
    let g = guarded();
    let clone = plain("clone", 5, &["src", ".git", "Cargo.toml"]);
    assert_eq!(protection(&clone, &g), Some(Protection::WorkingTree));
}

// Fails where a guarded file is not found by its device and inode, or is found under another
// reason than the one it was guarded for.
#[test]
fn protected_each_guarded_file_is_found_by_device_and_inode_whatever_its_name() {
    let g = guarded();
    for (inode, why) in [
        (100, Guard::Engine),
        (101, Guard::Built),
        (102, Guard::Launcher),
        (103, Guard::Floor),
    ] {
        let entry = plain("any-name", inode, &[]);
        assert_eq!(protection(&entry, &g), Some(Protection::Guarded(why)));
    }
}

// Fails where a file is taken for a guarded one by its inode alone: the same inode on another
// device is another file. The fixture sets the entry's device equal to its parent's, so the entry
// is no mount point by its device, and the test asserts no protection.
#[test]
fn protected_the_same_inode_on_another_device_is_not_the_guarded_file() {
    let g = guarded();
    let other = Reached {
        file: FileId::new(PARENT + 1, 100),
        parent_device: PARENT + 1,
        ..plain("homma", 100, &[])
    };
    assert_eq!(protection(&other, &g), None);
}

// Fails where an entry whose device is not its parent's is not a mount point.
#[test]
fn protected_an_entry_of_another_device_than_its_parent_is_a_mount_point() {
    let g = guarded();
    let mount = Reached {
        file: FileId::new(PARENT + 1, 2),
        ..plain("mnt", 2, &[])
    };
    assert_eq!(protection(&mount, &g), Some(Protection::MountPoint));
}

// Fails where the mount table's mark is not read: a mount of the same file system keeps its device,
// so only the table tells it.
#[test]
fn protected_an_entry_the_mount_table_marks_with_its_parent_s_device_is_a_mount_point() {
    let g = guarded();
    let bind = Reached {
        marked: true,
        ..plain("bound", 6, &[])
    };
    assert_eq!(protection(&bind, &g), Some(Protection::MountPoint));
}

// Fails where a plain file or directory, on its parent's device and unmarked, holding no git entry,
// is protected.
#[test]
fn protected_a_plain_entry_is_not_protected() {
    let g = guarded();
    assert_eq!(protection(&plain("notes.txt", 8, &[]), &g), None);
    assert_eq!(
        protection(&plain("cache", 9, &["a", "b", "HEAD"]), &g),
        None
    );
}

// Fails where the first reason a file was guarded for is replaced by a later one.
#[test]
fn protected_a_file_guarded_twice_keeps_the_first_reason() {
    let mut g = Guarded::new();
    g.guard(FileId::new(PARENT, 50), Guard::Engine);
    g.guard(FileId::new(PARENT, 50), Guard::Floor);
    assert_eq!(
        protection(&plain("homma", 50, &[]), &g),
        Some(Protection::Guarded(Guard::Engine))
    );
}
