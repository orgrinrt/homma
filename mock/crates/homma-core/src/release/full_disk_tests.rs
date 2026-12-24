//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What a refusal puts back on a disk that is nearly full.

use std::cell::RefCell;
use std::fs::File;
use std::io::{ErrorKind, Write as _};
use std::path::PathBuf;

use super::*;

thread_local! {
    /// The clone of the test, and how many bytes its files can take together.
    static DISK: RefCell<(PathBuf, usize)> = RefCell::default();
}

/// The bytes of the files in `dir`, one with two names counted once, git's own left out.
fn taken(dir: &Path) -> usize {
    let (mut dirs, mut seen, mut all) = (vec![dir.to_path_buf()], HashSet::new(), 0);
    while let Some(dir) = dirs.pop() {
        for one in std::fs::read_dir(dir).unwrap() {
            let at = one.unwrap().path();
            let there = at.symlink_metadata().unwrap();
            if there.is_dir() && !at.ends_with(".git") {
                dirs.push(at);
            } else if there.is_file() && seen.insert(id_of(&there)) {
                all += usize::try_from(there.len()).unwrap();
            }
        }
    }
    all
}

/// The write of a disk that takes what fits of `bytes` and then no more.
fn until_full(file: &mut File, bytes: &[u8]) -> std::io::Result<()> {
    let (clone, most) = DISK.with_borrow(Clone::clone);
    let fits = most.saturating_sub(taken(&clone)).min(bytes.len());
    file.write_all(&bytes[.. fits])?;
    if fits < bytes.len() { Err(ErrorKind::StorageFull.into()) } else { Ok(()) }
}

/// A text of `len` bytes that is only the file's at `path`.
fn text(path: &str, len: usize) -> Vec<u8> {
    path.bytes().cycle().take(len).collect()
}

/// A clone with each of `files`, a path and its length, that git does not track, and ignores where it is
/// `ignored`. Then `command` runs
/// in it and the bump is refused, on a disk that had `room` more before it. What the refusal says.
fn refused_with(
    files: &[(&str, usize)],
    room: usize,
    command: impl Fn(&Path),
) -> (tempfile::TempDir, String) {
    let clone = tempfile::tempdir().unwrap();
    let git = |args: &[&str]| crate::testing::git(clone.path(), args);
    let named = ["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"];
    git(&["init", "--quiet"]);
    git(&[&named[..], &["commit", "--quiet", "--allow-empty", "-m", "feat: one"]].concat());
    std::fs::create_dir_all(clone.path().join(".git/info")).unwrap();
    std::fs::write(clone.path().join(".git/info/exclude"), "ignored\n").unwrap();
    for (path, len) in files {
        std::fs::write(clone.path().join(path), text(path, *len)).unwrap();
    }
    let most = taken(clone.path()) + room;
    DISK.set((clone.path().to_path_buf(), most));
    let mut found = AsFound::read(clone.path(), None).unwrap();
    found.before.disk.write = until_full;
    command(clone.path());
    assert!(
        taken(clone.path()) <= most,
        "the command wrote more than fits"
    );
    let refused = found.unless::<()>(Err(ReleaseError::UnderWay("merge")));
    (clone, refused.unwrap_err().to_string())
}

/// The file at `path` cut to `len` bytes where it lies.
fn cut(clone: &Path, path: &str, len: u64) {
    let file = File::options().write(true).open(clone.join(path)).unwrap();
    file.set_len(len).unwrap();
}

/// The file at `path` written over where it lies with as many bytes of another text.
fn edited(clone: &Path, path: &str) {
    let len = std::fs::read(clone.join(path)).unwrap().len();
    std::fs::write(clone.join(path), text("theirs", len)).unwrap();
}

/// Each of `files` holds its own text again, and nothing is beside one or said of one.
#[track_caller]
fn assert_back(clone: &Path, files: &[(&str, usize)], said: &str) {
    for (path, len) in files {
        let is = std::fs::read(clone.join(path)).unwrap_or_default();
        assert!(
            is == text(path, *len),
            "{path} has {} bytes: {said}",
            is.len()
        );
    }
    assert!(!said.contains("not all of the tree"), "{said}");
    assert_eq!(
        taken(clone),
        files.iter().map(|(_, len)| len).sum::<usize>()
    );
}

#[test]
fn a_text_that_did_not_fit_beside_is_put_back_once_the_others_are() {
    // Mutation: the files put back by their paths, by which one whose text did not fit is emptied, or
    // taken away, while the texts of the others have the room it needs.
    let two = [("b.txt", 100_000), ("c.txt", 40_000)];
    let (clone, said) = refused_with(&two, 10_000, |clone| {
        cut(clone, "b.txt", 50_000);
        edited(clone, "c.txt");
    });
    assert_back(clone.path(), &two, &said);
    // the same where the command made another file of it
    let (clone, said) = refused_with(&two, 10_000, |clone| {
        std::fs::remove_file(clone.join("b.txt")).unwrap();
        std::fs::write(clone.join("b.txt"), text("theirs", 50_000)).unwrap();
        edited(clone, "c.txt");
    });
    assert_back(clone.path(), &two, &said);
    let many = [
        ("b.txt", 100_000),
        ("c.txt", 15_000),
        ("d.txt", 15_000),
        ("e.txt", 15_000),
        ("f.txt", 15_000),
    ];
    let (clone, said) = refused_with(&many, 1_000, |clone| {
        cut(clone, "b.txt", 50_000);
        for path in ["c.txt", "d.txt", "e.txt", "f.txt"] {
            edited(clone, path);
        }
    });
    assert_back(clone.path(), &many, &said);
}

#[test]
fn a_text_beside_takes_the_place_of_its_file_where_the_write_in_place_does_not_fit() {
    // Mutation: the file left half written, or emptied, though the whole text lies beside and a
    // rename takes no room.
    let files = [("a.txt", 100_000), ("b.txt", 100_000)];
    let (clone, said) = refused_with(&files, 10_000, |clone| {
        cut(clone, "a.txt", 0);
        cut(clone, "b.txt", 50_000);
    });
    assert_back(clone.path(), &files, &said);
}

#[test]
fn a_file_with_another_name_is_emptied_for_the_next_and_its_text_stays_beside() {
    // Mutation: the text moved over one of the names, by which the two come apart; or half a text
    // left in the file, which takes the room that the next needs.
    let files = [("a.txt", 100_000), ("b.txt", 100_000)];
    let apart = tempfile::tempdir().unwrap();
    let other = apart.path().join("a");
    let (clone, said) = refused_with(&files, 10_000, |clone| {
        std::fs::hard_link(clone.join("a.txt"), &other).unwrap();
        cut(clone, "a.txt", 0);
        cut(clone, "b.txt", 50_000);
    });
    let read = |path: &str| std::fs::read(clone.path().join(path)).unwrap();
    assert!(read("a.txt.was") == text("a.txt", 100_000), "{said}");
    assert!(read("b.txt") == text("b.txt", 100_000), "{said}");
    assert!(
        said.contains("a.txt.was") && !said.contains("b.txt"),
        "{said}"
    );
    let is = |at: &Path| id_of(&std::fs::metadata(at).unwrap());
    assert!(read("a.txt").is_empty() && is(&other) == is(&clone.path().join("a.txt")));
}

#[test]
fn of_the_texts_that_did_not_fit_the_one_that_frees_room_goes_first() {
    // Mutation: those tried again by their paths, by which `x.txt` is emptied before `y.txt`, which
    // the command made larger, has given its room back.
    let files = [("s.txt", 40_000), ("x.txt", 100_000), ("y.txt", 100_000)];
    let (clone, said) = refused_with(&files, 70_000, |clone| {
        cut(clone, "s.txt", 0);
        cut(clone, "x.txt", 50_000);
        std::fs::write(clone.join("y.txt"), text("theirs", 200_000)).unwrap();
    });
    assert_back(clone.path(), &files, &said);
}

#[test]
fn a_text_that_fits_nowhere_is_said_and_stays_where_the_command_moved_it() {
    // Mutation: such a file taken for one that is back, and the name it was moved to taken away. The
    // command fills what is left of the disk with a file git ignores, which nothing takes away.
    let files = [("b.txt", 100_000)];
    let (clone, said) = refused_with(&files, 10_000, |clone| {
        std::fs::rename(clone.join("b.txt"), clone.join("seen.txt")).unwrap();
        std::fs::write(clone.join("ignored"), text("ignored", 10_000)).unwrap();
    });
    let read = |path: &str| std::fs::read(clone.path().join(path)).unwrap();
    assert!(read("seen.txt") == text("b.txt", 100_000), "{said}");
    assert!(
        said.contains("b.txt (") && said.contains("could not be kept"),
        "{said}"
    );
    assert!(!clone.path().join("b.txt").exists() && !clone.path().join("b.txt.was").exists());
}

#[test]
fn a_text_whose_place_stays_taken_is_beside_once_the_others_gave_their_room_back() {
    // Mutation: a text that did not fit beside at first tried there no more, by which it is nowhere
    // where its place is another's by then.
    let files = [("a.txt", 40_000), ("b.txt", 100_000), ("ignored", 10_000)];
    let (clone, said) = refused_with(&files, 5_000, |clone| {
        edited(clone, "a.txt");
        std::fs::rename(clone.join("ignored"), clone.join("b.txt")).unwrap();
    });
    let read = |path: &str| std::fs::read(clone.path().join(path)).unwrap();
    assert!(read("a.txt") == text("a.txt", 40_000), "{said}");
    assert!(read("b.txt") == text("ignored", 10_000), "{said}");
    assert!(read("b.txt.was") == text("b.txt", 100_000), "{said}");
    assert!(said.contains("b.txt.was"), "{said}");
}
