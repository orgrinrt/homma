//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma save` pushes one branch and leaves the clone at it, whatever the person set for a push or a
//! merge, and says what it could not read back.

#![cfg(unix)]

mod support;

use support::git_in;
use support::remote::{
    Remote,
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

// Mutation that fails it: the push made without a word on tags, by which this setting has it take one.
#[test]
fn no_tag_of_the_clone_goes_with_the_branch() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    git_in(&a, &["config", "push.followTags", "true"]);
    git_in(&a, &["tag", "-a", "v9", "-m", "a tag"]);
    write(&a, "mine", "mine\n");
    let ran = save(&a, &["-m", "feat: mine", "mine"]);
    landed(&remote, &a, "main", &ran);
    assert_eq!(
        said(&remote.git_dir(), &["for-each-ref", "--format=%(refname)"]),
        "refs/heads/main"
    );
}

// Mutation that fails it: what is staged listed as the setting has it, by which a file outside the
// directory of the call is left behind in the index and not named.
#[test]
fn a_file_a_hook_stages_outside_the_directory_is_clean_after_under_a_relative_diff() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    git_in(&a, &["config", "diff.relative", "true"]);
    hook(&a, "pre-commit", "echo hooked > seed; git add seed");
    write(&a, "sub/mine", "mine\n");
    let ran = save(&a.join("sub"), &["-m", "feat: mine", "mine"]);
    landed(&remote, &a, "main", &ran);
    assert_eq!(said(&a, &["show", "HEAD:seed"]), "hooked");
    assert_eq!(said(&a, &["status", "--porcelain"]), "");
}

// Mutation that fails it: the move left to the branch's merge options, under which it stages the other
// side's files, moves nothing and exits 0.
#[test]
fn a_branch_that_moved_leaves_the_clone_at_what_was_pushed_under_a_squash_too() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    git_in(&a, &["config", "branch.main.mergeoptions", "--squash"]);
    theirs(&remote, "theirs", "theirs\n");
    write(&a, "mine", "mine\n");
    let ran = save(&a, &["-m", "feat: mine", "mine"]);
    landed(&remote, &a, "main", &ran);
    assert_eq!(remote.tip("main"), head(&a));
    assert_eq!(read(&a, "theirs"), "theirs\n");
    assert_eq!(said(&a, &["status", "--porcelain"]), "");
}

// Mutation that fails it: what the remote then holds told as known where it could not be brought, by
// which the branch is said not to hold what was pushed.
#[test]
fn a_branch_whose_commit_cannot_be_brought_once_pushed_to_could_not_be_read() {
    let remote = Remote::seeded();
    let (root, a) = hooked(&remote);
    // another's commit over the one pushed, of a file whose text is then lost there
    hook(
        &root,
        "post-receive",
        "export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t\n\
         blob=$(echo lost | git hash-object -w --stdin)\n\
         tree=$(printf '100644 blob %s\\tlost\\n' \"$blob\" | git mktree)\n\
         over=$(git commit-tree \"$tree\" -p refs/heads/main -m 'feat: over')\n\
         git update-ref refs/heads/main \"$over\"\n\
         rm -f \"objects/$(echo \"$blob\" | cut -c1-2)/$(echo \"$blob\" | cut -c3-)\"",
    );
    write(&a, "mine", "mine\n");
    let err = failed(save(&a, &["-m", "feat: mine", "mine"]));
    assert!(
        err.contains("is pushed and not confirmed on origin/main"),
        "{err}"
    );
    assert!(
        err.contains("the push was taken and the branch there could not be read"),
        "{err}"
    );
}

// Mutation that fails it: the push left to the settings, under which git cannot send a submodule
// beside a commit and fails, and under `only` leaves the branch and ends well; or no submodule looked
// at where the person has git do so, or one where they do not.
#[test]
fn a_save_pushes_no_submodule_and_checks_one_where_the_settings_look_at_it() {
    for (value, looks) in [("no", false), ("on-demand", true), ("check", true), ("only", true)] {
        let remote = Remote::seeded();
        let a = remote.clone_named("a");
        let theirs = Remote::seeded();
        let sub = a.join("sub");
        git_in(&a, &[
            "clone",
            "-q",
            theirs.git_dir().to_str().unwrap(),
            "sub",
        ]);
        theirs.settle(&sub);
        git_in(&sub, &[
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "feat: unsaid",
        ]);
        write(
            &a,
            ".gitmodules",
            "[submodule \"sub\"]\n\tpath = sub\n\turl = ../sub\n",
        );
        git_in(&a, &["add", "sub", ".gitmodules"]);
        git_in(&a, &["config", "push.recurseSubmodules", value]);
        let (before, was) = (remote.tip("main"), theirs.tip("main"));
        let ran = save(&a, &["-m", "feat: name it", "sub", ".gitmodules"]);
        assert_eq!(theirs.tip("main"), was, "{value}");
        if looks {
            let said = failed(ran);
            assert!(
                said.contains("not be found on any remote"),
                "{value}: {said}"
            );
            assert_eq!(remote.tip("main"), before, "{value}");
            // once somebody can have it, the same commit is saved
            git_in(&sub, &["push", "-q", "origin", "main"]);
            let ran = save(&a, &[]);
            landed(&remote, &a, "main", &ran);
        } else {
            landed(&remote, &a, "main", &ran);
        }
    }
}
