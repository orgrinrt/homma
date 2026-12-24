//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! Who can read a file and a directory while they are put back.

use std::os::unix::fs::PermissionsExt as _;
use std::time::SystemTime;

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
    let before = Before::since(SystemTime::now(), dir.path(), [].into_iter());
    let opened = || {
        let (left, others) = modes.open_dirs(dir.path(), &before);
        assert!(left.is_empty() && others.is_empty());
        assert_eq!(mode(&keep), 0o700);
    };
    opened();
    std::fs::remove_dir(&keep).unwrap();
    opened();
    let none = HashSet::new();
    assert!(modes.put_back(dir.path(), &before, &none).is_empty());
    assert_eq!(mode(&keep), 0o500);
}

#[test]
fn where_the_disk_says_no_time_a_directory_in_the_place_of_a_file_is_left_and_named() {
    // Mutation: every file with no time taken for the step's, in a directory too, where one that git
    // ignores is listed by nothing and goes unsaid.
    let dir = tempfile::tempdir().unwrap();
    let (notes, token) = (dir.path().join("notes"), dir.path().join("notes/token"));
    let mut before = Before::since(SystemTime::now(), dir.path(), [].into_iter());
    before.made = |_| Err(ErrorKind::Unsupported.into());
    let held = Held::File(b"mine\n".to_vec(), Permissions::from_mode(0o100_600), None);
    std::fs::create_dir(&notes).unwrap();
    std::fs::write(&token, "a token\n").unwrap();
    let said = held.put_at(&notes, &before).unwrap_err().to_string();
    assert!(said.contains("does not say when"), "{said}");
    assert_eq!(std::fs::read_to_string(&token).unwrap(), "a token\n");
    let was = dir.path().join("notes.was");
    assert_eq!(std::fs::read_to_string(was).unwrap(), "mine\n");
    // one by itself is the step's, as git lists it, and so is a directory with nothing in it
    before.gone(&token).unwrap();
    held.put_at(&notes, &before).unwrap();
    assert_eq!(std::fs::read_to_string(&notes).unwrap(), "mine\n");
}
