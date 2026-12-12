//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The file of the clone's run lock, its tree half: the holder's tree written whole into it in
//! place, a file cut short read as naming no tree, and a start in another tree naming the tree
//! from it.

#![cfg(unix)]

mod support;

use std::path::Path;

use support::runs::{
    begun,
    bracketed,
    git_dir,
    hold,
    lock_files,
    locked,
    passed,
    sequence,
    start_in,
    verb_in,
    worktree,
};
use support::seats::text;
use support::start::{TABLE, said, with_agent_classes};
use support::steps::{with_steps, within};

/// What the file of the clone's run lock names as its tree, none where it does not read.
fn named_tree(root: &Path) -> Option<std::path::PathBuf> {
    let text = std::fs::read_to_string(&lock_files(root)[3]).ok()?;
    let value: toml::Value = toml::from_str(&text).ok()?;
    Some(value.get("tree")?.as_str()?.into())
}

/// The fixture whose one step `a` waits for `go`.
fn fixture() -> tempfile::TempDir {
    let d = with_steps(TABLE, &[bracketed("a", true, "")], &[]);
    with_agent_classes(d.path());
    d
}

/// Whether `a` and `b` are one directory.
fn same(a: &Path, b: &Path) -> bool {
    a.canonicalize().ok() == b.canonicalize().ok()
}

#[test]
fn the_holder_writes_its_tree_whole_into_the_file_in_place() {
    // Mutation: a file written beside and renamed over the locked one leaves the path naming a
    // file nobody holds a lock on, while the holder's lock stays on the file it replaced.
    let d = fixture();
    let root = d.path();
    for round in 0 .. 2 {
        let _ = std::fs::remove_file(root.join("go"));
        passed(&start_in(root, root, "startup"));
        // The step of this round has begun, so the process that holds the lock wrote the file.
        assert!(within(30, || begun(&sequence(root)).len() == round + 1));
        assert!(
            named_tree(root).is_some_and(|t| same(&t, &git_dir(root))),
            "round {round}: the file names the tree: {:?}",
            named_tree(root)
        );
        assert!(
            locked(&lock_files(root)[3]),
            "round {round}: the file that names the tree is the one the lock is on"
        );
        std::fs::write(root.join("go"), "").unwrap();
        passed(&verb_in(root, root, &["wait"]));
    }
}

#[test]
fn a_file_cut_short_names_no_tree_and_a_start_in_another_tree_names_the_holder_s() {
    let d = fixture();
    let root = d.path();
    let parent = tempfile::tempdir().unwrap();
    let other = worktree(root, parent.path(), "other");
    // A file cut short, its lock held as a holder ended in the middle of a write would leave it.
    passed(&start_in(root, root, "startup"));
    std::fs::write(root.join("go"), "").unwrap();
    passed(&verb_in(root, root, &["wait"]));
    let file = &lock_files(root)[3];
    let whole = std::fs::read_to_string(file).unwrap();
    std::fs::write(file, &whole[.. whole.len() / 2]).unwrap();
    let held = hold(file);
    let out = start_in(root, &other, "startup");
    passed(&out);
    // Mutation: a reader that takes a cut file for a tree names it in the line.
    assert!(
        !text(&out).contains("runs its steps"),
        "a file cut short names no tree: {}",
        said(&out)
    );
    let probe = verb_in(root, &other, &["held"]);
    assert!(
        !text(&probe).contains("wait on the steps of the tree"),
        "{}",
        said(&probe)
    );
    drop(held);
    passed(&verb_in(root, &other, &["wait"]));
    // A start in another tree while the main tree's step runs names the main tree from the file.
    // Mutation: a line that does not read the file names no tree.
    let _ = std::fs::remove_file(root.join("go"));
    passed(&start_in(root, root, "startup"));
    assert!(within(30, || named_tree(root).is_some()));
    let out = start_in(root, &other, "startup");
    passed(&out);
    let main = git_dir(root);
    let line = text(&out);
    assert!(
        line.contains(&main.display().to_string())
            || line.contains(&main.canonicalize().unwrap().display().to_string()),
        "the other tree's start names the main tree: {line}"
    );
    std::fs::write(root.join("go"), "").unwrap();
    passed(&verb_in(root, &other, &["wait"]));
    passed(&verb_in(root, root, &["wait"]));
}
