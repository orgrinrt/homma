//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma milestone branches` through the binary, over repositories built here.

mod support;

#[cfg(unix)]
use std::path::Path;

use predicates::prelude::*;
use support::milestone::{commit_file, workspace};
use support::{bin, git_in, minimal_config_toml};

#[test]
fn branches_prints_each_branch_the_trunk_lacks_with_its_conflicts_and_call() {
    let (dir, cfg) = workspace();
    let root = dir.path().join("x");
    // With every branch on the trunk there is nothing to say.
    let (none, _) = said(&cfg, &["milestone", "branches", "x"]);
    assert_eq!(none, "");
    commit_file(&root, "shared.txt", "line\n");
    git_in(&root, &["switch", "-qc", "clean"]);
    commit_file(&root, "c.txt", "a\n");
    git_in(&root, &["switch", "-q", "main"]);
    git_in(&root, &["switch", "-qc", "clash"]);
    commit_file(&root, "shared.txt", "branch\n");
    git_in(&root, &["switch", "-q", "main"]);
    commit_file(&root, "shared.txt", "trunk\n");
    git_in(&root, &["switch", "-q", "--orphan", "island"]);
    commit_file(&root, "island.txt", "alone\n");
    git_in(&root, &["switch", "-q", "main"]);
    bin()
        .args(["-c", &cfg, "milestone", "branches", "x"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "clash  merge-trunk  2 lines  1 commits  conflicts: 1 file\n",
        ))
        .stdout(predicate::str::contains(
            "island  unrelated  0 lines  1 commits",
        ))
        .stdout(predicate::str::contains("clean  land  1 lines  1 commits"));
    bin()
        .args(["-c", &cfg, "--output", "json", "milestone", "branches", "x"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"call\": \"merge-trunk\""));
}

/// The workspace of [`workspace`] in a repository of its own, its frame cutting at `cap` bytes, with a
/// branch `clash` of `x` in conflict with the trunk over each of `files`.
fn clashing(cap: usize, files: &[&str]) -> (tempfile::TempDir, String) {
    let (dir, cfg) = workspace();
    support::clone_at(dir.path(), ".", None);
    let more = format!("{}\n[more]\ncap_bytes = {cap}\n", minimal_config_toml());
    std::fs::write(&cfg, more).unwrap();
    let root = dir.path().join("x");
    let write_all = |text: &str| {
        for file in files {
            commit_file(&root, file, text);
        }
    };
    write_all("line\n");
    git_in(&root, &["switch", "-qc", "clash"]);
    write_all("branch\n");
    git_in(&root, &["switch", "-q", "main"]);
    write_all("trunk\n");
    (dir, cfg)
}

/// What `homma <args>` wrote to standard output and to standard error, the call having passed.
fn said(cfg: &str, args: &[&str]) -> (String, String) {
    typed(&[&["-c", cfg], args].concat())
}

/// The same for the words `args` alone, as a line the engine printed has them.
fn typed(args: &[&str]) -> (String, String) {
    let out = bin().args(args).output().unwrap();
    assert!(out.status.success(), "{args:?}: {out:?}");
    (
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

// Mutation that fails it: the files on the branch's own line, or a choice offered for a list shorter
// than a cap.
#[test]
fn the_files_in_conflict_are_counted_and_named_a_line_each_only_where_asked() {
    let (_dir, cfg) = clashing(12000, &["one.txt", "two.txt"]);
    let row = "clash  merge-trunk  4 lines  2 commits  conflicts: 2 files\n";
    let (counted, _) = said(&cfg, &["milestone", "branches", "x"]);
    assert_eq!(counted, row);
    let (named, _) = said(&cfg, &["milestone", "branches", "--conflicts", "x"]);
    assert_eq!(named, format!("{row}    one.txt\n    two.txt\n"));
    // The document names them either way.
    let json = ["--output", "json", "milestone", "branches", "x"];
    let (plain, _) = said(&cfg, &json);
    let (asked, _) = said(&cfg, &[&json[..], &["--conflicts"]].concat());
    assert_eq!(plain, asked);
    let doc: serde_json::Value = serde_json::from_str(&plain).unwrap();
    assert_eq!(
        doc["branches"][0]["conflicts"],
        serde_json::json!(["one.txt", "two.txt"])
    );
}

// Mutation that fails it: a name printed as git holds it, which gives one that has a line end in it two
// lines, the second of which is no name.
#[cfg(unix)]
#[test]
fn a_file_in_conflict_is_one_line_whatever_its_name_holds() {
    let (_dir, cfg) = clashing(12000, &["one\ntwo.txt", "p\u{e4}iv\u{e4} 1.txt"]);
    let (named, _) = said(&cfg, &["milestone", "branches", "--conflicts", "x"]);
    let files: Vec<&str> = named.lines().skip(1).collect();
    assert_eq!(files, ["    one\\u{a}two.txt", "    p\u{e4}iv\u{e4} 1.txt"]);
    let (json, _) = said(&cfg, &["--output", "json", "milestone", "branches", "x"]);
    let doc: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(doc["branches"][0]["conflicts"][0], "one\ntwo.txt");
}

// Mutation that fails it: the answer printed past the frame, whole and with nothing kept, or the
// choice written for another repository than the one asked of.
#[test]
fn a_list_of_a_cap_is_offered_as_a_line_to_type_and_its_answer_is_cut_and_taken_up() {
    let files: Vec<String> = (10 .. 40).map(|n| format!("file-{n}.txt")).collect();
    let files: Vec<&str> = files.iter().map(String::as_str).collect();
    // Thirty lines of sixteen bytes are left out, and the row alone is under two caps.
    let (_dir, cfg) = clashing(200, &files);
    let row = "clash  merge-trunk  60 lines  30 commits  conflicts: 30 files\n";
    let (counted, _) = said(&cfg, &["milestone", "branches", "x"]);
    let offered = counted
        .strip_prefix(row)
        .and_then(|rest| rest.strip_prefix("the files in conflict: homma "))
        .unwrap_or_else(|| panic!("no choice after the row: {counted}"));
    assert_eq!(
        offered,
        format!("milestone branches --config={cfg} --conflicts x\n")
    );
    let words: Vec<&str> = offered.split_whitespace().collect();
    let (mut printed, mut err) = typed(&words);
    assert!(err.contains("; the rest: homma more "), "{err}");
    while let Some((_, line)) = err.trim_end().split_once("; the rest: homma ") {
        let words: Vec<&str> = line.split_whitespace().collect();
        let (rest, more) = typed(&words);
        printed.push_str(&rest);
        err = more;
    }
    let named: String = files.iter().map(|f| format!("    {f}\n")).collect();
    assert_eq!(printed, format!("{row}{named}"));
}

/// A directory holding a `git` that fails the subcommand `sub` the way a broken
/// repository does, two lines and exit 128, and hands every other call to the real one.
#[cfg(unix)]
fn git_that_fails(dir: &Path, sub: &str) -> String {
    git_through(
        dir,
        &format!(
            "case \"$1 $2\" in '{sub} '*)\n  echo 'fatal: shim refuses {sub}' >&2\n  echo 'fatal: and stops' >&2\n  exit 128\nesac"
        ),
    )
}

/// A directory holding a `git` that runs `lines` of shell, in which `$real` is the real one, and hands
/// the call to that, as a search path that begins with it.
#[cfg(unix)]
fn git_through(dir: &Path, lines: &str) -> String {
    let real = std::process::Command::new("sh")
        .args(["-c", "command -v git"])
        .output()
        .unwrap();
    let real = String::from_utf8(real.stdout).unwrap().trim().to_string();
    let shim = dir.join("git");
    homma_fixture::script(
        &shim,
        &format!("#!/bin/sh\nreal='{real}'\n{lines}\nexec \"$real\" \"$@\"\n"),
        0o755,
    );
    format!(
        "{}:{}",
        dir.display(),
        std::env::var("PATH").unwrap_or_default()
    )
}

#[cfg(unix)]
#[test]
fn a_branch_git_cannot_compare_is_listed_unreadable_with_its_reason_shown() {
    let (dir, cfg) = workspace();
    let root = dir.path().join("x");
    commit_file(&root, "shared.txt", "line\n");
    git_in(&root, &["switch", "-qc", "side"]);
    commit_file(&root, "s.txt", "a\n");
    git_in(&root, &["switch", "-q", "main"]);
    let shims = tempfile::tempdir().unwrap();
    let path = git_that_fails(shims.path(), "diff-tree");
    bin()
        .env("PATH", &path)
        .args(["-c", &cfg, "milestone", "branches", "x"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "side  unreadable  0 lines  1 commits  reason: fatal: shim refuses diff-tree; fatal: and stops\n",
        ));
    bin()
        .env("PATH", &path)
        .args(["-c", &cfg, "--output", "json", "milestone", "branches", "x"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"call\": \"unreadable\""))
        .stdout(predicate::str::contains(
            r#""reason": "fatal: shim refuses diff-tree\nfatal: and stops""#,
        ));
}

#[cfg(unix)]
#[test]
fn a_merge_git_refuses_to_make_is_listed_unreadable_with_its_reason_and_its_lines() {
    let (dir, cfg) = workspace();
    let root = dir.path().join("x");
    commit_file(&root, "shared.txt", "line\n");
    git_in(&root, &["switch", "-qc", "side"]);
    commit_file(&root, "s.txt", "a\n");
    git_in(&root, &["switch", "-q", "main"]);
    let shims = tempfile::tempdir().unwrap();
    let path = git_that_fails(shims.path(), "merge-tree");
    // every other call is real here, so the branch is read as far as its merge
    bin()
        .env("PATH", &path)
        .args(["-c", &cfg, "milestone", "branches", "x"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "side  unreadable  1 lines  1 commits  reason: fatal: shim refuses merge-tree; fatal: and stops\n",
        ));
    bin()
        .env("PATH", &path)
        .args(["-c", &cfg, "--output", "json", "milestone", "branches", "x"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"call\": \"unreadable\""))
        .stdout(predicate::str::contains(
            r#""reason": "fatal: shim refuses merge-tree\nfatal: and stops""#,
        ));
}

// Mutation that fails it: the reason printed as git wrote it, which gives the branch a second line.
#[cfg(unix)]
#[test]
fn a_branch_whose_reason_is_of_several_lines_is_one_line_still() {
    let (dir, cfg) = workspace();
    let root = dir.path().join("x");
    git_in(&root, &["switch", "-qc", "side"]);
    commit_file(&root, "s.txt", "a\n");
    git_in(&root, &["switch", "-q", "main"]);
    let shims = tempfile::tempdir().unwrap();
    let path = git_that_fails(shims.path(), "rev-list");
    let out = bin()
        .env("PATH", &path)
        .args(["-c", &cfg, "milestone", "branches", "x"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(text.lines().count(), 1, "{text}");
    assert!(text.starts_with("side  unreadable  "), "{text}");
    assert!(
        text.ends_with("fatal: shim refuses rev-list; fatal: and stops\n"),
        "{text}"
    );
}

// Mutation that fails it: a start that fails taken for the answer of every branch it was given, or the
// answers of the others handed out one place off.
#[cfg(unix)]
#[test]
fn a_branch_one_start_of_git_fails_on_leaves_the_others_as_they_are() {
    let (dir, cfg) = workspace();
    let root = dir.path().join("x");
    commit_file(&root, "shared.txt", "line\n");
    let mut tips = Vec::new();
    for (name, file) in [("a", "own.txt"), ("b", "own.txt"), ("c", "shared.txt")] {
        git_in(&root, &["switch", "-qc", name]);
        tips.push(commit_file(&root, file, &format!("{name}\n")));
        git_in(&root, &["switch", "-q", "main"]);
    }
    commit_file(&root, "shared.txt", "trunk\n");
    let (a, c) = (
        "a  land  1 lines  1 commits",
        "c  merge-trunk  2 lines  1 commits  conflicts: 1 file",
    );
    let stops = "echo 'fatal: not that one' >&2; exit 128";
    // It has written each merge before that one, as git has where it ends by itself.
    let merges = "sed '/B_TIP/,$d' \"$0.in\" | \"$real\" \"$@\"";
    let refuses = format!("{merges}; {stops}");
    let cut = format!("{merges}; kill -KILL $$");
    let silent = format!("{merges}; exit 200");
    for (sub, ends, why, read, starts) in [
        // All three, and then each alone.
        (
            "rev-list",
            stops,
            "fatal: not that one",
            "0 lines  0 commits",
            1 + 3,
        ),
        (
            "rev-parse",
            stops,
            "fatal: not that one",
            "0 lines  1 commits",
            1 + 3,
        ),
        (
            "diff-tree",
            stops,
            "fatal: not that one",
            "0 lines  1 commits",
            1 + 3,
        ),
        // All three, and then the one after the merge that was refused.
        (
            "merge-tree",
            &refuses,
            "fatal: not that one",
            "1 lines  1 commits",
            1 + 1,
        ),
        // Killed with that much written, what it wrote is good, and each after it is alone.
        (
            "merge-tree",
            &cut,
            "a signal ended git",
            "1 lines  1 commits",
            1 + 2,
        ),
        // A script that ran it, killed, ends by itself with 128 and the signal.
        (
            "merge-tree",
            "exit 137",
            "a signal ended git",
            "1 lines  1 commits",
            1 + 3,
        ),
        // No signal has that number, so it is an end of git's own that says nothing.
        (
            "merge-tree",
            &silent,
            "git gave no reason",
            "1 lines  1 commits",
            1 + 1,
        ),
        // Killed, it has written nothing of what it merged, so it is each alone again.
        (
            "merge-tree",
            "kill -KILL $$",
            "a signal ended git",
            "1 lines  1 commits",
            1 + 3,
        ),
    ] {
        let shims = tempfile::tempdir().unwrap();
        // It counts the calls that read a branch, and ends so where the tip of `b` is among its words or in
        // its input.
        let path = git_through(
            shims.path(),
            &r#"if [ "$1" = SUB ]; then
  : > "$0.in"
  case "$*" in *--stdin*) cat > "$0.in" ;; esac
  case "$* $(cat "$0.in")" in *A_TIP*|*B_TIP*|*C_TIP*) echo started >> "$0.starts" ;; esac
  case "$* $(cat "$0.in")" in *B_TIP*) ENDS ;; esac
  exec < "$0.in"
fi"#
            .replace("SUB", sub)
            .replace("ENDS", ends)
            .replace("A_TIP", &tips[0])
            .replace("B_TIP", &tips[1])
            .replace("C_TIP", &tips[2]),
        );
        let out = bin()
            .env("PATH", &path)
            .args(["-c", &cfg, "milestone", "branches", "x"])
            .output()
            .unwrap();
        let said = String::from_utf8(out.stdout).unwrap();
        let b = format!("b  unreadable  {read}  reason: {why}");
        assert_eq!(
            said.lines().collect::<Vec<_>>(),
            [a, &b, c],
            "{sub}: {ends}"
        );
        let started = std::fs::read_to_string(shims.path().join("git.starts")).unwrap();
        assert_eq!(started.lines().count(), starts, "{sub}: {ends}");
    }
}

// Mutation that fails it: a start of git for each branch, for any one thing that is asked of them.
#[cfg(unix)]
#[test]
fn git_is_started_as_often_over_twenty_branches_as_over_two() {
    let (dir, cfg) = workspace();
    let root = dir.path().join("x");
    commit_file(&root, "shared.txt", "line\n");
    let shims = tempfile::tempdir().unwrap();
    let starts = shims.path().join("starts");
    let path = git_through(
        shims.path(),
        &format!("echo \"$1\" >> '{}'", starts.display()),
    );
    let mut made = 0;
    let mut started_over = |many: usize| {
        while made < many {
            git_in(&root, &["switch", "-qc", &format!("b{made:02}")]);
            // Every third is in conflict with the trunk, and the lines of each are its own count.
            let file = if made % 3 == 0 { "shared.txt" } else { "own.txt" };
            commit_file(&root, file, &"own\n".repeat(made + 1));
            git_in(&root, &["switch", "-q", "main"]);
            made += 1;
        }
        commit_file(&root, "shared.txt", &format!("trunk of {many}\n"));
        std::fs::write(&starts, "").unwrap();
        let out = bin()
            .env("PATH", &path)
            .args(["-c", &cfg, "milestone", "branches", "x"])
            .output()
            .unwrap();
        let said = String::from_utf8(out.stdout).unwrap();
        assert!(out.status.success(), "{said}");
        let rows: Vec<String> = (0 .. many)
            .map(|n| {
                if n % 3 == 0 {
                    let lines = n + 2;
                    format!("b{n:02}  merge-trunk  {lines} lines  1 commits  conflicts: 1 file")
                } else {
                    format!("b{n:02}  land  {} lines  1 commits", n + 1)
                }
            })
            .collect();
        assert_eq!(said.lines().collect::<Vec<_>>(), rows);
        std::fs::read_to_string(&starts).unwrap()
    };
    let over_two = started_over(2);
    assert_eq!(started_over(20), over_two);
}

// Mutation that fails it: a git that does not know the call taken for one that failed on each branch, which
// calls every one of them unreadable and ends well.
#[cfg(unix)]
#[test]
fn a_git_that_does_not_know_the_call_ends_the_report_with_the_version_it_needs() {
    let (dir, cfg) = workspace();
    let root = dir.path().join("x");
    for name in ["one", "two"] {
        git_in(&root, &["switch", "-qc", name]);
        commit_file(&root, "own.txt", &format!("{name}\n"));
        git_in(&root, &["switch", "-q", "main"]);
    }
    for unknown in ["stdin", "write-tree"] {
        let shims = tempfile::tempdir().unwrap();
        let path = git_through(
            shims.path(),
            &format!(
                "case \"$1\" in merge-tree)\n  echo \"error: unknown option \\`{unknown}'\" >&2\n  \
                 echo 'usage: git merge-tree <base-tree> <branch1> <branch2>' >&2\n  exit 129\nesac"
            ),
        );
        for output in ["human", "json"] {
            let out = bin()
                .env("PATH", &path)
                .args(["-c", &cfg, "--output", output, "milestone", "branches", "x"])
                .output()
                .unwrap();
            let said = String::from_utf8(out.stderr).unwrap();
            assert_eq!(out.status.code(), Some(2), "{said}");
            assert!(out.stdout.is_empty(), "{:?}", out.stdout);
            assert_eq!(said.lines().count(), 1, "{said}");
            assert!(said.contains("2.39"), "{said}");
        }
    }
}
