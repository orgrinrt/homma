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
    let before = Before::since(
        SystemTime::now(),
        dir.path(),
        [].into_iter(),
        [].into_iter(),
    );
    let opened = || {
        let (left, others) = modes.open_dirs(dir.path(), &before);
        assert!(left.is_empty() && others.is_empty());
        assert_eq!(mode(&keep), 0o700);
    };
    opened();
    std::fs::remove_dir(&keep).unwrap();
    assert!(modes.make_dirs(dir.path(), &before).is_empty());
    assert_eq!(mode(&keep), 0o700);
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
    let mut before = Before::since(
        SystemTime::now(),
        dir.path(),
        [].into_iter(),
        [].into_iter(),
    );
    before.disk.made = |_| Err(ErrorKind::Unsupported.into());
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

#[test]
fn where_the_disk_says_no_time_a_directory_in_the_place_of_another_is_opened_to_nobody() {
    // Mutation: one whose age is not known given the mode of the directory that was there.
    let dir = tempfile::tempdir().unwrap();
    let (keep, theirs) = (dir.path().join("keep"), dir.path().join("private"));
    for (at, mode) in [(&keep, 0o755), (&theirs, 0o700)] {
        std::fs::create_dir(at).unwrap();
        std::fs::set_permissions(at, Permissions::from_mode(mode)).unwrap();
    }
    let modes = Modes::read(dir.path(), ["keep/a".to_string()].iter(), [].iter());
    let mut before = Before::since(
        SystemTime::now(),
        dir.path(),
        [].into_iter(),
        [].into_iter(),
    );
    before.disk.made = |_| Err(ErrorKind::Unsupported.into());
    std::fs::remove_dir(&keep).unwrap();
    std::fs::rename(&theirs, &keep).unwrap();
    let (left, others) = modes.open_dirs(dir.path(), &before);
    assert_eq!((left.len(), others.len()), (1, 1));
    assert!(modes.put_back(dir.path(), &before, &others).is_empty());
    assert_eq!(mode(&keep), 0o700);
}

#[test]
fn a_text_written_beside_stays_with_the_directory_it_is_in() {
    // Mutation: a file that is younger than the step taken for the command's, though it is the one
    // place a text of the person's is in.
    let dir = tempfile::tempdir().unwrap();
    // the clock of a disk can lag, so a start that all is younger than
    let before = Before::since(
        SystemTime::UNIX_EPOCH,
        dir.path(),
        [].into_iter(),
        [].into_iter(),
    );
    let new = dir.path().join("new");
    std::fs::create_dir(&new).unwrap();
    std::fs::write(new.join("made"), "made\n").unwrap();
    before.beside(&new.join("notes"), b"mine\n", None).unwrap();
    assert!(before.cleared(&new).is_err());
    let was = new.join("notes.was");
    assert_eq!(std::fs::read_to_string(&was).unwrap(), "mine\n");
}

#[test]
fn a_text_written_beside_is_not_taken_for_the_held_file_whose_number_it_has() {
    // Mutation: the file at a path taken for the one that was held there by its number alone, which
    // the disk gives to the next file made once the held one is deleted.
    let dir = tempfile::tempdir().unwrap();
    let before = Before::since(
        SystemTime::UNIX_EPOCH,
        dir.path(),
        [].into_iter(),
        [].into_iter(),
    );
    let mode = Permissions::from_mode(0o100_600);
    before
        .beside(&dir.path().join("notes"), b"mine\n", None)
        .unwrap();
    let was = dir.path().join("notes.was");
    let number = id_of(&std::fs::metadata(&was).unwrap());
    let held = Held::File(b"older\n".to_vec(), mode, number);
    assert!(held.put_at(&was, &before).is_err());
    assert_eq!(std::fs::read_to_string(&was).unwrap(), "mine\n");
    let next = dir.path().join("notes.was.was");
    assert_eq!(std::fs::read_to_string(next).unwrap(), "older\n");
}

#[test]
fn a_directory_where_a_link_leads_is_not_cleared() {
    // Mutation: a path below a link cleared as any other, which takes a directory of that name away
    // from the place the link leads to.
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("other/empty")).unwrap();
    std::os::unix::fs::symlink("other", dir.path().join("d")).unwrap();
    let before = Before::since(
        SystemTime::UNIX_EPOCH,
        dir.path(),
        [].into_iter(),
        [].into_iter(),
    );
    assert!(before.cleared(&dir.path().join("d/empty")).is_err());
    assert!(dir.path().join("other/empty").is_dir());
    // the control: the same by its own path is cleared
    before.cleared(&dir.path().join("other/empty")).unwrap();
    assert!(!dir.path().join("other/empty").exists());
}

#[test]
fn a_text_beside_is_its_owner_s_alone_whatever_its_file_and_gets_its_mode_in_its_place() {
    // Mutation: the file made as any, or given the mode of its own beside, by which a text out of a
    // directory nobody else may enter is read where it waits.
    let dir = tempfile::tempdir().unwrap();
    let before = Before::since(
        SystemTime::UNIX_EPOCH,
        dir.path(),
        [].into_iter(),
        [].into_iter(),
    );
    let (_, at) = before.made_beside(&dir.path().join("empty")).unwrap();
    assert_eq!(mode(&at), 0o600);
    let shut = dir.path().join("shut");
    let held = Held::File(b"mine\n".to_vec(), Permissions::from_mode(0o100_644), None);
    held.save(&shut.join("notes"), &before);
    assert_eq!(mode(&dir.path().join("notes.was")), 0o600);
    std::fs::create_dir(&shut).unwrap();
    held.put_at(&shut.join("notes"), &before).unwrap();
    assert_eq!(mode(&shut.join("notes")), 0o644);
    assert!(!dir.path().join("notes.was").exists());
}

#[test]
fn a_text_that_can_be_written_nowhere_leaves_the_file_it_was_in_where_it_was_moved_to() {
    // Mutation: the file a text was in taken for one that is put back, whatever became of the text.
    let dir = tempfile::tempdir().unwrap();
    let (moved, root) = (dir.path().join("moved"), dir.path().join("no-clone"));
    std::fs::write(&moved, "mine\n").unwrap();
    let there = std::fs::metadata(&moved).unwrap();
    let id = id_of(&there);
    // the clock of a disk can lag, so a start that all is older than
    let start = SystemTime::now() + std::time::Duration::from_secs(60);
    let before = Before::since(start, &root, id.into_iter(), [].into_iter());
    before.gone(&dir.path().join("none")).unwrap();
    let held = Held::File(b"mine\n".to_vec(), there.permissions(), id);
    held.save(&root.join("notes"), &before);
    assert!(before.gone(&moved).is_err());
    assert!(moved.exists());
    // the control: with a place to write it in, the file is one that is put back
    std::fs::create_dir(&root).unwrap();
    let before = Before::since(start, &root, id.into_iter(), [].into_iter());
    held.save(&root.join("notes"), &before);
    assert_eq!(std::fs::read(root.join("notes.was")).unwrap(), b"mine\n");
    assert!(before.gone(&dir.path().join("none")).is_ok());
    // so is one whose text was written nowhere first, and is in its place all the same
    let late = dir.path().join("late");
    let of_late = Before::since(start, &late, id.into_iter(), [].into_iter());
    held.save(&late.join("notes"), &of_late);
    assert!(of_late.gone(&moved).is_err());
    std::fs::create_dir(&late).unwrap();
    held.put_at(&late.join("notes"), &of_late).unwrap();
    of_late.gone(&moved).unwrap();
    // and once that is in its place, nothing is beside it
    held.put_at(&root.join("notes"), &before).unwrap();
    assert_eq!(std::fs::read(root.join("notes")).unwrap(), b"mine\n");
    assert!(!root.join("notes.was").exists());
}

#[test]
fn what_the_disk_gives_no_time_of_is_said_to_have_been_taken_away() {
    // Mutation: a file whose age is not known taken for the step's with nothing said.
    let dir = tempfile::tempdir().unwrap();
    let mut before = Before::since(
        SystemTime::now(),
        dir.path(),
        [].into_iter(),
        [].into_iter(),
    );
    before.disk.made = |_| Err(ErrorKind::Unsupported.into());
    std::fs::write(dir.path().join("one"), "one\n").unwrap();
    assert!(before.is_unsure(&dir.path().join("one")));
    before.gone(&dir.path().join("one")).unwrap();
    assert!(before.untold.get());
    assert_eq!(before.taken_away(), ["one"]);
}

#[test]
fn a_refusal_where_the_disk_gives_no_time_puts_a_tracked_file_back_and_says_so() {
    // Mutation: git left to write over what lies there, by which a file that may have been there
    // before goes with nothing said.
    let dir = tempfile::tempdir().unwrap();
    let git = |args: &[&str]| crate::testing::git(dir.path(), args);
    git(&["init", "--quiet"]);
    std::fs::write(dir.path().join("lib.rs"), "// tracked\n").unwrap();
    std::fs::write(dir.path().join(".gitignore"), "token\n").unwrap();
    git(&["add", "."]);
    let named = ["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"];
    git(&[&named[..], &["commit", "--quiet", "-m", "feat: one"]].concat());
    std::fs::write(dir.path().join("token"), "a token\n").unwrap();
    let mut found = super::super::AsFound::read(dir.path(), None).unwrap();
    found.before.disk.made = |_| Err(ErrorKind::Unsupported.into());
    std::fs::rename(dir.path().join("token"), dir.path().join("lib.rs")).unwrap();
    let refused = found.unless::<()>(Err(ReleaseError::UnderWay("merge")));
    let said = refused.unwrap_err().to_string();
    let text = std::fs::read_to_string(dir.path().join("lib.rs")).unwrap();
    assert_eq!(text, "// tracked\n", "{said}");
    assert!(
        said.contains("was new was taken away: lib.rs; the disk does not say"),
        "{said}"
    );
    assert!(!said.contains("not all of the tree"), "{said}");
}
