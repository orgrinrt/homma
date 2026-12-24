//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What a refused bump puts back beside the bytes of a file somebody had changed: the modes of the
//! rest, of a directory, and what lies in the place of one.

use super::again::stepped;
use super::left::{mode, planned, set_mode};
use super::*;

#[test]
fn a_tracked_file_nobody_changed_has_its_mode_again() {
    // Mutation: the modes of the files git lists alone held; git writes one that is gone as open as
    // the machine makes files, and calls one whose mode alone moved unchanged.
    for script in ["rm lib.rs run.sh", "chmod 600 lib.rs\nchmod 700 run.sh"] {
        let (f, plan) = planned(&format!("{script}\nexit 3\n"));
        for (path, is) in [("lib.rs", 0o640), ("run.sh", 0o755)] {
            put(&f, path, "mine\n");
            set_mode(&f, path, is);
        }
        land(&f);
        let before = stood(&f);
        let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
        assert!(!said.contains("not all of the tree"), "{said}");
        assert_eq!(
            (mode(&f, "lib.rs"), mode(&f, "run.sh")),
            (0o640, 0o755),
            "{script}"
        );
        assert_eq!(stood(&f), before, "{script}");
    }
}

#[test]
fn a_directory_a_file_is_put_back_in_has_its_mode_again() {
    // Mutation: a directory only its owner may enter made again as open as the machine makes one,
    // with the file in it; or a mode the command set on one left there.
    for script in ["rm -r keep", "chmod 755 keep/in", "chmod 500 keep\nchmod 000 keep/in"] {
        let (f, plan) = planned(&format!("{script}\nexit 3\n"));
        for path in ["keep/in/token", "keep/in/tracked"] {
            put(&f, path, "mine\n");
        }
        f.git(&["add", "keep/in/tracked"]);
        f.git(&["commit", "--quiet", "-m", "feat: keep it"]);
        set_mode(&f, "keep/in/token", 0o600);
        set_mode(&f, "keep/in", 0o700);
        set_mode(&f, "keep", 0o750);
        let before = stood(&f);
        let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
        assert!(!said.contains("not all of the tree"), "{script}: {said}");
        assert_eq!(
            (mode(&f, "keep"), mode(&f, "keep/in")),
            (0o750, 0o700),
            "{script}"
        );
        assert_eq!(stood(&f), before, "{script}");
    }
}

#[test]
fn a_file_is_put_back_over_what_the_command_made_in_its_place_or_its_directory_s() {
    // Mutation: what was held written before what the command made is taken away, which a file where
    // its directory was, or a directory where it was, does not let it be.
    for script in [
        "rm -r keep\necho theirs > keep",
        "rm -r keep\nln -s made keep",
        "rm keep/in/token keep/in/passed\nmkdir -p keep/in/token/deep keep/in/passed\necho x > keep/in/token/deep/x",
    ] {
        let (f, _) = planned("");
        put(&f, "broken.sh", &format!("{script}\nexit 3\n"));
        put(&f, "keep/in/passed", "shared\n");
        land(&f);
        let plan = patch(&f, &Updating::new(), true).unwrap().unwrap_err();
        f.git(&["update-index", "--skip-worktree", "keep/in/passed"]);
        put(&f, "keep/in/passed", "mine\n");
        put(&f, "keep/in/token", "mine\n");
        set_mode(&f, "keep/in/token", 0o600);
        let before = stood(&f);
        let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
        assert!(!said.contains("not all of the tree"), "{script}: {said}");
        assert_eq!(stood(&f), before, "{script}");
    }
}

#[test]
fn a_submodule_at_another_commit_that_the_command_moves_again_is_named() {
    // Mutation: a repository of its own held as one that is there, whatever it is at, which git calls
    // changed before and after alike.
    let sub = |f: &Fixture, args: &[&str]| {
        let out = git::named(&f.root().join("sub"), args, &[], None).unwrap();
        assert!(out.ok(), "{}", out.log());
        out.stdout.trim().to_string()
    };
    // the last is one nobody had changed, which git calls unchanged where it is gone
    for (moves, mine, left) in [
        (
            "git -C sub commit -q --allow-empty -m 'chore: on'\n",
            true,
            Some("is at "),
        ),
        ("", true, None),
        ("rm -r sub\n", false, Some("is not checked out")),
    ] {
        let (f, _) = planned("");
        put(&f, "broken.sh", &format!("{moves}exit 3\n"));
        std::fs::create_dir(f.root().join("sub")).unwrap();
        for args in [
            &["init", "--quiet"][..],
            &["config", "user.email", "t@t"],
            &["config", "user.name", "t"],
            &["config", "commit.gpgsign", "false"],
            &["commit", "--quiet", "--allow-empty", "-m", "chore: first"],
        ] {
            sub(&f, args);
        }
        land(&f);
        let plan = patch(&f, &Updating::new(), true).unwrap().unwrap_err();
        if mine {
            sub(&f, &[
                "commit",
                "--quiet",
                "--allow-empty",
                "-m",
                "chore: mine",
            ]);
        }
        let was = sub(&f, &["rev-parse", "HEAD"]);
        let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
        match left {
            Some(left) => {
                let named = format!("sub (it was at {was} and {left}");
                assert!(said.contains(&named), "{said}");
            },
            None => assert!(!said.contains("not all of the tree"), "{said}"),
        }
    }
}

#[test]
fn a_root_lock_behind_a_link_is_there_again_with_the_directory_it_lay_in() {
    // Mutation: the file made where it led with no directory for it.
    let f = commanded("rm -r real\nexit 3\n");
    put(&f, ".gitignore", "ignored.txt\nCargo.lock\nreal/\n");
    put(&f, "rust-toolchain.toml", TOOLCHAIN);
    put(&f, "src/lib.rs", "");
    land(&f);
    put(&f, "real/Cargo.lock", &lock_of(&[("x", "")]));
    std::os::unix::fs::symlink("real/Cargo.lock", f.root().join("Cargo.lock")).unwrap();
    let before = stood(&f);
    let said = refused(&f);
    assert!(!said.contains("not all of the tree"), "{said}");
    assert_eq!(stood(&f), before);
}

#[test]
fn an_entry_meant_to_be_added_whose_file_the_command_took_away_is_no_refusal() {
    // Mutation: the entry asked for by a name nothing is at, which git refuses, and a bump that is
    // right with it.
    let (f, plan) = planned("sh make.sh\nrm meant.rs\n");
    put(&f, "meant.rs", "// meant");
    f.git(&["add", "--intent-to-add", "meant.rs"]);
    let bump = stepped(&f, &plan, &[]).unwrap();
    let held = f.git(&["show", "--name-only", "--format=", &bump]);
    assert!(!held.contains("meant.rs"), "{held}");
    // and where a directory took its place, it is one again after a refusal
    let (f, plan) = planned("rm meant.rs\nmkdir meant.rs\necho x > meant.rs/x\nexit 3\n");
    put(&f, "meant.rs", "// meant");
    f.git(&["add", "--intent-to-add", "meant.rs"]);
    let before = stood(&f);
    let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
    assert!(!said.contains("not all of the tree"), "{said}");
    assert_eq!(stood(&f), before);
}

/// The text held for `notes`, which the tests below have the command put something in the place of.
const NOTES: &str = "mine\n";

/// What the refusal `said` names as not put back.
fn left(said: &str) -> &str {
    said.split("put back as it was: ")
        .nth(1)
        .unwrap_or_default()
}

#[test]
fn a_file_that_was_there_before_is_never_taken_away_wherever_the_command_moved_it() {
    // Mutation: a directory in the place of a file taken away with all that is in it; git asked to
    // write a tracked file over one; or a file told by its name, by which one that git does not
    // ignore any more is what the command made. Each loses a token with nothing said. Or the file it
    // lies on left out, whose text nothing else has; or the token given the mode of that one.
    for (script, at) in [
        (
            "rm notes\nmkdir notes\nmv ignored.txt notes/ignored.txt",
            "notes/ignored.txt",
        ),
        (
            "rm lib.rs\nmkdir lib.rs\nmv ignored.txt lib.rs/ignored.txt",
            "lib.rs/ignored.txt",
        ),
        (
            "rm notes\nmkdir -p notes/deep\nmv ignored.txt notes/deep/ignored.txt",
            "notes/deep/ignored.txt",
        ),
        ("mv ignored.txt notes", "notes"),
        ("mv ignored.txt lib.rs", "lib.rs"),
        ("rm -r keep\nmv ignored.txt keep", "keep"),
        ("mkdir new\nmv ignored.txt new/moved.txt", "new/moved.txt"),
        ("mv private visible", "visible/deep/token"),
        ("mv private/token key.txt", "key.txt"),
        ("mv ignored-link link", "link"),
    ] {
        let (f, _) = planned("");
        put(
            &f,
            "broken.sh",
            &format!("echo made > made/new.md\n{script}\nexit 3\n"),
        );
        land(&f);
        let plan = patch(&f, &Updating::new(), true).unwrap().unwrap_err();
        put(&f, "notes", NOTES);
        put(&f, "keep/in", NOTES);
        for path in ["ignored.txt", "private/token", "private/deep/token"] {
            put(&f, path, "a token\n");
            set_mode(&f, path, 0o600);
        }
        put(&f, ".git/info/exclude", "private/\nignored-link\n");
        std::os::unix::fs::symlink("nowhere", f.root().join("ignored-link")).unwrap();
        let manifest = read(&f, "Cargo.toml");
        let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
        let there = f.root().join(at);
        if script.contains("ignored-link") {
            assert_eq!(std::fs::read_link(&there).unwrap(), Path::new("nowhere"));
        } else {
            assert_eq!(read(&f, at), "a token\n", "{script}: {said}");
            assert_eq!(mode(&f, at), 0o600, "{script}");
        }
        let named = at.split('/').next().unwrap();
        assert!(left(&said).contains(named), "{script}: {said}");
        // and the rest is as it was, or beside where it was
        assert_eq!(read(&f, "Cargo.toml"), manifest, "{script}");
        assert!(!f.root().join("made/new.md").exists(), "{script}");
        for (path, beside, text) in [
            ("notes", "notes.was", NOTES),
            ("keep/in", "in.was", NOTES),
            ("lib.rs", "", "// x"),
        ] {
            if !path.starts_with(named) {
                assert_eq!(read(&f, path), text, "{script}");
            } else if !beside.is_empty() {
                assert_eq!(read(&f, beside), text, "{script}");
                assert!(left(&said).contains(&format!("{beside})")), "{said}");
            }
        }
    }
}

#[test]
fn a_file_the_step_made_is_the_step_s_whatever_was_deleted_for_it() {
    // Mutation: a file told by its number on the disk, which one that was deleted leaves to the next
    // that is made: the command's own is then left, and a person's under it is not put back.
    for script in [
        "rm ignored.txt\necho theirs > made.new\nmv made.new notes",
        "rm ignored.txt\necho theirs > made.new\nmv made.new lib.rs",
        "rm ignored.txt\necho made > made/new.md",
        "rm notes\nmkdir notes\necho made > notes/ignored.txt",
        "rm notes\ngit init -q notes",
        "rm lib.rs\ngit init -q lib.rs\necho made > lib.rs/x",
        // a name more of a file that keeps its own is no file more
        "ln -f ignored.txt notes",
        "ln ignored.txt made/new.md",
        // and one that is put back in any case may go
        "mv notes made/new.md",
        "mv lib.rs made/new.md",
    ] {
        let (f, plan) = planned(&format!("{script}\nexit 3\n"));
        put(&f, "notes", NOTES);
        put(&f, "ignored.txt", "a token\n");
        let before = stood(&f);
        let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
        assert!(!said.contains("not all of the tree"), "{script}: {said}");
        // what git ignored is not put back where the command deleted it
        put(&f, "ignored.txt", "a token\n");
        assert_eq!(stood(&f), before, "{script}");
    }
}

#[test]
fn a_repository_the_command_moved_onto_a_tracked_file_is_whole() {
    // Mutation: git asked to write the file wherever a repository lies, as if it were a submodule,
    // which deletes one that is none.
    for end in ["exit 3\n", "sh make.sh\n"] {
        let (f, plan) = planned(&format!("rm lib.rs\nmv vendor lib.rs\n{end}"));
        put(&f, "vendor/work.txt", "not committed\n");
        crate::testing::init_repo(&f.root().join("vendor"));
        let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
        assert_eq!(read(&f, "lib.rs/work.txt"), "not committed\n", "{said}");
        assert!(f.root().join("lib.rs/.git/HEAD").exists());
        assert!(left(&said).contains("lib.rs ("), "{said}");
    }
}

#[test]
fn a_file_that_was_there_before_and_is_new_to_git_refuses_a_bump_that_ends_well() {
    // Mutation: whatever git lists as new after the command committed, and a token it had ignored is
    // on the remote with the bump.
    for moves in [
        "mv ignored.txt moved.txt",
        "mv private visible",
        "mv private/token token.txt\ngit add token.txt",
    ] {
        let f = commanded(&format!("sh make.sh\n{moves}\n"));
        put(&f, ".git/info/exclude", "private/\n");
        for path in ["ignored.txt", "private/token"] {
            put(&f, path, "a token\n");
        }
        // one the command writes again under its own name is moved the same
        let tip = f.git(&["rev-parse", "dev"]);
        let said = refused(&f);
        assert!(
            said.contains("ended well") && said.contains("was there before under another name"),
            "{moves}: {said}"
        );
        assert_eq!(
            f.git(&["rev-parse", "dev", "origin/dev"]),
            format!("{tip}\n{tip}")
        );
    }
    // the controls: one moved over a file git tracks is the change of that, and a copy is a new file
    let f = commanded("sh make.sh\nmv ignored.txt lib.rs\ncp -p private/page page.md\n");
    put(&f, ".git/info/exclude", "private/\n");
    put(&f, "private/page", "a page\n");
    put(&f, "ignored.txt", "// built\n");
    let done = patch(&f, &Updating::new(), false).unwrap().unwrap();
    let held = |path: &str| f.git(&["show", &format!("{}:{path}", done.bump_sha)]);
    assert!(held("lib.rs").starts_with('/') && held("page.md") == "a page");
}

#[test]
fn a_file_is_not_written_through_a_link_of_the_disk_to_another() {
    // Mutation: the bytes written where the name leads, into another file of the person's, or one
    // outside the repository, with nothing said.
    let apart = tempfile::tempdir().unwrap();
    let outside = apart.path().join("notes.md");
    std::fs::write(&outside, "theirs\n").unwrap();
    for to in ["b.txt", outside.to_str().unwrap()] {
        let (f, plan) = planned(&format!("ln -f {to} a.txt\nexit 3\n"));
        put(&f, "a.txt", "mine, a\n");
        put(&f, "b.txt", "mine, b\n");
        let before = stood(&f);
        let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
        assert!(!said.contains("not all of the tree"), "{said}");
        assert_eq!(stood(&f), before, "{to}");
        assert_eq!(std::fs::read_to_string(&outside).unwrap(), "theirs\n");
    }
}

#[test]
fn the_files_of_a_repository_the_command_made_none_are_neither_deleted_nor_committed() {
    // Mutation: what git lists as new once the repository's own directory is gone taken for what the
    // command made.
    for (end, commits) in [("sh make.sh\n", true), ("exit 3\n", false)] {
        let (f, plan) = planned(&format!("rm -r vendor/.git\n{end}"));
        put(&f, "vendor/work.txt", "not committed\n");
        let vendor = f.root().join("vendor");
        crate::testing::init_repo(&vendor);
        let done = stepped(&f, &plan, &[]);
        assert_eq!(read(&f, "vendor/work.txt"), "not committed\n");
        match done {
            Ok(bump) => {
                let held = f.git(&["show", "--name-only", "--format=", &bump]);
                assert!(commits && !held.contains("vendor"), "{held}");
            },
            Err(said) => assert!(!commits && said.to_string().contains("vendor/"), "{said}"),
        }
    }
}
