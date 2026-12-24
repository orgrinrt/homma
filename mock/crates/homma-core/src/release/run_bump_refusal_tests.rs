//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What a bump that is refused puts back, what it leaves, and what it says of the rest.

use super::*;

#[test]
fn a_change_that_was_there_before_the_step_outlives_its_refusal() {
    // Mutation: the tree brought to the last commit takes with it what a run killed between its
    // writes and its commit left, and what a person staged.
    let f = generated("");
    let plan = patch(&f, &Updating::new(), true).unwrap().unwrap_err();
    put(&f, "lib.rs", "// staged");
    f.git(&["add", "lib.rs"]);
    put(&f, "lib.rs", "// and edited");
    put(&f, "new.rs", "// new");
    let before = f.git(&["status", "--porcelain"]);
    let runner = Updating::new();
    let forge = Recorder::default();
    let p = published();
    step_bump(
        &setup(&runner, &client(&forge), &p, "dev"),
        f.root(),
        &plan,
        None,
    )
    .unwrap_err();
    assert_eq!(f.git(&["status", "--porcelain"]), before);
    assert_eq!(f.git(&["show", ":lib.rs"]), "// staged");
    assert_eq!(read(&f, "lib.rs"), "// and edited");
    assert_eq!(read(&f, "new.rs"), "// new");
}

#[test]
fn an_edit_its_owner_told_git_to_pass_over_outlives_a_refusal() {
    // Mutation: the index set to a tree anew forgets what is set on an entry, and the edit is
    // listed as a change and written over.
    for flag in ["--skip-worktree", "--assume-unchanged"] {
        let f = commanded("exit 3\n");
        f.git(&["update-index", flag, "local.conf"]);
        put(&f, "local.conf", "mine\n");
        let before = stood(&f);
        refused(&f);
        assert_eq!(read(&f, "local.conf"), "mine\n", "{flag}");
        assert_eq!(stood(&f), before);
    }
}

#[test]
fn a_tracked_file_that_reads_as_changed_once_its_index_is_new_is_not_deleted() {
    // Mutation: everything that still differs taken for something the step made deletes a file
    // whose bytes are at odds with its attributes.
    let f = commanded("exit 3\n");
    put(&f, "crlf.txt", "one\r\ntwo\r\n");
    // older than the index, so git takes the file for the one it read and does not read it again
    let at = std::fs::File::options()
        .write(true)
        .open(f.root().join("crlf.txt"))
        .unwrap();
    at.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(60))
        .unwrap();
    land(&f);
    put(&f, ".gitattributes", "crlf.txt text eol=crlf\n");
    f.git(&["add", ".gitattributes"]);
    f.git(&["commit", "--quiet", "-m", "chore: say how it ends its lines"]);
    f.git(&["push", "--quiet", "origin", "dev"]);
    assert!(git::is_clean(f.root()).unwrap());
    let before = stood(&f);
    assert!(refused(&f).contains("sh broken.sh"));
    assert_eq!(read(&f, "crlf.txt"), "one\r\ntwo\r\n");
    assert_eq!(stood(&f), before);
}

#[test]
fn a_file_git_ignored_before_the_step_is_never_deleted() {
    // Mutation: a file listed as new after the step taken for one it made, whichever way the
    // rules that ignored it went.
    for script in [
        "echo '!ignored.txt' > .gitignore\nexit 3\n",
        "mkdir -p kept\necho '!*' > kept/.gitignore\nexit 3\n",
        ": > .git/info/exclude\nexit 3\n",
    ] {
        let f = commanded(script);
        put(&f, "ignored.txt", "kept\n");
        put(&f, "kept/token", "kept\n");
        put(&f, ".git/info/exclude", "kept/token\n");
        let tip = f.git(&["rev-parse", "dev"]);
        let said = refused(&f);
        assert_eq!(read(&f, "ignored.txt"), "kept\n", "{script}");
        assert_eq!(read(&f, "kept/token"), "kept\n", "{script}");
        assert_eq!(f.git(&["rev-parse", "dev"]), tip);
        // the rules of `info/exclude` are git's own and not put back, which is said
        assert_eq!(
            said.contains("not all of the tree could be put back") && said.contains("kept/token"),
            script.contains("info/exclude"),
            "{said}"
        );
    }
}

#[test]
fn what_could_not_be_put_back_is_named_with_the_refusal_and_the_rest_is_put_back() {
    // Mutation: the first failure ends the putting back, or is dropped, and the refusal reads as
    // if the tree were as it was; or the name is said without the reason.
    let f = commanded("git init -q aaa\necho x > zzz\necho 'no such page' >&2\nexit 3\n");
    let said = refused(&f);
    assert!(said.contains("no such page"), "{said}");
    assert!(
        said.contains("not all of the tree could be put back") && said.contains("aaa/ ("),
        "{said}"
    );
    assert!(!f.root().join("zzz").exists(), "what could be was");

    // a name that is not UTF-8 is not one this can take away
    let f = commanded("printf x > \"made/b$(printf '\\377')d.md\"\nexit 3\n");
    let said = refused(&f);
    assert!(
        said.contains("not all of the tree could be put back") && said.contains("made/b"),
        "{said}"
    );
}

#[test]
fn a_file_that_was_gone_before_the_step_is_gone_after_its_refusal() {
    // Mutation: a file the tree lacked before, made again by the step, left there.
    let f = commanded("exit 3\n");
    let plan = patch(&f, &Updating::new(), true).unwrap().unwrap_err();
    put(&f, "broken.sh", "echo again > lib.rs\nexit 3\n");
    std::fs::remove_file(f.root().join("lib.rs")).unwrap();
    let before = f.git(&["status", "--porcelain"]);
    let runner = Updating::new();
    let forge = Recorder::default();
    let p = published();
    let w = client(&forge);
    step_bump(&setup(&runner, &w, &p, "dev"), f.root(), &plan, None).unwrap_err();
    assert_eq!(f.git(&["status", "--porcelain"]), before);
    assert!(!f.root().join("lib.rs").exists());
}

#[test]
fn a_link_that_was_there_before_the_step_is_still_one_after_its_refusal() {
    // Mutation: a link read as the file it names is written back as a file, or taken for one that
    // was not there where it names nothing. The command writes to what the link names, so the bytes
    // of a file held for the link would be written where the link is.
    let f = commanded("echo theirs > lib.rs\nexit 3\n");
    let plan = patch(&f, &Updating::new(), true).unwrap().unwrap_err();
    for (link, to) in [("to-a-file", "lib.rs"), ("to-nothing", "nowhere")] {
        std::os::unix::fs::symlink(to, f.root().join(link)).unwrap();
    }
    let runner = Updating::new();
    let forge = Recorder::default();
    let p = published();
    let w = client(&forge);
    step_bump(&setup(&runner, &w, &p, "dev"), f.root(), &plan, None).unwrap_err();
    for (link, to) in [("to-a-file", "lib.rs"), ("to-nothing", "nowhere")] {
        let at = std::fs::read_link(f.root().join(link)).unwrap();
        assert_eq!(at, Path::new(to));
    }
}

#[test]
fn a_command_that_fails_refuses_the_bump_and_what_it_made_is_gone() {
    // Mutation: its exit passed over commits what it left half made; the untracked file it made
    // left behind refuses the next run; and what git ignored before the command ran, listed as
    // new once the command took it out of `.gitignore`, is a person's file and not the step's.
    let f = generated("pre-release-hook = [\"sh\", \"broken.sh\"]\n");
    put(
        &f,
        "broken.sh",
        "echo half > made/half.md\nrm make.sh\n: > .gitignore\necho 'no such page' >&2\nexit 3\n",
    );
    land(&f);
    put(&f, "ignored.txt", "kept\n");
    let before = stood(&f);
    let said = patch(&f, &Updating::new(), false).unwrap_err().to_string();
    assert!(
        said.contains("sh broken.sh") && said.contains("no such page"),
        "{said}"
    );
    assert_eq!(stood(&f), before);
    assert!(!f.root().join("made/half.md").exists());
    assert_eq!(read(&f, "make.sh"), MAKE);
    assert_eq!(read(&f, "ignored.txt"), "kept\n");
}

#[test]
fn a_file_the_bump_must_write_that_git_is_told_to_pass_over_refuses_before_a_write() {
    // Mutation: the step held to what git lists writes over an edit it lists none of, and on the
    // way through commits it.
    for flag in ["--skip-worktree", "--assume-unchanged"] {
        for script in ["exit 3\n", "sh make.sh\n"] {
            let f = commanded(script);
            f.git(&["update-index", flag, "Cargo.toml"]);
            let edited = format!("{}# mine\n", read(&f, "Cargo.toml"));
            put(&f, "Cargo.toml", &edited);
            let before = stood(&f);
            let said = refused(&f);
            assert!(
                said.contains("Cargo.toml") && said.contains("pass over"),
                "{said}"
            );
            assert_eq!(stood(&f), before, "{flag}");
        }
    }
}

#[test]
fn a_file_the_bump_must_commit_that_git_ignores_refuses_before_a_write() {
    // Mutation: the changelog written and then refused by `git add` stays, and the next run reads
    // its heading and commits none.
    let f = commanded("sh make.sh\n");
    put(&f, ".gitignore", "ignored.txt\nCHANGELOG.md\n");
    land(&f);
    let before = stood(&f);
    let said = refused(&f);
    assert!(
        said.contains("CHANGELOG.md") && said.contains("ignores"),
        "{said}"
    );
    assert_eq!(stood(&f), before);
}

#[test]
fn a_command_that_commits_refuses_the_bump_and_the_commit_is_named_and_left() {
    // Mutation: what the command committed is pushed with the bump, whatever it holds; or the
    // refusal says nothing of a trunk that is one commit on.
    let f = commanded("sh make.sh\necho x > lib.rs\ngit commit -q -m 'chore: mine' lib.rs\n");
    let was = f.git(&["rev-parse", "HEAD"]);
    let said = refused(&f);
    let is = f.git(&["rev-parse", "HEAD"]);
    assert_eq!(f.git(&["rev-parse", "HEAD^"]), was);
    assert!(said.contains(&was) && said.contains(&is), "{said}");
    assert_eq!(f.git(&["rev-parse", "origin/dev"]), was);
}

#[test]
fn a_tracked_file_that_cannot_be_put_back_does_not_keep_the_rest_from_it() {
    // Mutation: every file named on one call of git, which one name it cannot read fails whole.
    use std::os::unix::ffi::OsStrExt;
    let f = commanded("for one in made/b*; do echo x > \"$one\"; done\nexit 3\n");
    let name = std::ffi::OsStr::from_bytes(b"made/b\xffd.md");
    std::fs::write(f.root().join(name), "was").unwrap();
    land(&f);
    let manifest = read(&f, "Cargo.toml");
    let said = refused(&f);
    assert_eq!(read(&f, "Cargo.toml"), manifest);
    assert!(
        said.contains("not all of the tree") && said.contains("made/b"),
        "{said}"
    );
}

#[test]
fn each_path_left_is_named_though_another_opens_with_its_name() {
    // Mutation: a path taken for named already where the words of another begin with it.
    let f =
        commanded("git -C aa commit -q --allow-empty -m 'chore: on'\ngit init -q aa-too\nexit 3\n");
    let inner = f.root().join("aa");
    std::fs::create_dir(&inner).unwrap();
    for args in [
        vec!["init", "--quiet"],
        vec!["config", "user.email", "t@t"],
        vec!["config", "user.name", "t"],
        vec!["config", "commit.gpgsign", "false"],
        vec!["commit", "--quiet", "--allow-empty", "-m", "chore: first"],
    ] {
        assert!(crate::testing::git_at(&inner, &args).unwrap().ok());
    }
    land(&f);
    let said = refused(&f);
    let left = said
        .split("put back as it was: ")
        .nth(1)
        .unwrap_or_default();
    assert!(left.contains("aa-too/"), "{said}");
    assert!(
        left.split(", ").any(|one| one.starts_with("aa (")),
        "{said}"
    );
}

#[test]
fn a_tracked_file_in_a_directory_git_ignores_is_committed_and_put_back() {
    // Mutation: a path under an ignored directory taken for one git ignored, though git tracks it.
    for (end, commits) in [("", true), ("exit 3\n", false)] {
        let f = commanded(&format!("sh make.sh\necho new > dist/out.js\n{end}"));
        put(&f, "dist/out.js", "old\n");
        put(&f, "dist/loose.js", "loose\n");
        put(&f, ".gitignore", "ignored.txt\ndist/\n");
        f.git(&["add", "-f", "dist/out.js"]);
        land(&f);
        if commits {
            let done = patch(&f, &Updating::new(), false).unwrap().unwrap();
            let held = f.git(&["show", "--name-only", "--format=", &done.bump_sha]);
            assert!(held.lines().any(|l| l == "dist/out.js"), "{held}");
            assert!(!held.contains("loose"), "{held}");
        } else {
            put(&f, "ignored.txt", "kept\n");
            let before = stood(&f);
            // the command writes the ignored file too, which is not looked at
            refused(&f);
            put(&f, "ignored.txt", "kept\n");
            assert_eq!(stood(&f), before);
        }
    }
}

#[test]
fn an_edit_passed_over_stays_out_of_the_bump_where_the_command_lists_it_again() {
    // Mutation: what git listed as changed once the command cleared the mark taken for what the
    // command changed.
    let f = commanded("sh make.sh\ngit update-index --no-skip-worktree local.conf\n");
    f.git(&["update-index", "--skip-worktree", "local.conf"]);
    let plan = patch(&f, &Updating::new(), true).unwrap().unwrap_err();
    put(&f, "local.conf", "a token\n");
    let runner = Updating::new();
    let forge = Recorder::default();
    let p = published();
    let w = client(&forge);
    let bump = step_bump(&setup(&runner, &w, &p, "dev"), f.root(), &plan, None).unwrap();
    let held = f.git(&["show", "--name-only", "--format=", &bump]);
    assert!(!held.lines().any(|l| l == "local.conf"), "{held}");
    assert_eq!(read(&f, "local.conf"), "a token\n");
}

#[test]
fn a_file_the_command_made_a_link_is_a_file_again_and_what_it_names_is_not_written() {
    // Mutation: the bytes written through the link to wherever it points.
    let f = commanded("exit 3\n");
    let plan = patch(&f, &Updating::new(), true).unwrap().unwrap_err();
    put(&f, "broken.sh", "rm new.rs\nln -s lib.rs new.rs\nexit 3\n");
    put(&f, "new.rs", "// new");
    let before = stood(&f);
    let runner = Updating::new();
    let forge = Recorder::default();
    let p = published();
    let w = client(&forge);
    step_bump(&setup(&runner, &w, &p, "dev"), f.root(), &plan, None).unwrap_err();
    assert_eq!(stood(&f), before);
}

#[test]
fn a_command_that_leaves_another_branch_checked_out_is_not_told_to_reset_it() {
    // Mutation: the way back from a commit on the same branch said of another, where it takes the
    // commit off the only branch that holds it.
    let f = commanded(
        "sh make.sh\ngit switch -q -c pages\necho x > page.md\ngit add page.md\ngit commit -q -m 'docs: a page' page.md\n",
    );
    let said = refused(&f);
    let page = f.git(&["rev-parse", "pages"]);
    assert!(said.contains(&format!("{page} on pages")), "{said}");
    assert!(!said.contains("reset"), "{said}");
    assert!(said.contains("git switch dev"), "{said}");
}

#[test]
fn what_a_command_writes_into_a_file_git_passes_over_is_put_back() {
    // Mutation: a file git lists nowhere left out of what is held loses its owner's edit to the
    // command, and the refusal does not say so.
    for flag in ["--skip-worktree", "--assume-unchanged"] {
        for script in ["echo theirs > local.conf\nexit 3\n", "rm local.conf\nexit 3\n"] {
            let f = commanded(script);
            f.git(&["update-index", flag, "local.conf"]);
            put(&f, "local.conf", "mine\n");
            let before = stood(&f);
            let said = refused(&f);
            assert_eq!(read(&f, "local.conf"), "mine\n", "{flag}: {said}");
            assert_eq!(stood(&f), before, "{flag}");
        }
    }
}

#[test]
fn what_a_command_writes_into_a_file_git_ignores_stays_and_is_not_named() {
    // Mutation: an ignored file taken away as one the step made, or a build directory read whole
    // to say what changed in it.
    let f = commanded("echo theirs > ignored.txt\nexit 3\n");
    put(&f, "ignored.txt", "mine\n");
    let said = refused(&f);
    assert_eq!(read(&f, "ignored.txt"), "theirs\n");
    assert!(!said.contains("ignored.txt"), "{said}");
}

#[test]
fn a_mark_the_command_cleared_is_named_with_the_refusal() {
    // Mutation: git's status alone compared, which lists nothing of a mark on a file nobody edited.
    let f = commanded("git update-index --no-skip-worktree local.conf\nexit 3\n");
    f.git(&["update-index", "--skip-worktree", "local.conf"]);
    let said = refused(&f);
    assert!(
        said.contains("local.conf") && said.contains("pass over"),
        "{said}"
    );
}
