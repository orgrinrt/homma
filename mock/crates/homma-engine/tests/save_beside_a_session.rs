//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma save` in a clone where another session commits meanwhile, or a hook sends the commit
//! elsewhere: what is told as saved is what the branch holds.

#![cfg(unix)]

mod support;

use std::path::PathBuf;

use support::git_in;
use support::remote::{Ran, Remote, failed, head, hook, said, save, write};

/// A save of `mine` in a clone where another session's commit of `path` as `text`, held in its hook
/// until the save's own hook runs, lands before that one ends as `exits`.
fn beside_another_s_commit(path: &str, text: &str, exits: &str) -> (Remote, PathBuf, Ran) {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    write(&a, path, text);
    git_in(&a, &["add", path]);
    // the other's hook lets go once the save's own hook runs, which waits for the other's commit
    hook(
        &a,
        "commit-msg",
        &format!(
            "if grep -q other \"$1\"; then\n\
             touch .git/theirs; n=0\n\
             while [ ! -e .git/mine ] && [ $n -lt 200 ]; do sleep 0.05; n=$((n + 1)); done\n\
             else\n\
             touch .git/mine; n=0\n\
             while ! git ls-tree --name-only refs/heads/main | grep -qx '{path}' && [ $n -lt 200 ]; \
             do sleep 0.05; n=$((n + 1)); done\n\
             echo 'subject refused' >&2; exit {exits}\n\
             fi"
        ),
    );
    let mut theirs = support::git()
        .arg("-C")
        .arg(&a)
        .args(["commit", "-q", "-m", "feat: other"])
        .spawn()
        .unwrap();
    while !a.join(".git/theirs").exists() {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    write(&a, "mine", "mine\n");
    let ran = save(&a, &["-m", "feat: mine", "mine"]);
    assert!(theirs.wait().unwrap().success());
    // told by what it holds: two commits open in one clone write their messages to one file
    let last = said(&a, &["show", "--format=", "HEAD", "--", path]);
    let first = text.lines().next().unwrap();
    assert!(
        last.contains(&format!("+{first}")),
        "the other session's commit is the last: {last}"
    );
    (remote, a, ran)
}

// Mutation that fails it: the branch having moved taken for the save's own commit having been made.
#[test]
fn a_commit_refused_while_another_session_s_lands_is_not_told_as_saved() {
    for exits in ["1", "0"] {
        let (remote, a, ran) = beside_another_s_commit("other", "other\n", exits);
        let err = failed(ran);
        assert!(err.starts_with("homma: nothing was committed"), "{err}");
        assert_eq!(said(&a, &["status", "--porcelain"]), "A  mine");
        assert_ne!(remote.tip("main"), head(&a), "nothing is pushed");
    }
}

// Mutation that fails it: the files that changed on the branch asked for by their names, by which the
// other session's older version of the same file is the save's own.
#[test]
fn another_session_s_version_of_the_same_file_is_not_told_as_the_one_saved() {
    for exits in ["1", "0"] {
        let (remote, a, ran) = beside_another_s_commit("mine", "older\n", exits);
        let err = failed(ran);
        assert!(err.starts_with("homma: nothing was committed"), "{err}");
        assert_eq!(said(&a, &["show", "HEAD:mine"]), "older");
        // the edit is staged still
        assert_eq!(said(&a, &["show", ":mine"]), "mine");
        assert_eq!(said(&a, &["status", "--porcelain"]), "M  mine");
        assert_ne!(remote.tip("main"), head(&a), "nothing is pushed");
    }
}

// Mutation that fails it: a refusal told where the other session's commit holds the very edit, which
// is then on the branch.
#[test]
fn another_session_s_commit_of_the_same_edit_is_saved() {
    let (remote, a, ran) = beside_another_s_commit("mine", "mine\n", "1");
    assert_eq!((ran.0, ran.2.as_str()), (Some(0), ""), "{}", ran.1);
    assert_eq!(remote.tip("main"), head(&a));
    assert_eq!(said(&a, &["status", "--porcelain"]), "");
}

// Mutation that fails it: a commit on another branch told as one the next save pushes.
#[test]
fn a_commit_a_hook_sends_to_another_branch_is_said_to_be_there() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    git_in(&a, &["branch", "other"]);
    let main = remote.tip("main");
    hook(&a, "pre-commit", "git symbolic-ref HEAD refs/heads/other");
    write(&a, "mine", "mine\n");
    let err = failed(save(&a, &["-m", "feat: mine", "mine"]));
    assert!(err.contains("is committed on another branch"), "{err}");
    assert!(!err.contains("`homma save`"), "{err}");
    assert_eq!(remote.tip("main"), main);
    assert_eq!(remote.tip("other"), "");
    assert_eq!(said(&a, &["show", "other:mine"]), "mine");
}

// Mutation that fails it: the commit asked for on the branch only where the branch did not move.
#[test]
fn a_commit_sent_to_another_branch_is_said_to_be_there_where_the_first_one_moved_too() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    git_in(&a, &["branch", "other"]);
    let main = remote.tip("main");
    hook(
        &a,
        "pre-commit",
        "c=$(git commit-tree 'refs/heads/main^{tree}' -p refs/heads/main -m 'feat: theirs')\n\
         git update-ref refs/heads/main \"$c\"\n\
         git symbolic-ref HEAD refs/heads/other",
    );
    write(&a, "mine", "mine\n");
    let err = failed(save(&a, &["-m", "feat: mine", "mine"]));
    assert!(err.contains("is committed on another branch"), "{err}");
    assert_eq!(remote.tip("main"), main, "nothing is pushed");
    assert_eq!(said(&a, &["show", "other:mine"]), "mine");
    assert_eq!(
        said(&a, &["log", "-1", "--format=%s", "main"]),
        "feat: theirs"
    );
}
