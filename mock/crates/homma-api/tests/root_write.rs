//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `Root::write` replaces a file: a new file beside the old, flushed, renamed
//! over it with its mode, so a reader sees one file or the other and never
//! half.

use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::Path;

use homma_api::{AbsPath, ContainedPath, Denied, Root};

fn root(dir: &Path) -> Root {
    Root::new(
        &AbsPath::new(dir).unwrap(),
        Denied::under_home(&AbsPath::new("/nonexistent-home").unwrap()),
    )
    .unwrap()
}

fn contained(root: &Root, path: &Path) -> ContainedPath {
    root.contain(&AbsPath::new(path).unwrap()).unwrap()
}

#[test]
fn a_write_keeps_the_mode_and_gives_the_file_a_new_inode() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    fs::write(&file, "old\n").unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o640)).unwrap();
    let before = fs::metadata(&file).unwrap().ino();

    let r = root(dir.path());
    r.write(&contained(&r, &file), "new\n").unwrap();

    let after = fs::metadata(&file).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "new\n");
    assert_eq!(after.permissions().mode() & 0o777, 0o640);
    assert_ne!(after.ino(), before, "the file was written in place");
    assert!(
        !dir.path().join("settings.json.homma-new").exists(),
        "the new file was left beside the old"
    );
}

#[test]
fn a_write_that_cannot_reach_its_rename_leaves_the_old_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    fs::write(&file, "old\n").unwrap();
    let before = fs::metadata(&file).unwrap().ino();
    // The new file's name held by a directory with something in it: neither a
    // leftover file to remove nor a name a file can be made at.
    fs::create_dir_all(dir.path().join("settings.json.homma-new/held")).unwrap();

    let r = root(dir.path());
    assert!(r.write(&contained(&r, &file), "new\n").is_err());

    assert_eq!(fs::read_to_string(&file).unwrap(), "old\n");
    assert_eq!(fs::metadata(&file).unwrap().ino(), before);
}

#[test]
fn a_leftover_new_file_is_replaced() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    fs::write(&file, "old\n").unwrap();
    fs::write(
        dir.path().join("settings.json.homma-new"),
        "half of an earlier write",
    )
    .unwrap();

    let r = root(dir.path());
    r.write(&contained(&r, &file), "new\n").unwrap();

    assert_eq!(fs::read_to_string(&file).unwrap(), "new\n");
    assert!(!dir.path().join("settings.json.homma-new").exists());
}

#[test]
fn a_link_inside_the_root_is_written_at_its_target_and_stays_a_link() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("real.json");
    fs::write(&target, "old\n").unwrap();
    let link = dir.path().join("settings.json");
    std::os::unix::fs::symlink(&target, &link).unwrap();

    let r = root(dir.path());
    r.write(&contained(&r, &link), "new\n").unwrap();

    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read_to_string(&target).unwrap(), "new\n");
}

#[test]
fn a_link_leading_out_of_the_root_is_refused_and_nothing_outside_is_written() {
    let outside = tempfile::tempdir().unwrap();
    let away = outside.path().join("away.json");
    fs::write(&away, "theirs\n").unwrap();
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    fs::write(&file, "old\n").unwrap();

    let r = root(dir.path());
    let proven = contained(&r, &file);
    // Planted after the proof, which is the case the write itself must refuse.
    fs::remove_file(&file).unwrap();
    std::os::unix::fs::symlink(&away, &file).unwrap();

    assert!(r.write(&proven, "new\n").is_err());
    assert_eq!(fs::read_to_string(&away).unwrap(), "theirs\n");
    assert!(!outside.path().join("away.json.homma-new").exists());
}

#[test]
fn a_missing_directory_is_made_only_where_its_parent_exists() {
    let dir = tempfile::tempdir().unwrap();
    let r = root(dir.path());

    let one_down = dir.path().join("made/settings.json");
    r.write(&contained(&r, &one_down), "new\n").unwrap();
    assert_eq!(fs::read_to_string(&one_down).unwrap(), "new\n");

    let two_down = dir.path().join("missing/under/settings.json");
    assert!(r.write(&contained(&r, &two_down), "new\n").is_err());
    assert!(!dir.path().join("missing").exists());
}
