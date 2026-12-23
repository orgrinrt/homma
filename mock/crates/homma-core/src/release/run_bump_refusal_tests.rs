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
        let tip = f.git(&["rev-parse", "dev"]);
        refused(&f);
        assert_eq!(read(&f, "local.conf"), "mine\n", "{flag}");
        as_found(&f, &tip);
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
    let tip = f.git(&["rev-parse", "dev"]);
    assert!(refused(&f).contains("sh broken.sh"));
    assert_eq!(read(&f, "crlf.txt"), "one\r\ntwo\r\n");
    as_found(&f, &tip);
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
    // if the tree were as it was.
    let f = commanded("git init -q aaa\necho x > zzz\necho 'no such page' >&2\nexit 3\n");
    let said = refused(&f);
    assert!(said.contains("no such page"), "{said}");
    assert!(
        said.contains("not all of the tree could be put back") && said.contains("aaa/"),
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
    // was not there where it names nothing.
    let f = commanded("exit 3\n");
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
    let tip = f.git(&["rev-parse", "dev"]);
    let said = patch(&f, &Updating::new(), false).unwrap_err().to_string();
    assert!(
        said.contains("sh broken.sh") && said.contains("no such page"),
        "{said}"
    );
    as_found(&f, &tip);
    assert!(!f.root().join("made/half.md").exists());
    assert_eq!(read(&f, "make.sh"), MAKE);
    assert_eq!(read(&f, "ignored.txt"), "kept\n");
}
