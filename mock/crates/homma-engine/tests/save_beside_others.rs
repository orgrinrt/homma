//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma save` where something else is in the clone or on the remote that it could take for its
//! own, lose or tell: a tag of the branch's name, a hook that moves the head or writes over a file,
//! an ignored file, a credential in an address, a sequence half done.

#![cfg(unix)]

mod support;

use support::git_in;
use support::remote::{
    Remote,
    committed,
    failed,
    head,
    hook,
    hooked,
    landed,
    read,
    said,
    save,
    theirs,
    write,
};

// Mutation that fails it: the branch read by git's short name for it, which is `heads/main` beside a
// tag `main`, and pushed as a branch of that name.
#[test]
fn a_tag_of_the_branch_s_name_is_never_taken_for_it() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    git_in(&a, &["tag", "main"]);
    let tag = said(&a, &["rev-parse", "refs/tags/main"]);
    write(&a, "mine", "mine\n");
    let ran = save(&a, &["-m", "feat: mine", "mine"]);
    landed(&remote, &a, "main", &ran);
    assert_eq!(
        said(&remote.git_dir(), &["for-each-ref", "--format=%(refname)"]),
        "refs/heads/main"
    );
    assert_eq!(said(&a, &["rev-parse", "refs/tags/main"]), tag);
}

// Mutation that fails it: what the head is at pushed as the branch, whichever branch it is on by
// then.
#[test]
fn a_head_moved_by_a_hook_pushes_nothing_of_the_other_branch() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    git_in(&a, &["switch", "-q", "-c", "other"]);
    write(&a, "other", "other\n");
    let other = committed(&a, "other", "feat: other work");
    git_in(&a, &["switch", "-q", "main"]);
    hook(&a, "post-commit", "git switch -q other");
    write(&a, "mine", "mine\n");
    let (code, out, err) = save(&a, &["-m", "feat: mine", "mine"]);
    assert_eq!((code, err.as_str()), (Some(0), ""), "{out}");
    assert_eq!(
        remote.tip("main"),
        said(&a, &["rev-parse", "refs/heads/main"])
    );
    assert_eq!(
        said(&remote.git_dir(), &["log", "--format=%s", "main"]),
        "feat: mine\nfeat: seed"
    );
    assert_eq!(head(&a), other, "the hook's own doing is left");
    // and where the remote moved, a clone on another branch is not moved to the merge
    git_in(&a, &["switch", "-q", "main"]);
    theirs(&remote, "theirs", "theirs\n");
    write(&a, "more", "more\n");
    let err = failed(save(&a, &["-m", "feat: more", "more"]));
    assert!(err.contains("no longer the branch checked out"), "{err}");
    assert_eq!(head(&a), other);
}

// Mutation that fails it: `origin` taken for a branch git lists nothing of yet.
#[test]
fn the_first_commit_of_a_clone_lands_on_the_remote_its_settings_name() {
    let remote = Remote::empty();
    git_in(remote.dir.path(), &[
        "clone",
        "-q",
        "-o",
        "hub",
        "remote.git",
        "a",
    ]);
    let a = remote.dir.path().join("a");
    remote.settle(&a);
    write(&a, "first", "first\n");
    let (code, out, err) = save(&a, &["-m", "feat: first", "first"]);
    assert_eq!((code, err.as_str()), (Some(0), ""));
    assert!(out.contains(" on hub/main"), "{out}");
    assert_eq!(remote.tip("main"), head(&a));

    let origin = Remote::empty();
    let two = Remote::empty();
    let a = origin.clone_named("a");
    git_in(&a, &[
        "remote",
        "add",
        "two",
        two.git_dir().to_str().unwrap(),
    ]);
    git_in(&a, &["config", "remote.pushDefault", "two"]);
    write(&a, "first", "first\n");
    let (code, out, err) = save(&a, &["-m", "feat: first", "first"]);
    assert_eq!((code, err.as_str()), (Some(0), ""));
    assert!(out.contains(" on two/main"), "{out}");
    assert_eq!(
        (two.tip("main"), origin.tip("main")),
        (head(&a), String::new())
    );
}

// Mutation that fails it: the command git ran printed as it was, with the address in it.
#[test]
fn an_address_s_credential_is_in_no_word_that_is_printed() {
    let secret = "s3cr3t-token";
    let address = format!("http://me:{secret}@127.0.0.1:1/r.git");
    let remote = Remote::seeded();
    for settings in [
        &["remote", "set-url", "--push", "origin", &address][..],
        &["remote", "set-url", "origin", &address],
        &["config", "branch.main.pushRemote", &address],
    ] {
        let a = remote.clone_named(&format!("a{}", settings.len()));
        git_in(&a, settings);
        write(&a, "mine", "mine\n");
        let (code, out, err) = save(&a, &["-m", "feat: mine", "mine"]);
        assert_eq!((code, out.as_str()), (Some(1), ""), "{settings:?}");
        assert!(err.contains("is committed and not on "), "{err}");
        assert!(!err.contains(secret), "the credential is printed");
    }
}

// Mutation that fails it: an ignored file written over as git does by default, or an edit stashed
// and put back as the person's settings say.
#[test]
fn an_ignored_file_and_an_edit_are_not_moved_over() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    write(&a, ".git/info/exclude", "local.toml\n");
    write(&a, "local.toml", "the only copy\n");
    write(&a, "mine", "mine\n");
    let main = theirs(&remote, "local.toml", "theirs\n");
    let err = failed(save(&a, &["-m", "feat: mine", "mine"]));
    assert!(err.contains("could not be moved to the merge"), "{err}");
    assert!(err.contains("then\n"), "it says what comes first: {err}");
    assert_eq!(read(&a, "local.toml"), "the only copy\n");
    assert_eq!(remote.tip("main"), main, "nothing is pushed");

    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    git_in(&a, &["config", "merge.autostash", "true"]);
    let main = theirs(&remote, "seed", "one\ntheirs\nthree\n");
    write(&a, "seed", "one\nan edit\nthree\n");
    write(&a, "mine", "mine\n");
    let err = failed(save(&a, &["-m", "feat: mine", "mine"]));
    assert!(err.contains("could not be moved to the merge"), "{err}");
    assert_eq!(read(&a, "seed"), "one\nan edit\nthree\n");
    assert_eq!(said(&a, &["stash", "list"]), "");
    assert_eq!(remote.tip("main"), main);
}

// Mutation that fails it: a path in no tree called unknown, though a commit still owed took it away.
#[test]
fn a_path_taken_away_is_landed_by_the_same_line_after_a_refusal() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    remote.refuse(true);
    std::fs::remove_file(a.join("seed")).unwrap();
    let line = ["-m", "feat: gone", "seed"];
    failed(save(&a, &line));
    remote.refuse(false);
    let ran = save(&a, &line);
    landed(&remote, &a, "main", &ran);
    assert!(ran.1.ends_with(", no change in seed\n"), "{}", ran.1);
    // once it landed, the name is one nothing is behind
    let err = failed(save(&a, &line));
    assert!(err.starts_with("homma: `seed` names nothing"), "{err}");
}

// Mutation that fails it: a failure after the commit told as there being none; or the files left
// behind not told.
#[test]
fn an_index_left_locked_after_the_commit_does_not_stop_the_save() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    hook(&a, "pre-commit", "echo made > made; git add made");
    hook(&a, "post-commit", "touch .git/index.lock");
    write(&a, "mine", "mine\n");
    let ran = save(&a, &["-m", "feat: mine", "mine"]);
    landed(&remote, &a, "main", &ran);
    assert!(
        ran.1.ends_with(", the index left behind at made\n"),
        "{}",
        ran.1
    );
}

// Mutation that fails it: a file staged before the call taken for another session's, though it is
// one that was asked for, which leaves the index at what the hook wrote over.
#[test]
fn a_file_a_hook_rewrites_is_clean_after_though_it_was_staged_before() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    write(&a, "mine", "raw\n");
    write(&a, "beside", "staged\n");
    git_in(&a, &["add", "mine", "beside"]);
    hook(&a, "pre-commit", "echo formatted > mine; git add mine");
    let ran = save(&a, &["-m", "feat: mine", "mine"]);
    landed(&remote, &a, "main", &ran);
    assert_eq!(said(&a, &["show", "HEAD:mine"]), "formatted");
    assert_eq!(said(&a, &["status", "--porcelain"]), "A  beside");
    // a file of another session's that the hook stages too stays as that session staged it
    write(&a, "beside", "theirs\n");
    git_in(&a, &["add", "beside"]);
    hook(&a, "pre-commit", "echo hook > beside; git add beside");
    write(&a, "mine", "again\n");
    let ran = save(&a, &["-m", "feat: again", "mine"]);
    landed(&remote, &a, "main", &ran);
    assert_eq!(said(&a, &["show", ":beside"]), "theirs");
}

// Mutation that fails it: the heads of a pick and a revert alone looked for, which are gone between
// two of a sequence.
#[test]
fn a_pick_a_revert_and_a_sequence_between_two_are_refused() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    git_in(&a, &["switch", "-q", "-c", "side"]);
    write(&a, "seed", "side\n");
    let first = committed(&a, "seed", "feat: side one");
    write(&a, "side", "side\n");
    let second = committed(&a, "side", "feat: side two");
    git_in(&a, &["switch", "-q", "main"]);
    write(&a, "seed", "mine\n");
    committed(&a, "seed", "feat: mine");
    let before = remote.tip("main");
    let stops = |args: &[&str]| {
        let out = support::git()
            .arg("-C")
            .arg(&a)
            .args(args)
            .output()
            .unwrap();
        assert!(!out.status.success(), "the fixture conflicts: {args:?}");
    };
    let open = |what: &str| {
        let err = failed(save(&a, &[]));
        assert!(err.contains(&format!("a {what} is open here")), "{err}");
        assert_eq!(remote.tip("main"), before);
    };
    stops(&["cherry-pick", &first, &second]);
    open("cherry-pick");
    write(&a, "seed", "both\n");
    git_in(&a, &["add", "seed"]);
    git_in(&a, &["commit", "-q", "-m", "feat: side one"]);
    assert!(!a.join(".git/CHERRY_PICK_HEAD").exists(), "between the two");
    open("sequence of picks or reverts");
    git_in(&a, &["cherry-pick", "--quit"]);
    stops(&["revert", "--no-edit", "HEAD~1"]);
    open("revert");
}

// Mutation that fails it: what a push said taken over what the remote holds.
#[test]
fn a_push_that_says_it_failed_and_landed_is_saved() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    // one try, so no second one finds the commit there
    let manifest = format!("{}\n[save]\ntries = 1\n", support::minimal_config_toml());
    write(&a, "homma.toml", &manifest);
    hook(
        &a,
        "pre-push",
        "[ -z \"$NESTED\" ] || exit 0; NESTED=1 git push -q origin main; echo no >&2; exit 1",
    );
    write(&a, "mine", "mine\n");
    let ran = save(&a, &["-m", "feat: mine", "mine"]);
    landed(&remote, &a, "main", &ran);
}

// Mutation that fails it: an exit of 0 on the word of the push, where the remote cannot be asked.
#[test]
fn a_push_that_was_taken_and_cannot_be_read_back_is_not_confirmed() {
    let remote = Remote::seeded();
    let (root, a) = hooked(&remote);
    hook(&root, "post-receive", "mv HEAD gone");
    write(&a, "mine", "mine\n");
    let err = failed(save(&a, &["-m", "feat: mine", "mine"]));
    assert!(
        err.contains("is pushed and not confirmed on origin/main"),
        "{err}"
    );
    assert!(err.contains("could not be read"), "{err}");
}

/// `other`, staged by another session, in a commit that is held in its hook until `mine` is staged,
/// and lands before the hook of the save's own commit ends as `exits`.
fn beside_another_s_commit(
    exits: &str,
) -> (Remote, std::path::PathBuf, (Option<i32>, String, String)) {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    write(&a, "other", "other\n");
    git_in(&a, &["add", "other"]);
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
             while ! git ls-tree --name-only refs/heads/main | grep -q other && [ $n -lt 200 ]; do \
             sleep 0.05; n=$((n + 1)); done\n\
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
    let last = said(&a, &["show", "--name-only", "--format=", "HEAD"]);
    assert_eq!(last, "other", "the other session's commit is the last");
    (remote, a, ran)
}

// Mutation that fails it: the branch having moved taken for the save's own commit having been made.
#[test]
fn a_commit_refused_while_another_session_s_lands_is_not_told_as_saved() {
    for exits in ["1", "0"] {
        let (remote, a, ran) = beside_another_s_commit(exits);
        let err = failed(ran);
        assert!(err.starts_with("homma: nothing was committed"), "{err}");
        assert_eq!(said(&a, &["status", "--porcelain"]), "A  mine");
        assert_ne!(remote.tip("main"), head(&a), "nothing is pushed");
    }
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
}

// Mutation that fails it: the address a hook was handed left in its words, or a remote named by its
// address shown as it is named, in the answer or in the subject of the merge.
#[test]
fn an_address_a_hook_prints_is_said_without_its_credential() {
    let secret = "s3cr3t-token";
    let remote = Remote::seeded();
    let address = format!("ssh://me:{secret}@host{}", remote.git_dir().display());
    // a transport that runs the other side's command here, so the address answers
    let ssh = remote.dir.path().join("ssh");
    std::fs::write(
        &ssh,
        "#!/bin/sh\n[ \"$1\" != -G ] || exit 1\nfor last; do :; done\nexec sh -c \"$last\"\n",
    )
    .unwrap();
    let run = |a: &std::path::Path, args: &[&str]| {
        let out = support::bin()
            .current_dir(a)
            .env("GIT_SSH_COMMAND", format!("sh {}", ssh.display()))
            .env("GIT_SSH_VARIANT", "simple")
            .arg("save")
            .args(args)
            .output()
            .unwrap();
        (
            out.status.code(),
            String::from_utf8(out.stdout).unwrap(),
            String::from_utf8(out.stderr).unwrap(),
        )
    };
    let a = remote.clone_named("a");
    git_in(&a, &["remote", "set-url", "origin", &address]);
    hook(&a, "pre-push", "echo \"no push of this to $2\"; exit 1");
    write(&a, "mine", "mine\n");
    let err = failed(run(&a, &["-m", "feat: mine", "mine"]));
    assert!(err.contains("no push of this to origin"), "{err}");
    assert!(!err.contains(secret), "the credential is printed");

    // a remote named by its address, and a merge that names it
    let b = remote.clone_named("b");
    git_in(&b, &["config", &format!("remote.{address}.url"), &address]);
    git_in(&b, &["config", "branch.main.pushRemote", &address]);
    let c = remote.clone_named("c");
    write(&c, "theirs", "theirs\n");
    committed(&c, "theirs", "feat: theirs");
    git_in(&c, &["push", "-q", "origin", "main"]);
    write(&b, "mine", "mine\n");
    let (code, out, err) = run(&b, &["-m", "feat: mine", "mine"]);
    assert_eq!((code, err.as_str()), (Some(0), ""));
    let subject = said(&b, &["log", "-1", "--format=%s"]);
    assert!(
        subject.starts_with("chore: merge ssh://host/"),
        "the merge names it"
    );
    assert!(
        !out.contains(secret) && !subject.contains(secret),
        "the credential is kept"
    );
}

// Mutation that fails it: one of two push addresses read for both.
#[test]
fn a_remote_pushed_to_at_two_addresses_is_refused_before_the_commit() {
    let remote = Remote::seeded();
    let other = Remote::empty();
    let a = remote.clone_named("a");
    let before = head(&a);
    for address in [remote.git_dir(), other.git_dir()] {
        git_in(&a, &[
            "remote",
            "set-url",
            "--add",
            "--push",
            "origin",
            address.to_str().unwrap(),
        ]);
    }
    write(&a, "mine", "mine\n");
    let err = failed(save(&a, &["-m", "feat: mine", "mine"]));
    assert!(err.contains("`origin`, which has 2"), "{err}");
    assert_eq!((head(&a), remote.tip("main")), (before.clone(), before));
}

// Mutation that fails it: the files left behind named by a save alone.
#[test]
fn a_refusal_names_the_files_the_index_is_left_behind_at() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    remote.refuse(true);
    hook(&a, "pre-commit", "echo made > made; git add made");
    hook(&a, "post-commit", "touch .git/index.lock");
    write(&a, "mine", "mine\n");
    let err = failed(save(&a, &["-m", "feat: mine", "mine"]));
    let line = err.lines().next().unwrap();
    assert!(
        line.ends_with("pushes it, the index left behind at made"),
        "{err}"
    );
}
