//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What is under way in the clone before a bump, and what its command leaves under way.

use super::again::stepped;
use super::left::with_a_side;
use super::*;

/// What git keeps of something begun, by the file or directory it keeps it in.
fn kept(f: &Fixture) -> Vec<&'static str> {
    [
        "MERGE_HEAD",
        "CHERRY_PICK_HEAD",
        "REVERT_HEAD",
        "sequencer",
        "rebase-apply",
        "BISECT_START",
        "SQUASH_MSG",
    ]
    .into_iter()
    .filter(|kept| f.root().join(".git").join(kept).exists())
    .collect()
}

#[test]
fn what_is_under_way_in_the_clone_refuses_a_run_and_the_step_before_a_write_and_stays() {
    // Mutation: the bump written over it, and its command run, before git refuses the commit or takes
    // a person's revert for ended; a merge of the person's forgotten as one the command began; or a
    // dry run that plans what the run then refuses.
    for (begins, what) in [
        (
            &["merge", "-q", "--no-commit", "--no-ff", "side"][..],
            "a merge",
        ),
        (&["cherry-pick", "--no-commit", "side"], ""),
        (&["revert", "--no-commit", "HEAD"], "a revert"),
    ] {
        let f = commanded("echo ran > ran.txt\nexit 3\n");
        with_a_side(&f, false);
        let plan = patch(&f, &Updating::new(), true).unwrap().unwrap_err();
        f.git(begins);
        // a tree with nothing changed in it, as a run asks for, and git still saying that it is begun
        f.git(&["read-tree", "--reset", "-u", "HEAD"]);
        let (before, held) = (stood(&f), kept(&f));
        let by_step = stepped(&f, &plan, &[]).unwrap_err().to_string();
        assert_eq!((stood(&f), kept(&f)), (before.clone(), held.clone()));
        if what.is_empty() {
            // the control: git keeps nothing of this one, so there is nothing to refuse over
            assert!(by_step.contains("sh broken.sh"), "{by_step}");
            continue;
        }
        let run = |dry| patch(&f, &Updating::new(), dry).unwrap_err().to_string();
        for said in [by_step, run(true), run(false)] {
            assert!(said.contains(&format!("{what} is under way")), "{said}");
            assert!(said.contains("nothing was written"), "{said}");
            assert!(!said.contains("broken.sh"), "{said}");
        }
        assert!(!f.root().join("ran.txt").exists());
        assert_eq!((stood(&f), kept(&f)), (before, held), "{begins:?}");
    }
}

#[test]
fn a_merge_under_way_over_a_bump_a_run_left_is_there_after_a_refusal() {
    // Mutation: what is under way asked once the bump of a stopped run is set aside, by a reset that
    // ends the merge.
    let f = commanded("sh make.sh\n");
    with_a_side(&f, false);
    let plan = patch(&f, &Updating::new(), true).unwrap().unwrap_err();
    stepped(&f, &plan, &[]).unwrap();
    f.git(&["merge", "--quiet", "--no-commit", "--no-ff", "side"]);
    f.git(&["read-tree", "--reset", "-u", "HEAD"]);
    let before = stood(&f);
    let said = refused(&f);
    assert!(said.contains("a merge is under way"), "{said}");
    assert_eq!((stood(&f), kept(&f)), (before, vec!["MERGE_HEAD"]));
}

#[test]
fn a_revert_the_command_leaves_uncommitted_is_committed_with_the_bump() {
    // Mutation: whatever is under way refused, though git commits a bump over a revert and what it
    // took back is as any other change to files.
    for reverts in ["HEAD", "HEAD HEAD^"] {
        let f = commanded(&format!(
            "sh make.sh\ngit revert --no-commit {reverts} >&2\n"
        ));
        for (path, subject) in [("one.md", "docs: one"), ("two.md", "docs: two")] {
            put(&f, path, "to go\n");
            f.git(&["add", path]);
            f.git(&["commit", "--quiet", "-m", subject]);
        }
        f.git(&["push", "--quiet", "origin", "dev"]);
        let done = patch(&f, &Updating::new(), false).unwrap().unwrap();
        let held = f.git(&["ls-tree", "--name-only", &done.bump_sha]);
        assert!(!held.lines().any(|l| l == "two.md"), "{held}");
        assert_eq!(held.lines().any(|l| l == "one.md"), reverts == "HEAD");
        assert_eq!(kept(&f), Vec::<&str>::new());
        assert!(git::is_clean(f.root()).unwrap());
    }
}

/// `f` with one line of `lib.rs` written another way by `side` and by the last two commits of `dev`.
fn at_odds(f: &Fixture) {
    with_a_side(f, true);
    put(f, "lib.rs", "// ours, again");
    land(f);
}

#[test]
fn a_file_the_command_leaves_in_conflict_refuses_the_bump() {
    // Mutation: a conflict looked for by what git calls under way alone releases the marks of both
    // sides, where a squash left them, or a revert that goes through where it is clean.
    for begins in ["git revert --no-commit HEAD^ >&2", "git merge --squash side >&2"] {
        let f = commanded(&format!("{begins}\nexit 0\n"));
        at_odds(&f);
        let before = stood(&f);
        let said = refused(&f);
        assert!(
            said.contains("ended well") && said.contains("lib.rs is in conflict"),
            "{begins}: {said}"
        );
        assert_eq!(read(&f, "lib.rs"), "// ours, again", "{begins}");
        assert_eq!(stood(&f), before, "{begins}");
    }
}

#[test]
fn all_a_command_begins_is_forgotten_after_a_refusal() {
    // Mutation: the first that git names forgotten and the others left with nothing said; or a list
    // of picks left as one that `--quit` does not reach.
    for begins in [
        "git merge -q --no-commit --no-ff side >&2\ngit revert --no-commit HEAD >&2",
        "git cherry-pick side side^ >&2\ngrep '^version' Cargo.toml > made/version.md\ngit add .\ngit commit -qm 'docs: one' >&2\ngit reset -q --soft HEAD^",
    ] {
        let f = commanded(&format!("{begins}\nexit 3\n"));
        with_a_side(&f, begins.contains("pick"));
        let before = stood(&f);
        let said = refused(&f);
        assert!(!said.contains("not all of the tree"), "{begins}: {said}");
        assert_eq!(kept(&f), Vec::<&str>::new(), "{begins}: {said}");
        assert_eq!(stood(&f), before, "{begins}");
    }
}

#[test]
fn a_mailbox_the_command_leaves_half_applied_refuses_the_bump_and_is_forgotten() {
    // Mutation: what holds commits yet to come committed over; or left there once the bump is
    // refused, over which the next run refuses.
    for end in ["exit 3", "exit 0"] {
        let f = commanded(&format!(
            "git format-patch -1 --stdout side > ignored.txt\ngit am ignored.txt >&2\n{end}\n"
        ));
        at_odds(&f);
        put(&f, "ignored.txt", "");
        let before = stood(&f);
        let said = refused(&f);
        assert_eq!(
            said.contains("refused: a rebase or a mailbox is under way that was not"),
            end == "exit 0",
            "{said}"
        );
        assert!(!said.contains("not all of the tree"), "{said}");
        assert_eq!(kept(&f), Vec::<&str>::new(), "{said}");
        put(&f, "ignored.txt", "");
        assert_eq!(stood(&f), before, "{end}");
    }
}

#[test]
fn a_bisect_the_command_starts_is_forgotten_and_a_squash_is_named() {
    // Mutation: either passed over in silence, by which the next commit opens with the words of a
    // squash nobody made; or a bisect of the person's forgotten as the command's.
    let squash = "a squash is under way that was not";
    let f = commanded("git merge --squash side >&2\nexit 3\n");
    with_a_side(&f, false);
    let before = stood(&f);
    let said = refused(&f);
    assert_eq!(said.matches(squash).count(), 1, "{said}");
    assert_eq!(stood(&f), before);
    // one that was there before is no word of this command's
    let said = refused(&f);
    assert!(!said.contains(squash), "{said}");

    let f = commanded("git bisect start >&2\nexit 3\n");
    let before = stood(&f);
    let said = refused(&f);
    assert!(!said.contains("not all of the tree"), "{said}");
    assert_eq!((stood(&f), kept(&f)), (before.clone(), Vec::new()));
    f.git(&["bisect", "start"]);
    let said = refused(&f);
    assert!(!said.contains("not all of the tree"), "{said}");
    assert_eq!((stood(&f), kept(&f)), (before, vec!["BISECT_START"]));
    // neither stands in the way of a bump, and the commit ends the squash
    let f = commanded("sh make.sh\ngit bisect start >&2\ngit merge --squash side >&2\n");
    with_a_side(&f, false);
    let done = patch(&f, &Updating::new(), false).unwrap().unwrap();
    let held = f.git(&["show", &format!("{}:one.md", done.bump_sha)]);
    assert_eq!((held.as_str(), kept(&f)), ("one", vec!["BISECT_START"]));
}

#[test]
fn a_stash_of_the_person_s_the_command_took_is_named_with_the_refusal() {
    // Mutation: a stash that was there and is not passed over, which nothing else would say; or said
    // without the commit, by which alone its changes are had again.
    let f = commanded("git stash pop -q\nexit 3\n");
    put(&f, "lib.rs", "// mine");
    f.git(&["stash", "--quiet"]);
    let was = f.git(&["rev-parse", "stash"]);
    let said = refused(&f);
    let gone = format!("a stash that was there and is not, {was}");
    assert!(said.contains(&gone), "{said}");
    assert!(!said.contains("a stash that was not there"), "{said}");
}

#[test]
fn a_stash_that_was_not_there_is_named_with_the_refusal() {
    // Mutation: what git sets aside of a merge it is told to forget put on top of a person's own
    // stash with nothing said.
    for begins in ["git merge --autostash side >&2", "git stash -q"] {
        let f = commanded(&format!("{begins}\nexit 3\n"));
        at_odds(&f);
        let before = stood(&f);
        let said = refused(&f);
        assert!(
            said.contains("a stash that was not there"),
            "{begins}: {said}"
        );
        let refs = |stood: String| -> String {
            let kept = stood.lines().filter(|l| !l.ends_with("refs/stash"));
            kept.collect::<Vec<_>>().join("\n")
        };
        assert_eq!(refs(stood(&f)), refs(before), "{begins}");
    }
}
