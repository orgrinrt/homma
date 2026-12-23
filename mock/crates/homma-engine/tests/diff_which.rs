//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Which change `homma diff` gives: the working tree, a range, a commit, and what a path leaves of it.

#![cfg(unix)]

mod support;

use support::changes::{Repo, diff_in, of_git};
use support::git_in;

// Mutation that fails it: what is staged left out of the change, or what is not.
#[test]
fn a_change_of_the_tree_is_staged_and_unstaged_alike_and_before_a_first_commit_too() {
    let repo = Repo::bare();
    repo.write("a", "one\n");
    repo.git(&["add", "a"]);
    let out = repo.printed(&[]);
    assert!(
        out.contains("new file mode") && out.ends_with("+one\n"),
        "{out}"
    );
    repo.commit(&[("b", "one\n")]);
    repo.write("a", "staged\n");
    repo.git(&["add", "a"]);
    repo.write("b", "not staged\n");
    assert_eq!(repo.printed(&[]), of_git(&repo, &["HEAD"]));
}

// Mutation that fails it: an end taken from the other, `a...b` read as `a..b`, or a range handed to git
// as it is written.
#[test]
fn a_range_is_two_ends_or_one_to_the_tree_and_nothing_else_git_takes() {
    let repo = Repo::new(4000);
    let first = repo.commit(&[("a", "one\n")]);
    repo.git(&["switch", "-q", "-c", "side"]);
    let side = repo.commit(&[("side", "one\n")]);
    repo.git(&["switch", "-q", "main"]);
    let last = repo.commit(&[("a", "two\n")]);
    repo.write("a", "three\n");
    repo.write("new", "x\n");
    for (range, ends) in [
        ("side..main", [side.as_str(), &last].as_slice()),
        ("side..", &[&side, &last]),
        ("side...main", &[&first, &last]),
        ("main...side", &[&first, &side]),
    ] {
        assert_eq!(
            repo.printed(&["--range", range]),
            of_git(&repo, ends),
            "{range}"
        );
    }
    let one = "not tracked: new\n".to_string() + &of_git(&repo, &[&first]);
    assert_eq!(repo.printed(&["--range", "main~1"]), one);

    for no_range in ["--range=--output=written", "--range=-R", "--range=^main", "--range=.."] {
        let said = repo.refused(2, &[no_range]);
        assert!(said.contains("a range is `a..b`"), "{said}");
    }
    for unknown in ["nowhere", "main..nowhere", "main^!", "main~1^@"] {
        repo.refused(2, &["--range", unknown]);
    }
    assert!(!repo.root.join("written").exists());
}

// Mutation that fails it: a merge given against its second parent, a first commit refused, or every
// file of a commit given as new where the clone lacks its parent.
#[test]
fn a_commit_is_what_it_changed_against_its_first_parent() {
    let repo = Repo::bare();
    let first = repo.commit(&[("a", "one\n")]);
    let out = repo.printed(&["--commit", &first]);
    assert!(
        out.contains("new file mode") && out.ends_with("+one\n"),
        "{out}"
    );
    repo.git(&["switch", "-q", "-c", "side"]);
    repo.commit(&[("side", "one\n")]);
    repo.git(&["switch", "-q", "main"]);
    let second = repo.commit(&[("a", "two\n")]);
    repo.git(&["merge", "-q", "--no-ff", "-m", "chore: merge", "side"]);
    // the tree has changes of its own, which are no part of a commit
    repo.write("a", "three\n");
    assert_eq!(
        repo.printed(&["--commit", "HEAD"]),
        of_git(&repo, &[&second, "HEAD"])
    );
    assert_eq!(
        repo.printed(&["--commit", &second]),
        of_git(&repo, &[&first, &second])
    );

    let url = format!("file://{}", repo.root.display());
    git_in(repo.dir.path(), &[
        "clone", "-q", "--depth", "1", &url, "shallow",
    ]);
    let (code, out, err) = diff_in(&repo.dir.path().join("shallow"), &["--commit", "HEAD"]);
    assert_eq!((code, out.as_str()), (Some(2), ""));
    assert!(err.contains("does not hold the parent of"), "{err}");
}

// Mutation that fails it: a path read from the top of the tree, as a pattern, or one that names nothing
// told as no change.
#[test]
fn a_path_narrows_and_one_that_names_nothing_is_refused() {
    let repo = Repo::new(4000);
    let first =
        repo.commit(&[("sub/a", "one\n"), ("a", "one\n"), ("gone", "one\n"), ("kept", "one\n")]);
    std::fs::remove_file(repo.root.join("gone")).unwrap();
    let second = repo.commit(&[("sub/a", "two\n"), ("a", "two\n"), ("*", "two\n")]);
    std::fs::remove_file(repo.root.join("kept")).unwrap();
    repo.commit(&[]);
    let range = format!("{first}..{second}");
    let of = |path: &str| of_git(&repo, &[&first, &second, "--", path]);

    assert_eq!(repo.printed(&["--range", &range, "a"]), of("a"));
    assert_eq!(repo.printed(&["--range", &range, "*"]), of(":(literal)*"));
    let (code, below, _) = diff_in(&repo.root.join("sub"), &["--range", &range, "a"]);
    assert_eq!((code, below), (Some(0), of("sub/a")));
    // at the first end alone
    assert_eq!(repo.printed(&["--range", &range, "gone"]), of("gone"));
    // at both, unchanged, and nowhere since
    assert_eq!(repo.printed(&["--range", &range, "kept"]), "no change\n");
    let said = repo.refused(1, &["--range", &range, "a", "nowhere"]);
    assert!(said.contains("`nowhere` names nothing"), "{said}");
}

// Mutation that fails it: a path looked for at the two ends that were typed, where the change begins at
// the commit they parted at.
#[test]
fn a_path_both_sides_took_away_is_of_the_change_from_where_they_parted() {
    let repo = Repo::new(4000);
    let base = repo.commit(&[("gone", "one\n"), ("a", "one\n")]);
    repo.git(&["switch", "-q", "-c", "side"]);
    std::fs::remove_file(repo.root.join("gone")).unwrap();
    let side = repo.commit(&[]);
    repo.git(&["switch", "-q", "main"]);
    std::fs::remove_file(repo.root.join("gone")).unwrap();
    repo.commit(&[("a", "two\n")]);
    assert_eq!(
        repo.printed(&["--range", "main...side", "gone"]),
        of_git(&repo, &[&base, &side])
    );
    repo.git(&["switch", "-q", "--orphan", "apart"]);
    repo.commit(&[("other", "one\n")]);
    let said = repo.refused(2, &["--range", "main...apart"]);
    assert!(said.contains("come from is not there"), "{said}");
}

// Mutation that fails it: a head whose commit is missing taken for one before the first commit, by which
// every file is new.
#[test]
fn a_head_that_does_not_read_or_names_a_missing_commit_is_refused() {
    let repo = Repo::new(100);
    let missing = "1234567890".repeat(4) + "\n";
    for broken in [missing.as_str(), "", "garbage\n"] {
        std::fs::write(repo.root.join(".git/refs/heads/main"), broken).unwrap();
        repo.refused(2, &[]);
    }
}
