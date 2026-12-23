//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma save` in a clone where another session commits meanwhile, or a hook sends the commit
//! elsewhere: what is told as saved is what the branch holds.

#![cfg(unix)]

mod support;

use std::path::{Path, PathBuf};

use support::git_in;
use support::remote::{Ran, Remote, committed, failed, head, hook, said, save, write};

/// What `saves` gave in the clone `a`, where another session's commit of what is staged there, held
/// in its hook until the save's own hook runs, lands before that one ends as `exits`.
fn beside(a: &Path, exits: &str, saves: impl FnOnce() -> Ran) -> Ran {
    let before = head(a);
    // the other's hook lets go once the save's own hook runs, which waits for the other's commit
    hook(
        a,
        "commit-msg",
        &format!(
            "if grep -q other \"$1\"; then\n\
             touch .git/theirs; n=0\n\
             while [ ! -e .git/mine ] && [ $n -lt 200 ]; do sleep 0.05; n=$((n + 1)); done\n\
             else\n\
             touch .git/mine; n=0\n\
             while [ \"$(git rev-parse refs/heads/main)\" = {before} ] && [ $n -lt 200 ]; \
             do sleep 0.05; n=$((n + 1)); done\n\
             echo 'subject refused' >&2; exit {exits}\n\
             fi"
        ),
    );
    let mut theirs = support::git()
        .arg("-C")
        .arg(a)
        .args(["commit", "-q", "-m", "feat: other"])
        .spawn()
        .unwrap();
    while !a.join(".git/theirs").exists() {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let ran = saves();
    assert!(theirs.wait().unwrap().success());
    assert_eq!(
        said(a, &["rev-parse", "HEAD^"]),
        before,
        "one commit landed"
    );
    ran
}

/// A save of `mine` in a clone where another session's commit of `path` as `text` lands meanwhile.
fn beside_another_s_commit(path: &str, text: &str, exits: &str) -> (Remote, PathBuf, Ran) {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    write(&a, path, text);
    git_in(&a, &["add", path]);
    let ran = beside(&a, exits, || {
        write(&a, "mine", "mine\n");
        save(&a, &["-m", "feat: mine", "mine"])
    });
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

// Mutation that fails it: what is staged listed from the directory of the call and looked for by name
// in what differs, listed from the top, so that nothing is found to differ.
#[test]
fn another_session_s_version_is_not_told_as_the_one_saved_from_below_the_top() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    git_in(&a, &["config", "diff.relative", "true"]);
    write(&a, "sub/mine", "older\n");
    git_in(&a, &["add", "sub/mine"]);
    let err = failed(beside(&a, "1", || {
        write(&a, "sub/mine", "mine\n");
        save(&a.join("sub"), &["-m", "feat: mine", "mine"])
    }));
    assert!(err.starts_with("homma: nothing was committed"), "{err}");
    assert_eq!(said(&a, &["show", "HEAD:sub/mine"]), "older");
    assert_eq!(said(&a, &["show", ":sub/mine"]), "mine");
    assert_ne!(remote.tip("main"), head(&a), "nothing is pushed");
}

// Mutation that fails it: only the paths that differed from the last commit held against the branch.
#[test]
fn another_session_s_version_of_a_path_that_did_not_change_is_not_told_as_saved() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    write(&a, "mine", "mine\n");
    write(&a, "seed", "theirs\n");
    git_in(&a, &["add", "mine", "seed"]);
    let err = failed(beside(&a, "1", || {
        write(&a, "seed", "one\ntwo\nthree\n");
        save(&a, &["-m", "feat: mine", "mine", "seed"])
    }));
    assert!(err.starts_with("homma: nothing was committed"), "{err}");
    assert_eq!(said(&a, &["show", "HEAD:seed"]), "theirs");
    assert_ne!(remote.tip("main"), head(&a), "nothing is pushed");
}

// Mutation that fails it: git asked what differs with the submodules the repository has it ignore
// left out, by which the branch holds whatever commit of one.
#[test]
fn another_session_s_commit_of_an_ignored_submodule_is_not_told_as_saved() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    let inner = a.join("inner");
    git_in(&a, &["init", "-q", "-b", "main", "inner"]);
    remote.settle(&inner);
    write(&inner, "f", "f\n");
    let first = committed(&inner, "f", "feat: first");
    write(&inner, "f", "g\n");
    let second = committed(&inner, "f", "feat: second");
    write(
        &a,
        ".gitmodules",
        "[submodule \"inner\"]\n\tpath = inner\n\turl = ./inner\n\tignore = all\n",
    );
    let at = |commit: &str| {
        let entry = format!("160000,{commit},inner");
        git_in(&a, &["update-index", "--add", "--cacheinfo", &entry]);
    };
    git_in(&inner, &["checkout", "-q", &first]);
    at(&first);
    committed(&a, ".gitmodules", "feat: a submodule");
    git_in(&a, &["push", "-q", "origin", "main"]);

    write(&a, "mine", "mine\n");
    git_in(&a, &["add", "mine"]);
    at(&second);
    let err = failed(beside(&a, "1", || {
        save(&a, &["-m", "feat: mine", "mine", "inner"])
    }));
    assert!(err.starts_with("homma: nothing was committed"), "{err}");
    assert_eq!(said(&a, &["rev-parse", "HEAD:inner"]), second);
    assert_eq!(said(&a, &["rev-parse", ":inner"]), first);
    assert_ne!(remote.tip("main"), head(&a), "nothing is pushed");
}

// Mutation that fails it: the branch taken to hold what was staged where that could not be written as
// a tree, which a file in conflict beside prevents.
#[test]
fn a_commit_refused_beside_a_file_in_conflict_is_not_told_as_saved() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    write(&a, "seed", "stashed\n");
    git_in(&a, &["stash", "-q"]);
    write(&a, "seed", "since\n");
    committed(&a, "seed", "feat: since");
    git_in(&a, &["push", "-q", "origin", "main"]);
    let popped = support::git()
        .arg("-C")
        .arg(&a)
        .args(["stash", "pop", "-q"])
        .output()
        .unwrap();
    assert!(!popped.status.success(), "the stash conflicts");
    let main = remote.tip("main");
    // the branch moves while the commit is open, over which git refuses it
    hook(
        &a,
        "commit-msg",
        "c=$(git commit-tree 'refs/heads/main^{tree}' -p refs/heads/main -m 'feat: theirs')\n\
         git update-ref refs/heads/main \"$c\"",
    );
    write(&a, "mine", "mine\n");
    let err = failed(save(&a, &["-m", "feat: mine", "mine"]));
    assert!(err.starts_with("homma: nothing was committed"), "{err}");
    assert_eq!(said(&a, &["log", "-1", "--format=%s"]), "feat: theirs");
    assert_eq!(said(&a, &["status", "--porcelain"]), "A  mine\nUU seed");
    assert_eq!(remote.tip("main"), main, "nothing is pushed");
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
    // from the top, and from below it with git told to list what is there alone
    for (here, relative) in [("", "false"), ("sub", "true")] {
        let remote = Remote::seeded();
        let a = remote.clone_named("a");
        git_in(&a, &["config", "diff.relative", relative]);
        git_in(&a, &["branch", "other"]);
        let main = remote.tip("main");
        hook(
            &a,
            "pre-commit",
            "c=$(git commit-tree 'refs/heads/main^{tree}' -p refs/heads/main -m 'feat: theirs')\n\
             git update-ref refs/heads/main \"$c\"\n\
             git symbolic-ref HEAD refs/heads/other",
        );
        let here = a.join(here);
        write(&here, "mine", "mine\n");
        let err = failed(save(&here, &["-m", "feat: mine", "mine"]));
        assert!(err.contains("is committed on another branch"), "{err}");
        assert_eq!(remote.tip("main"), main, "nothing is pushed");
        assert_eq!(said(&here, &["show", "other:./mine"]), "mine");
        assert_eq!(
            said(&a, &["log", "-1", "--format=%s", "main"]),
            "feat: theirs"
        );
    }
}
