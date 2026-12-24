//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What a refusal has on the disk before it takes anything away, what it says it took, and what a
//! change is by.

use std::os::unix::fs::symlink;

use super::again::stepped;
use super::moved::{NOTES, left, tracking};
use super::*;

#[test]
fn a_link_nothing_puts_back_stays_wherever_the_command_moved_it() {
    // Mutation: what is put back nowhere known only when its own turn comes, by which it has gone
    // with what was taken away before; `mylink` comes after each of these by its name.
    for (script, at, beside) in [
        ("mv mylink a.txt", "a.txt", Some("a.txt.was")),
        ("rm -r keep\nmv mylink keep", "keep", None),
        (
            "rm a.txt\nmkdir a.txt\nmv mylink a.txt/\nmkdir mylink",
            "a.txt/mylink",
            Some("a.txt.was"),
        ),
    ] {
        let (f, plan) = tracking(script, &["keep/in"]);
        put(&f, "a.txt", NOTES);
        symlink("over/there", f.root().join("mylink")).unwrap();
        let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
        let to = std::fs::read_link(f.root().join(at)).unwrap();
        assert_eq!(to, Path::new("over/there"), "{script}: {said}");
        let named = format!("{} (", at.split('/').next().unwrap());
        assert!(left(&said).contains(&named), "{script}: {said}");
        if let Some(beside) = beside {
            assert_eq!(read(&f, beside), NOTES, "{script}: {said}");
        }
    }
}

#[test]
fn a_text_whose_name_leaves_no_room_for_another_is_kept_under_a_shorter_one() {
    // Mutation: a name too long for the disk ending it, by which the text is nowhere once the file
    // it was moved over, or the directory it was moved into, is put back.
    let long = "n".repeat(253);
    let cut = format!("{}.was", "n".repeat(251));
    for script in [
        format!("mv {long} a.txt\nmv ignored.txt {long}"),
        format!("rm -r keep\nmv {long} keep\nmv ignored.txt {long}"),
        format!("rm a.txt\nmkdir a.txt\nmv {long} a.txt/\nmkdir {long}\nmv ignored.txt {long}/"),
    ] {
        let (f, plan) = tracking(&script, &["keep/in"]);
        for path in ["a.txt", &long] {
            put(&f, path, NOTES);
        }
        put(&f, "ignored.txt", "a token\n");
        let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
        assert_eq!(read(&f, &cut), NOTES, "{script}: {said}");
        assert!(left(&said).contains(&format!("{cut})")), "{said}");
        assert_eq!(read(&f, "a.txt"), NOTES, "{script}: {said}");
        assert_eq!(read(&f, "keep/in"), "tracked\n", "{script}: {said}");
    }
}

#[test]
fn a_file_of_the_length_and_the_second_of_a_tracked_one_is_a_change() {
    // Mutation: git asked by the person's settings, which can have it compare no more than those two:
    // a token stays in the place of a tracked file unsaid, and what a command wrote is left out of
    // the bump that needs it.
    let told = |f: &Fixture| {
        for (key, is) in [("core.checkStat", "minimal"), ("core.trustCtime", "false")] {
            f.git(&["config", key, is]);
        }
        // an index written in a later second than its files is taken at its word
        for path in ["a.rs", "ignored.txt"] {
            let at = std::fs::File::options()
                .write(true)
                .open(f.root().join(path));
            let then = std::time::SystemTime::now() - std::time::Duration::from_secs(60);
            at.unwrap().set_modified(then).unwrap();
        }
        f.git(&["update-index", "--refresh"]);
    };
    let (f, plan) = tracking("mv ignored.txt a.rs", &["a.rs"]);
    put(&f, "ignored.txt", "a token\n");
    told(&f);
    let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
    assert_eq!(read(&f, "a.rs"), "a token\n");
    assert!(left(&said).contains("a.rs (it was there before"), "{said}");

    // git compares the second of a change of the file itself too, so the command waits for the next
    let (f, plan) = tracking(
        "sh make.sh\nsleep 1.1\ncp -p a.rs then\nprintf 'TRACKED\\n' > a.rs\ntouch -r then a.rs\nrm then\nexit 0",
        &["a.rs"],
    );
    put(&f, "ignored.txt", "a token\n");
    told(&f);
    let bump = stepped(&f, &plan, &[]).unwrap();
    assert_eq!(f.git(&["show", &format!("{bump}:a.rs")]), "TRACKED");
}

#[test]
fn a_refusal_says_what_it_took_away() {
    // Mutation: what cannot be told from the command's own taken away with nothing said, a file
    // another program made meanwhile among it.
    let (f, plan) = tracking(
        "echo x > one.md\nrm a.rs\nmkdir a.rs\necho x > a.rs/x\nrm -r keep\necho x > keep\necho x > owed.rs",
        &["a.rs", "keep/in", "owed.rs"],
    );
    // one its owner had deleted and the command made again
    std::fs::remove_file(f.root().join("owed.rs")).unwrap();
    let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
    let taken = said.split("what was new was taken away: ").nth(1).unwrap();
    for path in ["one.md", "a.rs", "keep", "owed.rs"] {
        assert!(taken.split(", ").any(|named| named == path), "{said}");
    }
    assert!(!said.contains("not all of the tree"), "{said}");
    assert!(!said.contains("the disk does not say"), "{said}");
    // the control: a file that is as it was, or was only changed, is not among them
    assert!(
        !taken.contains("make.sh") && !taken.contains("lib.rs"),
        "{said}"
    );

    let many = "for n in 1 2 3 4 5 6 7 8 9 10 11 12 13 14; do echo x > made/$n; done";
    let (f, plan) = tracking(many, &[]);
    let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
    let taken = said.split("what was new was taken away: ").nth(1).unwrap();
    assert_eq!(taken.split(", ").count(), 10, "{said}");
    assert!(taken.ends_with(" and 5 more"), "{said}");
}

/// A repository with one commit at `at`.
fn repository(at: &Path) {
    std::fs::create_dir(at).unwrap();
    for args in [
        &["init", "--quiet"][..],
        &["config", "user.email", "t@t"],
        &["config", "user.name", "t"],
        &["config", "commit.gpgsign", "false"],
        &["commit", "--quiet", "--allow-empty", "-m", "chore: first"],
    ] {
        crate::testing::git(at, args);
    }
}

#[test]
fn a_repository_git_ignored_refuses_a_bump_that_would_hold_it_as_a_submodule() {
    // Mutation: what a right bump would publish asked of files alone.
    for moves in ["mv private-repo seen", "mv private-repo seen\ngit add seen 2>&1"] {
        let (f, plan) = tracking(&format!("sh make.sh\n{moves}\nexit 0"), &[]);
        repository(&f.root().join("private-repo"));
        let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
        let named = ["seen/ was there before", "seen was there before"];
        let named = named.iter().any(|named| said.contains(named));
        assert!(said.contains("ended well") && named, "{said}");
        assert!(said.contains("a submodule with no address"), "{said}");
        assert!(f.root().join("seen/.git/HEAD").exists(), "{said}");
    }
    // a link to a directory is a link, of which a copy is another
    let (f, plan) = tracking("sh make.sh\nmv private-link seen\nexit 0", &[]);
    symlink("made", f.root().join("private-link")).unwrap();
    let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
    assert!(
        said.contains("seen was there before under another name; a copy"),
        "{said}"
    );
    // the controls: one that is staged where it lies is not committed, as no file git ignored is
    let staged = "sh make.sh\ngit add -f private-repo ignored.txt 2>&1\nexit 0";
    let (f, plan) = tracking(staged, &[]);
    repository(&f.root().join("private-repo"));
    put(&f, "ignored.txt", "a token\n");
    let bump = stepped(&f, &plan, &[]).unwrap();
    let held = f.git(&["ls-tree", "-r", "--name-only", &bump]);
    assert!(
        !held.contains("private-repo") && !held.contains("ignored.txt"),
        "{held}"
    );
    // and a submodule is moved as any other path of git's
    let (f, _) = tracking("", &[]);
    repository(&f.root().join("sub"));
    put(
        &f,
        ".gitmodules",
        "[submodule \"sub\"]\n\tpath = sub\n\turl = ../sub\n",
    );
    put(&f, "broken.sh", "sh make.sh\ngit mv sub moved\n");
    land(&f);
    let plan = patch(&f, &Updating::new(), true).unwrap().unwrap_err();
    let bump = stepped(&f, &plan, &[]).unwrap();
    let held = f.git(&["ls-tree", &bump, "moved"]);
    assert!(held.starts_with("160000 commit"), "{held}");
}

#[test]
fn a_clone_with_a_directory_git_cannot_open_is_refused_before_a_write() {
    // Mutation: git's warning passed over, by which what is in there is new to git once a command
    // opens it, and committed with the bump or taken away. A path too long for a call is one that
    // nobody can open.
    let (f, plan) = tracking("echo ran > ran.txt", &[]);
    let name = "d".repeat(200);
    let deep = format!(
        "i=0; while [ $i -lt 21 ]; do mkdir {name} && cd -P {name} 2>&1; i=$((i+1)); done; : > file"
    );
    let make = |at: &Path| {
        let mut sh = std::process::Command::new("sh");
        let made = sh.args(["-c", &deep]).current_dir(at).output().unwrap();
        assert!(made.status.success());
    };
    make(f.root());
    let manifest = read(&f, "Cargo.toml");
    let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
    assert!(said.contains("could not open ddd"), "{said}");
    assert!(said.contains("nothing was written"), "{said}");
    assert_eq!(read(&f, "Cargo.toml"), manifest);
    assert!(!f.root().join("ran.txt").exists());
    // the control: one in a submodule holds nothing that could be new to this repository
    let (f, _) = tracking("", &[]);
    repository(&f.root().join("sub"));
    put(&f, "broken.sh", "sh make.sh\n");
    land(&f);
    let plan = patch(&f, &Updating::new(), true).unwrap().unwrap_err();
    make(&f.root().join("sub"));
    stepped(&f, &plan, &[]).unwrap();
}

#[test]
fn a_lock_is_beside_its_place_after_a_refusal_in_a_clone_that_is_reached_by_a_link() {
    // Mutation: the lock held by the path the link leads to and asked for by the one it was given
    // by, by which its text is taken away as new and said to be there.
    let f = commanded("mv ignored.txt Cargo.lock\nexit 3\n");
    put(&f, ".gitignore", "ignored.txt\nCargo.lock\n");
    put(&f, "rust-toolchain.toml", TOOLCHAIN);
    put(&f, "src/lib.rs", "");
    land(&f);
    let lock = lock_of(&[("x", "")]);
    put(&f, "Cargo.lock", &lock);
    put(&f, "ignored.txt", "a token\n");
    let plan = patch(&f, &Updating::new(), true).unwrap().unwrap_err();
    let apart = tempfile::tempdir().unwrap();
    let root = apart.path().join("clone");
    symlink(f.root(), &root).unwrap();
    let (runner, forge, p) = (Updating::new(), Recorder::default(), published());
    let writes = client(&forge);
    let done = step_bump(&setup(&runner, &writes, &p, "dev"), &root, &plan, None);
    let said = done.unwrap_err().to_string();
    assert_eq!(read(&f, "Cargo.lock"), "a token\n", "{said}");
    assert_eq!(read(&f, "Cargo.lock.was"), lock, "{said}");
}

#[test]
fn a_directory_in_the_place_of_a_tracked_file_refuses_the_bump_and_publishes_nothing_in_it() {
    // Mutation: such a name staged by force and committed, with all that is in the directory, a key
    // that a rule ignores by its ending among it. git refuses the commit of it.
    for made in ["", "echo seen > lib.rs/x\n"] {
        let f = commanded(&format!(
            "sh make.sh\nrm lib.rs\nmkdir lib.rs\n{made}mv my.key lib.rs/\n"
        ));
        put(&f, ".git/info/exclude", "*.key\n");
        put(&f, "my.key", "a key\n");
        let tip = f.git(&["rev-parse", "origin/dev"]);
        let said = refused(&f);
        assert_eq!(f.git(&["rev-parse", "origin/dev"]), tip, "{said}");
        assert_eq!(read(&f, "lib.rs/my.key"), "a key\n", "{said}");
        assert!(
            left(&said).contains("lib.rs (a directory is there"),
            "{said}"
        );
    }
}

#[test]
fn a_file_in_a_repository_that_lost_its_git_directory_is_not_published() {
    // Mutation: what was there before asked while the command's own index hides it, and not of the
    // list the commit is made from.
    let script = "sh make.sh\ngit init -q new\ngit -C new -c user.name=t -c user.email=t@t -c commit.gpgsign=false commit -q --allow-empty -m 'chore: one'\ngit add new 2>&1\nrm -rf new/.git\nmv ignored.txt new/token\n";
    let f = commanded(script);
    put(&f, "ignored.txt", "a token\n");
    let tip = f.git(&["rev-parse", "origin/dev"]);
    let said = refused(&f);
    assert!(said.contains("new/token was there before"), "{said}");
    assert_eq!(f.git(&["rev-parse", "origin/dev"]), tip);
}
