//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma diff` by the built engine: which change it gives, and how a small one and a large one are
//! printed.

#![cfg(unix)]

mod support;

use std::os::unix::fs::{PermissionsExt as _, symlink};

use support::changes::{Repo, WHOLE, diff_in, lines, offered};
use support::git_in;

/// The patch git prints for `args`, as the verb asks for it.
fn of_git(repo: &Repo, args: &[&str]) -> String {
    let args: Vec<&str> = ["diff", "--abbrev=12"]
        .iter()
        .chain(args)
        .copied()
        .collect();
    repo.git(&args) + "\n"
}

/// The short form of what `args` give, without the lines offered and without its first line, which is
/// given apart.
fn short(repo: &Repo, args: &[&str]) -> (String, Vec<String>) {
    let out = repo.printed(args);
    let mut form = out.lines().map(str::to_string);
    let first = form.next().unwrap();
    assert!(first.starts_with("short form of patch "), "{out}");
    let rest = form
        .take_while(|line| !line.contains(": homma diff"))
        .collect();
    (first, rest)
}

// Mutation that fails it: a patch over two caps printed whole, or one of exactly two in the short form.
#[test]
fn a_change_is_whole_up_to_two_caps_and_in_the_short_form_over_them() {
    let change = |cap: usize, last: &str| {
        let repo = Repo::new(cap);
        repo.commit(&[("a.rs", "\n")]);
        repo.write("a.rs", &("fn one() {}\n".repeat(20) + last));
        repo
    };
    // of an even length, so that a cap is half of it
    let (last, patch) = ["x\n", "xy\n"]
        .into_iter()
        .map(|last| (last, of_git(&change(1, last), &["HEAD"])))
        .find(|(_, patch)| patch.len().is_multiple_of(2))
        .unwrap();
    let whole = change(patch.len() / 2, last);
    assert_eq!(whole.printed(&[]), patch);
    assert_eq!(whole.printed(&["--whole"]), patch);

    let out = change(patch.len() / 2 - 1, last).printed(&[]);
    assert!(out.starts_with("short form of patch "), "{out}");
    assert!(offered(&out, WHOLE).is_some(), "{out}");
}

// Mutation that fails it: any one word of the stat left out, or a name written as git writes it in a
// patch.
#[test]
fn the_stat_says_what_became_of_each_file() {
    let repo = Repo::new(300);
    let long = lines("of a file that moves", 20);
    let quoted = "a \"q\" \u{e4}.txt";
    repo.commit(&[
        ("changed.txt", "one\ntwo\n"),
        ("gone.txt", "one\ntwo\n"),
        ("old/name.txt", &long),
        ("run", "x\n"),
        ("kind", "text\n"),
        (quoted, "one\n"),
    ]);
    repo.write("changed.txt", "one\n2\n3\n");
    repo.write("new.txt", "new\n");
    repo.write("bytes", "\0\u{1}");
    repo.write(quoted, "two\n");
    std::fs::remove_file(repo.root.join("gone.txt")).unwrap();
    std::fs::set_permissions(
        repo.root.join("run"),
        std::fs::Permissions::from_mode(0o755),
    )
    .unwrap();
    std::fs::remove_file(repo.root.join("kind")).unwrap();
    symlink("run", repo.root.join("kind")).unwrap();
    repo.git(&["mv", "old/name.txt", "name.txt"]);
    repo.git(&["add", "--all"]);

    let (first, form) = short(&repo, &[]);
    let patch = of_git(&repo, &["HEAD"]);
    let digest = &blake3::hash(patch.as_bytes()).to_hex()[.. 16];
    assert_eq!(
        first,
        format!(
            "short form of patch {digest}, {} bytes: 8 files, +5 -5",
            patch.len()
        )
    );
    let files: Vec<&str> = form
        .iter()
        .map(String::as_str)
        .filter(|line| !line.starts_with("  "))
        .collect();
    assert_eq!(files, [
        "a \"q\" \u{e4}.txt +1 -1",
        "bytes, new, not text",
        "changed.txt +2 -1",
        "gone.txt +0 -2, taken away",
        "kind +1 -1, of another type",
        "name.txt +0 -0, from old/name.txt",
        "new.txt +1 -0, new",
        "run +0 -0, mode 100644 to 100755",
    ]);
}

// Mutation that fails it: a hunk's place taken from the file before the change, its counts from the
// file's, or its heading left out where git gives none.
#[test]
fn a_line_a_hunk_gives_its_place_its_counts_and_what_it_is_in() {
    let repo = Repo::new(100);
    let body = |at: usize| format!("fn number_{at}() {{\n{}}}\n", lines("inside", 12));
    let before = body(1) + &body(2);
    repo.commit(&[("a.rs", &before), ("b.txt", &lines("line", 30))]);
    let after = before
        .replacen("1 inside", "    first();\n1 inside", 1)
        .replacen("fn number_2", "fn number_two", 1);
    repo.write("a.rs", &after);
    // a heading of git's is any line that begins with a letter, and these begin with a digit
    let mut b: Vec<String> = lines("line", 30).lines().map(str::to_string).collect();
    b.drain(9 .. 11);
    b[25] = format!("--- {}", "long ".repeat(30));
    repo.write("b.txt", &(b.join("\n") + "\n"));
    let (_, form) = short(&repo, &[]);
    assert_eq!(form, [
        "a.rs +2 -1".to_string(),
        "  a.rs:1 +1 -0 first();".to_string(),
        "  a.rs:13 +1 -1 fn number_1() {".to_string(),
        "b.txt +1 -3".to_string(),
        "  b.txt:7 +0 -2 10 line".to_string(),
        "  b.txt:23 +1 -1 28 line".to_string(),
    ]);
}

// Mutation that fails it: a heading printed whole, whatever its length.
#[test]
fn a_heading_is_cut_to_eighty_characters() {
    let repo = Repo::new(150);
    repo.commit(&[("a.txt", "x\n")]);
    repo.write("a.txt", &format!("x\n{}\n", "\u{e4}".repeat(200)));
    let (_, form) = short(&repo, &[]);
    assert_eq!(form[1], format!("  a.txt:1 +1 -0 {}", "\u{e4}".repeat(80)));
}

// Mutation that fails it: a character of the change that moves what is printed, or ends a line, printed as
// it is in a heading, or in the refusal of a name.
#[test]
fn what_is_told_of_a_change_is_on_one_line_whatever_it_holds() {
    let repo = Repo::new(150);
    repo.commit(&[("a.txt", "x\n")]);
    let line = "b\u{1b}[2K\u{2028}a line of its own".to_string();
    repo.write("a.txt", &format!("x\n{line}\n{}", "c\n".repeat(200)));
    let (_, form) = short(&repo, &[]);
    assert_eq!(
        form[1],
        "  a.txt:1 +201 -0 b\\u{1b}[2K\\u{2028}a line of its own"
    );
    let said = repo.refused(1, &["no\nwhere"]);
    assert!(
        said.contains("`no\\u{a}where`") && said.lines().count() == 1,
        "{said}"
    );
}

// Mutation that fails it: a new file passed over in silence, a directory of them named file by file,
// or a conflict told as any other change.
#[test]
fn a_working_tree_names_what_is_in_conflict_and_what_is_not_tracked() {
    let repo = Repo::new(4000);
    repo.commit(&[("a", "one\n"), ("b", "one\n"), (".gitignore", "ignored\n")]);
    repo.git(&["switch", "-q", "-c", "side"]);
    repo.commit(&[("a", "theirs\n")]);
    std::fs::remove_file(repo.root.join("b")).unwrap();
    repo.commit(&[]);
    repo.git(&["switch", "-q", "main"]);
    repo.commit(&[("a", "ours\n"), ("b", "ours\n")]);
    let merge = support::git()
        .arg("-C")
        .arg(&repo.root)
        .args(["merge", "-q", "side"])
        .output()
        .unwrap();
    assert!(!merge.status.success(), "the two conflict");
    repo.write("new.txt", "x\n");
    repo.write("dir/one", "x\n");
    repo.write("dir/two", "x\n");
    repo.write("ignored", "x\n");

    let out = repo.printed(&[]);
    let beside = "in conflict: a\nin conflict: b\nnot tracked: dir/\nnot tracked: new.txt\n";
    let patch = out.strip_prefix(beside).unwrap_or_else(|| panic!("{out}"));
    // `b` is in the tree as the last commit has it, so it is no part of the patch
    assert!(patch.starts_with("diff --git a/a b/a\n"), "{out}");
    assert_eq!(patch.matches("diff --git").count(), 1, "{out}");
    // neither is one of a change between two commits
    let between = repo.printed(&["--range", "HEAD~1..HEAD"]);
    assert!(between.starts_with("diff --git a/a b/a\n"), "{between}");
    // from below the top the whole tree is meant all the same
    let (_, below, _) = diff_in(&repo.root.join("dir"), &[]);
    assert_eq!(below, out);
}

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

// Mutation that fails it: the digest made of the text, in which the byte is a mark any other such byte is
// too, or nothing said of the mark.
#[test]
fn the_digest_is_of_the_bytes_git_wrote_and_a_replaced_one_is_said() {
    let repo = Repo::new(4000);
    repo.commit(&[("a", "x\n")]);
    std::fs::write(repo.root.join("a"), b"c\xe9\n").unwrap();
    let (code, out, err) = repo.diff(&[]);
    assert_eq!(code, Some(0));
    assert!(out.ends_with("+c\u{fffd}\n"), "{out}");
    assert!(
        err.contains("is not UTF-8") && err.lines().count() == 1,
        "{err}"
    );
    let git = support::git()
        .arg("-C")
        .arg(&repo.root)
        .args(["diff", "--abbrev=12"])
        .output()
        .unwrap();
    assert!(git.stdout.ends_with(b"+c\xe9\n"));
    let digest = &blake3::hash(&git.stdout).to_hex()[.. 16];
    assert_eq!(json(&repo, &[])["patch"], digest);
    let out = support::bin()
        .current_dir(&repo.root)
        .args(["--output", "json", "diff"])
        .output()
        .unwrap();
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("is not UTF-8"),
        "{out:?}"
    );
}

/// The document `homma diff` with `args` gives.
fn json(repo: &Repo, args: &[&str]) -> serde_json::Value {
    let out = support::bin()
        .current_dir(&repo.root)
        .args(["--output", "json", "diff"])
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    serde_json::from_slice(&out.stdout).unwrap()
}

// Mutation that fails it: a field left out, or the document cut as an answer is.
#[test]
fn a_change_under_json_is_one_document_whole() {
    let repo = Repo::new(10);
    let long = lines("of a file that moves", 20);
    repo.commit(&[("a", "one\n"), ("old", &long)]);
    repo.write("a", "two\n");
    repo.write("bytes", "\0");
    repo.git(&["add", "bytes"]);
    repo.git(&["mv", "old", "moved"]);
    repo.write("new", "x\n");
    let patch = of_git(&repo, &["HEAD"]);
    let digest = &blake3::hash(patch.as_bytes()).to_hex()[.. 16];
    assert_eq!(
        json(&repo, &[]),
        serde_json::json!({
            "patch": digest,
            "bytes": patch.len(),
            "added": 1,
            "deleted": 1,
            "files": [
                {
                    "path": "a", "added": 1, "deleted": 1, "is": [],
                    "hunks": [{
                        "place": "a:1", "added": 1, "deleted": 1, "heading": "one",
                        "text": "@@ -1 +1 @@\n-one\n+two\n",
                    }],
                },
                {"path": "bytes", "is": ["new", "not text"], "hunks": []},
                {
                    "path": "moved", "from": "old", "added": 0, "deleted": 0, "is": ["from old"],
                    "hunks": [],
                },
            ],
            "in_conflict": [],
            "not_tracked": ["new"],
        })
    );
}

// Mutation that fails it: an exit that tells no change as a failure, or nothing said of it.
#[test]
fn no_change_is_said_and_is_no_failure() {
    let repo = Repo::new(100);
    assert_eq!(repo.printed(&[]), "no change\n");
    assert_eq!(repo.printed(&["--whole"]), "no change\n");
    assert_eq!(repo.printed(&["--abstract"]), "no change\n");
    let outside = tempfile::tempdir().unwrap();
    let (code, out, err) = diff_in(outside.path(), &[]);
    assert_eq!((code, out.as_str()), (Some(2), ""));
    assert!(err.contains("is in no git work tree"), "{err}");
}

// Mutation that fails it: one of two flags passed over where they ask for two things.
#[test]
fn flags_that_ask_for_two_things_are_refused() {
    let repo = Repo::new(100);
    for args in [
        &["--range", "a..b", "--commit", "c"][..],
        &["--hunk", "a:1", "--whole"],
        &["--hunk", "a:1", "--abstract"],
        &["--whole", "--abstract"],
        &["--hunk", "a"],
        &["--hunk", ":1"],
        &["--commit", "a..b"],
        &["--commit=-x"],
    ] {
        repo.refused(2, args);
    }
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

// Mutation that fails it: a short form of a patch there is none of, or an abstract of one offered.
#[test]
fn files_not_tracked_alone_have_no_short_form_and_no_abstract() {
    let repo = Repo::new(100);
    for at in 0 .. 5 {
        repo.write(&format!("a new file of a long name, number {at}"), "x\n");
    }
    let first = "not tracked: a new file of a long name, number 0\n";
    let (code, out, err) = repo.diff(&[]);
    assert_eq!(code, Some(0));
    assert!(
        out.starts_with(first) && !out.contains("homma diff"),
        "{out}"
    );
    assert!(err.contains("the rest: homma more "), "{err}");
    let why = "there is no abstract: no file git tracks changed";
    let (code, out, err) = repo.diff(&["--abstract"]);
    assert_eq!(code, Some(0));
    assert!(out.starts_with(first), "{out}");
    assert!(err.ends_with(&format!("homma: {why}\n")), "{err}");
    assert_eq!(json(&repo, &["--abstract"])["note"], why);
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
