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
    for (moves, named) in
        [("git -C sub commit -q --allow-empty -m 'chore: on'\n", true), ("", false)]
    {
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
        sub(&f, &[
            "commit",
            "--quiet",
            "--allow-empty",
            "-m",
            "chore: mine",
        ]);
        let was = sub(&f, &["rev-parse", "HEAD"]);
        let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
        let is = sub(&f, &["rev-parse", "HEAD"]);
        assert_eq!(was != is, named);
        assert_eq!(
            said.contains(&format!("sub (it was at {was} and is at {is})")),
            named,
            "{said}"
        );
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
