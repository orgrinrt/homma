//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! Who can read a file and a directory while they are put back.

use std::os::unix::fs::PermissionsExt as _;

use super::*;

/// The mode of what is at `at`, without what it is.
fn mode(at: &Path) -> u32 {
    std::fs::metadata(at).unwrap().permissions().mode() & 0o777
}

#[test]
fn a_file_put_back_is_its_owner_s_alone_until_it_has_its_mode() {
    // Mutation: a file made as any and given its mode once it is written, which the machine's others
    // read in between.
    let dir = tempfile::tempdir().unwrap();
    let at = dir.path().join("token");
    let made = private(&at).unwrap().metadata().unwrap();
    assert_eq!(made.permissions().mode() & 0o777, 0o600);
    // one that is there is never opened as it is, since it may be anybody's to read
    assert!(private(&at).is_err());
}

#[test]
fn a_directory_put_back_is_its_owner_s_alone_until_it_has_its_mode() {
    // Mutation: a directory made as any, with what only its owner might reach put back in it, and
    // closed after; or given its own mode at once, by which nothing can be put in it.
    let dir = tempfile::tempdir().unwrap();
    let keep = dir.path().join("keep");
    std::fs::create_dir(&keep).unwrap();
    let give = |mode| std::fs::set_permissions(&keep, Permissions::from_mode(mode)).unwrap();
    give(0o500);
    let held = ["keep/token".to_string()];
    let modes = Modes::read(dir.path(), [].iter(), held.iter());
    give(0o755);
    let before = Before::since(SystemTime::now(), dir.path(), [].iter());
    assert!(modes.open_dirs(dir.path(), &before).is_empty());
    assert_eq!(mode(&keep), 0o700);
    std::fs::remove_dir(&keep).unwrap();
    assert!(modes.open_dirs(dir.path(), &before).is_empty());
    assert_eq!(mode(&keep), 0o700);
    assert!(modes.put_back(dir.path(), &before).is_empty());
    assert_eq!(mode(&keep), 0o500);
}
