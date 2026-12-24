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
fn an_entry_meant_to_be_added_whose_file_the_command_took_away_is_no_refusal() {
    // Mutation: the entry asked for by a name nothing is at, which git refuses, and a bump that is
    // right with it.
    let (f, plan) = planned("sh make.sh\nrm meant.rs\n");
    put(&f, "meant.rs", "// meant");
    f.git(&["add", "--intent-to-add", "meant.rs"]);
    let bump = stepped(&f, &plan, &[]).unwrap();
    let held = f.git(&["show", "--name-only", "--format=", &bump]);
    assert!(!held.contains("meant.rs"), "{held}");
}

#[test]
fn a_file_git_ignored_is_never_taken_away_wherever_the_command_moved_it() {
    // Mutation: a directory in the place of a file taken away with all that is in it; git asked to
    // write a tracked file over one; or a file told by its name, by which one that git does not
    // ignore any more is what the command made. Each loses a token with nothing said.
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
    ] {
        let (f, _) = planned("");
        put(
            &f,
            "broken.sh",
            &format!("echo made > made/new.md\n{script}\nexit 3\n"),
        );
        land(&f);
        let plan = patch(&f, &Updating::new(), true).unwrap().unwrap_err();
        put(&f, "notes", "mine\n");
        put(&f, "keep/in", "mine\n");
        put(&f, "ignored.txt", "a token\n");
        let manifest = read(&f, "Cargo.toml");
        let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
        assert_eq!(read(&f, at), "a token\n", "{script}: {said}");
        let named = at.split('/').next().unwrap();
        let left = said
            .split("put back as it was: ")
            .nth(1)
            .unwrap_or_default();
        assert!(left.contains(named), "{script}: {said}");
        // and the rest is as it was
        assert_eq!(read(&f, "Cargo.toml"), manifest, "{script}");
        assert!(!f.root().join("made/new.md").exists(), "{script}");
        for (path, held) in [("notes", "mine\n"), ("lib.rs", "// x"), ("keep/in", "mine\n")] {
            if !path.starts_with(named) {
                assert_eq!(read(&f, path), held, "{script}");
            }
        }
    }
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
