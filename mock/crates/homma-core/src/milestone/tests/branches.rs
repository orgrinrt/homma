//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The milestone reports over repositories built here, never the live workspace.
//! The branches report: calls, conflicts and the git failures a branch can carry.

use super::super::branches::{
    Call,
    Merged,
    bases_of,
    branches,
    changed_of,
    commits_of,
    merges_of,
    why_of,
};
use super::super::commit;
use super::Fx;

/// A trunk with one file, a clean branch, a conflicting one, an empty one, a
/// merged one and the names that are never candidates.
fn branched() -> Fx {
    let fx = Fx::new();
    fx.commit("shared.txt", "line\n");
    fx.git(&["branch", "main"]);
    fx.git(&["branch", "badges"]);
    fx.git(&["switch", "-qc", "clean"]);
    fx.commit("clean.txt", "a\nb\n");
    fx.git(&["switch", "-q", "dev"]);
    fx.git(&["switch", "-qc", "clash"]);
    fx.commit("shared.txt", "from the branch\n");
    fx.git(&["switch", "-q", "dev"]);
    fx.git(&["switch", "-qc", "hollow"]);
    fx.git(&["commit", "-q", "--allow-empty", "-m", "nothing"]);
    fx.git(&["switch", "-q", "dev"]);
    fx.git(&["switch", "-qc", "merged"]);
    fx.commit("merged.txt", "m\n");
    fx.git(&["switch", "-q", "dev"]);
    fx.git(&["merge", "-q", "--no-ff", "-m", "merge merged", "merged"]);
    fx.commit("shared.txt", "from the trunk\n");
    fx
}

#[test]
fn a_branch_the_trunk_lacks_is_listed_with_its_lines_its_conflicts_and_its_call() {
    let fx = branched();
    let found = branches(fx.root(), "dev", "main").unwrap();
    let rows: Vec<_> = found
        .iter()
        .map(|b| {
            (
                b.name.as_str(),
                b.commits,
                b.changed,
                b.conflicts.clone(),
                b.call,
            )
        })
        .collect();
    assert_eq!(rows, [
        (
            "clash",
            1,
            1 + 1,
            vec!["shared.txt".to_string()],
            Call::MergeTrunk
        ),
        ("clean", 1, 2, vec![], Call::Land),
        ("hollow", 1, 0, vec![], Call::Empty),
    ]);
    assert_eq!(found[1].tip, commit(fx.root(), "clean").unwrap());
}

#[test]
fn a_name_on_origin_is_read_at_origins_tip_and_not_the_stale_local_one() {
    let origin = Fx::new();
    origin.commit("shared.txt", "line\n");
    origin.git(&["switch", "-qc", "work"]);
    origin.commit("w.txt", "one\n");
    origin.git(&["switch", "-q", "dev"]);
    let clone = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        let mut cmd = std::process::Command::new("git");
        crate::testing::without_git_identity_env(&mut cmd);
        let out = cmd.arg("-C").arg(clone.path()).args(args).output().unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
    };
    let mut cmd = std::process::Command::new("git");
    crate::testing::without_git_identity_env(&mut cmd);
    let url = origin.root().to_str().unwrap().to_string();
    let out = cmd
        .args(["clone", "-q", &url])
        .arg(clone.path())
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    run(&["switch", "-q", "-c", "work", "origin/work"]);
    run(&["switch", "-q", "dev"]);
    // origin's `work` moves on; the clone's local `work` stays where it was
    origin.git(&["switch", "-q", "work"]);
    origin.commit("w.txt", "two\nthree\n");
    run(&["fetch", "-q", "origin"]);
    let found = branches(clone.path(), "dev", "main").unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].name, "work");
    assert_eq!(found[0].commits, 2);
    assert_eq!(
        found[0].tip,
        origin.git(&["rev-parse", "work"]),
        "the remote's tip, not the stale local one"
    );
}

#[test]
fn a_branch_with_no_shared_history_is_called_unrelated_and_the_rest_are_still_listed() {
    let fx = branched();
    fx.git(&["switch", "-q", "--orphan", "island"]);
    fx.commit("island.txt", "alone\n");
    fx.git(&["switch", "-q", "dev"]);
    let found = branches(fx.root(), "dev", "main").unwrap();
    let rows: Vec<_> = found.iter().map(|b| (b.name.as_str(), b.call)).collect();
    assert_eq!(rows, [
        ("clash", Call::MergeTrunk),
        ("clean", Call::Land),
        ("hollow", Call::Empty),
        ("island", Call::Unrelated),
    ]);
    let island = found.iter().find(|b| b.name == "island").unwrap();
    assert!(island.conflicts.is_empty());
    assert_eq!(island.changed, 0);
}

#[test]
fn a_branch_that_changes_only_a_binary_file_is_not_empty() {
    let fx = Fx::new();
    fx.commit("shared.txt", "line\n");
    fx.git(&["switch", "-qc", "blob"]);
    std::fs::write(fx.root().join("b.bin"), [0u8, 1, 2, 0, 255]).unwrap();
    fx.git(&["add", "b.bin"]);
    fx.git(&["commit", "-qm", "blob"]);
    fx.git(&["switch", "-q", "dev"]);
    let found = branches(fx.root(), "dev", "main").unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].changed, 0);
    assert_eq!(found[0].call, Call::Land);
}

#[test]
fn two_binary_edits_of_one_file_conflict_on_that_file_and_the_report_goes_on() {
    let fx = Fx::new();
    std::fs::write(fx.root().join("b.bin"), [0u8, 1, 2]).unwrap();
    fx.git(&["add", "b.bin"]);
    fx.git(&["commit", "-qm", "seed"]);
    fx.git(&["switch", "-qc", "left"]);
    std::fs::write(fx.root().join("b.bin"), [0u8, 9, 9, 9]).unwrap();
    fx.git(&["commit", "-qam", "left"]);
    fx.git(&["switch", "-q", "dev"]);
    std::fs::write(fx.root().join("b.bin"), [0u8, 7, 7, 7, 7]).unwrap();
    fx.git(&["commit", "-qam", "trunk"]);
    fx.commit("after.txt", "a\n");
    fx.git(&["switch", "-qc", "right"]);
    fx.commit("right.txt", "r\n");
    fx.git(&["switch", "-q", "dev"]);
    let found = branches(fx.root(), "dev", "main").unwrap();
    let left = found.iter().find(|b| b.name == "left").unwrap();
    assert_eq!(left.call, Call::MergeTrunk, "{left:?}");
    assert_eq!(left.conflicts, ["b.bin"]);
    assert_eq!(left.reason, None);
    let right = found.iter().find(|b| b.name == "right").unwrap();
    assert_eq!(right.call, Call::Land);
}

/// A branch `name` off the trunk with one commit of `text` in `path`; its tip.
fn off_the_trunk(fx: &Fx, name: &str, path: &str, text: &str) -> String {
    fx.git(&["switch", "-qc", name]);
    let tip = fx.commit(path, text);
    fx.git(&["switch", "-q", "dev"]);
    tip
}

/// Takes the object `id` out of the repository.
fn lose(fx: &Fx, id: &str) {
    let (dir, file) = id.split_at(2);
    std::fs::remove_file(fx.root().join(".git/objects").join(dir).join(file)).unwrap();
}

// Mutation that fails it: the failure of one branch taken for the report's, or for that of the branches
// beside it.
#[test]
fn a_branch_with_an_object_lost_is_unreadable_between_two_that_are_read() {
    let fx = Fx::new();
    fx.commit("a.txt", "one\n");
    off_the_trunk(&fx, "a", "own.txt", "a\n");
    off_the_trunk(&fx, "b", "own.txt", "b\n");
    fx.git(&["switch", "-q", "b"]);
    let tip = fx.commit("own.txt", "b again\n");
    fx.git(&["switch", "-q", "dev"]);
    off_the_trunk(&fx, "c", "own.txt", "c\nc\n");
    let rows = || {
        branches(fx.root(), "dev", "main")
            .unwrap()
            .into_iter()
            .map(|b| (b.name, b.commits, b.changed, b.call, b.reason.is_some()))
            .collect::<Vec<_>>()
    };
    let of = |name: &str, commits, changed, call, reason| {
        (name.to_string(), commits, changed, call, reason)
    };
    let (a, c) = (
        of("a", 1, 1, Call::Land, false),
        of("c", 1, 2, Call::Land, false),
    );
    assert_eq!(rows(), [
        a.clone(),
        of("b", 2, 1, Call::Land, false),
        c.clone()
    ]);
    // What the file holds at the tip, without which its lines are not counted.
    lose(&fx, &fx.git(&["rev-parse", &format!("{tip}:own.txt")]));
    assert_eq!(rows(), [
        a.clone(),
        of("b", 2, 0, Call::Unreadable, true),
        c.clone()
    ]);
    // The commit before the tip, without which its commits are not either.
    lose(&fx, &fx.git(&["rev-parse", &format!("{tip}^")]));
    assert_eq!(rows(), [a, of("b", 0, 0, Call::Unreadable, true), c]);
}

// Mutation that fails it: every branch of a start asked of alone where git refuses a merge in it, the first
// of them called for the one that was refused, or the words of what merges files for git given for its own.
#[test]
fn the_merges_go_on_after_one_git_refuses() {
    let fx = Fx::new();
    // What merges one file says so and leaves a conflict, and what merges the other breaks, at which
    // git ends.
    std::fs::create_dir_all(fx.root().join(".git/info")).unwrap();
    std::fs::write(
        fx.root().join(".git/info/attributes"),
        "own.txt merge=says\nbad.txt merge=breaks\n",
    )
    .unwrap();
    let ran = fx.root().join(".git/ran");
    let says = format!(
        "echo of its own >&2; echo ran >> '{}'; false",
        ran.display()
    );
    fx.git(&["config", "merge.says.driver", &says]);
    fx.git(&["config", "merge.breaks.driver", "echo of its own >&2; exit 200"]);
    fx.commit("bad.txt", "trunk\n");
    fx.commit("own.txt", "trunk\n");
    for (name, path, text) in [
        ("a", "own.txt", "a\n"),
        ("b", "bad.txt", "b\n"),
        ("c", "own.txt", "c\nc\n"),
        ("d", "bad.txt", "d\n"),
        ("e", "free.txt", "e\n"),
    ] {
        off_the_trunk(&fx, name, path, text);
    }
    fx.git(&["switch", "-q", "d"]);
    fx.commit("own.txt", "d\n");
    fx.git(&["switch", "-q", "dev"]);
    fx.commit("own.txt", "trunk again\n");
    fx.commit("bad.txt", "trunk again\n");
    let rows: Vec<_> = branches(fx.root(), "dev", "main")
        .unwrap()
        .into_iter()
        .map(|b| (b.name, b.call, b.conflicts, b.reason))
        .collect();
    let refused = rows[1].3.clone().expect("git's words");
    assert!(
        refused.contains("fatal: failure to merge") && !refused.contains("of its own"),
        "{refused}"
    );
    let of = |name: &str, call, conflicts: &[&str]| {
        let conflicts: Vec<String> = conflicts.iter().map(|file| file.to_string()).collect();
        (name.to_string(), call, conflicts, None)
    };
    assert_eq!(rows[0], of("a", Call::MergeTrunk, &["own.txt"]));
    assert_eq!(rows[1].1, Call::Unreadable);
    assert_eq!(rows[2], of("c", Call::MergeTrunk, &["own.txt"]));
    assert_eq!(rows[3].1, Call::Unreadable);
    assert_eq!(rows[3].3.as_deref(), Some(refused.as_str()));
    assert_eq!(rows[4], of("e", Call::Land, &[]));
    // Three branches touch that file, and each is merged once.
    assert_eq!(std::fs::read_to_string(ran).unwrap().lines().count(), 3);
}

// Mutation that fails it: the commits of all the branches given to each, or one that two parents lead to
// counted twice.
#[test]
fn the_commits_of_a_tip_are_those_it_reaches_among_the_ones_off_the_trunk() {
    let listed = "m l r\nl f\nr f\nf t\nx t\n";
    assert_eq!(commits_of(listed, &["m", "l", "x", "t"]), [4, 2, 1, 0]);
    assert_eq!(commits_of("", &["t"]), [0]);
}

// Mutation that fails it: the first line given for the reason, whoever wrote it, or a failure with no words
// of git's own given none.
#[test]
fn the_reason_of_a_failure_is_git_s_own_lines_where_it_wrote_any() {
    for (written, why) in [
        (
            "merging a.txt\nerror: no\n  fatal: stops\n",
            "error: no\nfatal: stops",
        ),
        (
            "merge-tree: x - not something\n\nand more",
            "merge-tree: x - not something\nand more",
        ),
        (" \n", "git gave no reason"),
    ] {
        assert_eq!(why_of(written), why);
    }
}

const ONE: &str = "1111111111111111111111111111111111111111";
const TWO: &str = "2222222222222222222222222222222222222222";
/// An id of the longer kind.
const LONG: &str = "3333333333333333333333333333333333333333333333333333333333333333";

// Mutation that fails it: every second base taken for the next branch's, or a range with none left out.
#[test]
fn the_bases_of_many_ranges_are_told_apart() {
    let printed = format!("{ONE}\n{TWO}\n^{TWO}\n^{ONE}\n{ONE}\n{TWO}\n{LONG}\n{LONG}\n^{LONG}\n");
    assert_eq!(
        bases_of(&printed, 3),
        Some(vec![Some(TWO.to_string()), None, Some(LONG.to_string())])
    );
    for (printed, many) in [(printed.as_str(), 2), (printed.as_str(), 4), ("fatal: no\nmore\n", 1)]
    {
        assert_eq!(bases_of(printed, many), None, "{many}: {printed}");
    }
}

// Mutation that fails it: a branch that changes nothing given the lines of the one after it, or those of two
// branches on one commit added up.
#[test]
fn the_lines_of_many_pairs_are_told_apart() {
    let printed =
        format!("{ONE}\x001\t2\ta b.txt\0-\t-\tc.bin\0{ONE}\x001\t2\ta b.txt\0{LONG}\x003\t0\td\0");
    assert_eq!(
        changed_of(&printed, &[TWO, ONE, ONE, TWO, LONG]),
        Some(vec![0, 3, 3, 0, 3])
    );
    assert_eq!(changed_of("", &[ONE]), Some(vec![0]));
    assert_eq!(changed_of(&printed, &[ONE, LONG]), None);
    assert_eq!(changed_of("1\t2\ta\0", &[ONE]), None);
}

// Mutation that fails it: the two words for how a merge went taken for one another, or the end of one for a
// file of it.
#[test]
fn many_merges_are_told_apart() {
    let printed = format!("0\0{ONE}\0a b.txt\0c\0\x001\0{TWO}\0\x000\0{LONG}\0\0");
    assert_eq!(merges_of(&printed), [
        Merged::Conflicted(vec!["a b.txt".to_string(), "c".to_string()]),
        Merged::Clean(TWO.to_string()),
        Merged::Conflicted(vec![]),
    ]);
    assert_eq!(merges_of(""), []);
    // One cut off in its files is not whole, and those before it are.
    let cut = format!("1\0{TWO}\0\x000\0{ONE}\0a b.txt\0");
    assert_eq!(merges_of(&cut), [Merged::Clean(TWO.to_string())]);
    for not in [format!("2\0{ONE}\0\0"), "1\0abc\0\0".to_string(), "fatal: no\n".to_string()] {
        assert_eq!(merges_of(&not), [], "{not:?}");
    }
}
