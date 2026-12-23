//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma save` where the remote's branch holds what the clone does not: the merge that takes it in, and
//! what is left as it was.

#![cfg(unix)]

mod support;

use std::path::Path;

use support::remote::{
    Remote,
    committed,
    failed,
    head,
    hook,
    landed,
    read,
    said,
    save,
    theirs,
    write,
};
use support::{git, git_in, minimal_config_toml};

// Mutation that fails it: the branch rebased onto the remote's, which renames the clone's commit, or
// forced over it, which loses the other's.
#[test]
fn a_branch_that_moved_is_merged_in_and_no_commit_is_renamed() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    write(&a, "mine", "mine\n");
    let mine = committed(&a, "mine", "feat: mine");
    let other = theirs(&remote, "theirs", "theirs\n");
    write(&a, "more", "more\n");
    let ran = save(&a, &["-m", "feat: more", "more"]);
    landed(&remote, &a, "main", &ran);
    assert!(
        ran.1.contains(", 3 commits, origin's own merged in"),
        "{}",
        ran.1
    );
    for commit in [&mine, &other] {
        git_in(&a, &["merge-base", "--is-ancestor", commit, "HEAD"]);
    }
    assert_eq!(
        said(&a, &["log", "-1", "--format=%s"]),
        "chore: merge origin/main into main"
    );
    assert_eq!(read(&a, "theirs"), "theirs\n");
}

/// A `pre-push` of `a` that lets a commit of `b` in first at each of the first `times` pushes, so the
/// branch moves under each.
fn race(a: &Path, b: &Path, times: u32) {
    let b = b.display();
    hook(
        a,
        "pre-push",
        &format!(
            "n=$(cat '{b}/n' 2>/dev/null || echo 0); [ \"$n\" -lt {times} ] || exit 0\n\
             echo $((n + 1)) > '{b}/n'\n\
             for v in $(git rev-parse --local-env-vars); do unset \"$v\"; done\n\
             git -C '{b}' commit -q --allow-empty -m \"feat: race $n\" && git -C '{b}' push -q \
             origin main"
        ),
    );
}

// Mutation that fails it: one try, which gives up at the first race, or a retry that pushes the same
// head again.
#[test]
fn a_push_that_loses_to_another_writer_is_made_again_over_what_came() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    let b = remote.clone_named("b");
    race(&a, &b, 2);
    write(&a, "mine", "mine\n");
    let ran = save(&a, &["-m", "feat: mine", "mine"]);
    landed(&remote, &a, "main", &ran);
    let subjects = said(&a, &["log", "--format=%s"]);
    for subject in ["feat: race 0", "feat: race 1", "feat: mine"] {
        assert!(subjects.lines().any(|line| line == subject), "{subjects}");
    }
}

// Mutation that fails it: no bound on the tries, or a lost race told as a refusal.
#[test]
fn a_branch_that_moves_under_every_push_is_told_from_a_refusal() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    let b = remote.clone_named("b");
    race(&a, &b, 99);
    let manifest = format!("{}\n[save]\ntries = 2\n", minimal_config_toml());
    write(&a, "homma.toml", &manifest);
    write(&a, "mine", "mine\n");
    let err = failed(save(&a, &["-m", "feat: mine", "mine"]));
    assert!(
        err.contains("the branch moved there under each of 2 pushes"),
        "{err}"
    );
    assert_eq!(read(&b, "n").trim(), "2");
    assert_eq!(said(&a, &["status", "--porcelain", "-uno"]), "");
}

// Mutation that fails it: the merge begun and left, or its markers in the file.
#[test]
fn a_conflict_names_the_path_and_leaves_the_tree_as_it_was() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    theirs(&remote, "seed", "one\ntheirs\nthree\n");
    write(&a, "seed", "one\nmine\nthree\n");
    let err = failed(save(&a, &["-m", "feat: mine", "seed"]));
    assert!(err.contains("conflicts in seed"), "{err}");
    assert!(!a.join(".git/MERGE_HEAD").exists());
    assert_eq!(read(&a, "seed"), "one\nmine\nthree\n");
    assert_eq!(said(&a, &["status", "--porcelain"]), "");
    assert_eq!(said(&a, &["log", "-1", "--format=%s"]), "feat: mine");
}

// Mutation that fails it: an edit nobody saved overwritten by the merge.
#[test]
fn an_edit_that_is_not_saved_is_left_where_the_merge_would_change_its_file() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    theirs(&remote, "seed", "one\ntheirs\nthree\n");
    write(&a, "seed", "an edit\n");
    write(&a, "mine", "mine\n");
    let err = failed(save(&a, &["-m", "feat: mine", "mine"]));
    assert!(err.contains("seed"), "git names the file: {err}");
    assert_eq!(read(&a, "seed"), "an edit\n");
    assert!(!a.join(".git/MERGE_HEAD").exists());
}

// Mutation that fails it: a merge made in the tree, which git refuses while anything is staged, or a
// clone moved over what is in it.
#[test]
fn what_is_staged_edited_or_new_beside_a_merge_is_as_it_was() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    for path in ["staged", "edited"] {
        write(&a, path, "first\n");
    }
    let ran = save(&a, &["-m", "feat: first", "staged", "edited"]);
    landed(&remote, &a, "main", &ran);
    theirs(&remote, "seed", "theirs\n");
    write(&a, "staged", "second\n");
    git_in(&a, &["add", "staged"]);
    write(&a, "edited", "second\n");
    write(&a, "new", "new\n");
    write(&a, "mine", "mine\n");
    let ran = save(&a, &["-m", "feat: mine", "mine"]);
    landed(&remote, &a, "main", &ran);
    assert_eq!(read(&a, "seed"), "theirs\n");
    assert_eq!(
        said(&a, &["status", "--porcelain"]),
        " M edited\nM  staged\n?? new"
    );
    assert_eq!(read(&a, "staged"), "second\n");
}

// Mutation that fails it: an open merge ended, or gone on under, by a save.
#[test]
fn a_merge_that_is_open_is_as_it_was_after_a_save() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    write(&a, "seed", "mine\n");
    let mine = committed(&a, "seed", "feat: mine");
    theirs(&remote, "seed", "theirs\n");
    git_in(&a, &["fetch", "-q", "origin"]);
    let merge = git()
        .arg("-C")
        .arg(&a)
        .args(["merge", "-q", "origin/main"])
        .output()
        .unwrap();
    assert!(!merge.status.success(), "the fixture conflicts");
    write(&a, "seed", "both\n");
    git_in(&a, &["add", "seed"]);
    for args in [&[][..], &["-m", "feat: both", "seed"]] {
        let err = failed(save(&a, args));
        assert!(err.contains("a merge is open here"), "{err}");
        assert_eq!(
            (head(&a), read(&a, "seed")),
            (mine.clone(), "both\n".into())
        );
        assert!(a.join(".git/MERGE_HEAD").exists());
    }
    // ended by its owner, it is what the next save pushes
    git_in(&a, &["commit", "-q", "-m", "feat: both"]);
    let ran = save(&a, &[]);
    landed(&remote, &a, "main", &ran);
}
