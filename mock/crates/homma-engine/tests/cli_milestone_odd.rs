//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma milestone branches` through the binary, over repositories of an odd shape: a file against a
//! directory, a clone cut short, ids of the longer kind, references to nothing, and very many branches.

mod support;

use std::io::Write;
use std::path::Path;
use std::process::Stdio;

use support::milestone::{commit_file, workspace};
use support::{bin, git, git_in};

/// The lines `milestone branches` prints of `x` with `flags`, its exit 0.
fn listed(cfg: &str, flags: &[&str]) -> Vec<String> {
    let out = bin()
        .args(["-c", cfg, "milestone", "branches", "x"])
        .args(flags)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect()
}

/// The branch `name` off the trunk with `path` written on it, by its tip.
fn branch(root: &Path, name: &str, path: &str) -> String {
    git_in(root, &["switch", "-qc", name]);
    let tip = commit_file(root, path, "own\n");
    git_in(root, &["switch", "-q", "main"]);
    tip
}

// Mutation that fails it: the file named as git was given its side, which is by a commit.
#[test]
fn a_file_that_is_a_directory_on_the_other_side_is_named_for_the_side_that_holds_it() {
    let (dir, cfg) = workspace();
    let root = dir.path().join("x");
    branch(&root, "feature/x", "d/inner");
    branch(&root, "feature/y", "e");
    commit_file(&root, "d", "trunk\n");
    commit_file(&root, "e/inner", "trunk\n");
    assert_eq!(listed(&cfg, &["--conflicts"]), [
        "feature/x  merge-trunk  1 lines  1 commits  conflicts: 1 file",
        "    d~main",
        "feature/y  merge-trunk  1 lines  1 commits  conflicts: 1 file",
        "    e~feature_y",
    ]);
}

// Mutation that fails it: a clone that lacks the shared history ending the report, or its branches called
// for what is not there.
#[test]
fn a_clone_cut_short_before_the_shared_history_calls_its_branches_unrelated() {
    let (dir, cfg) = workspace();
    let root = dir.path().join("x");
    let side = branch(&root, "side", "s.txt");
    let trunk = commit_file(&root, "own.txt", "trunk\n");
    // What a clone of depth one keeps of what it lacks.
    std::fs::write(root.join(".git/shallow"), format!("{side}\n{trunk}\n")).unwrap();
    assert_eq!(listed(&cfg, &[]), ["side  unrelated  0 lines  1 commits"]);
}

// Mutation that fails it: an id read as one of forty digits.
#[test]
fn a_repository_of_longer_ids_is_read_like_any_other() {
    let (dir, cfg) = workspace();
    let root = dir.path().join("x");
    std::fs::remove_dir_all(root.join(".git")).unwrap();
    git_in(&root, &[
        "init",
        "-q",
        "-b",
        "main",
        "--object-format=sha256",
    ]);
    git_in(&root, &["config", "user.email", "t@t"]);
    git_in(&root, &["config", "user.name", "t"]);
    git_in(&root, &["config", "commit.gpgsign", "false"]);
    assert_eq!(commit_file(&root, "shared.txt", "line\n").len(), 64);
    branch(&root, "clean", "own.txt");
    branch(&root, "clash", "shared.txt");
    commit_file(&root, "shared.txt", "trunk\n");
    assert_eq!(listed(&cfg, &[]), [
        "clash  merge-trunk  2 lines  1 commits  conflicts: 1 file",
        "clean  land  1 lines  1 commits",
    ]);
}

// Mutation that fails it: a reference git cannot follow ending the report of the others.
#[test]
fn a_reference_to_what_is_not_there_is_its_own_branch_s_failure() {
    let (dir, cfg) = workspace();
    let root = dir.path().join("x");
    branch(&root, "clean", "own.txt");
    std::fs::write(
        root.join(".git/refs/heads/gone"),
        format!("{}\n", "1".repeat(40)),
    )
    .unwrap();
    let rows = listed(&cfg, &[]);
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert_eq!(rows[0], "clean  land  1 lines  1 commits");
    assert!(
        rows[1].starts_with("gone  unreadable  0 lines  0 commits  reason: "),
        "{rows:?}"
    );
}

// Mutation that fails it: what is written to git not read while it answers, or its words past one pipe lost.
#[test]
fn many_hundred_branches_are_each_read() {
    const MANY: usize = 600;
    let (dir, cfg) = workspace();
    let root = dir.path().join("x");
    let base = commit_file(&root, "shared.txt", "line\n");
    let mut made = String::new();
    for n in 0 .. MANY {
        let own = "own\n".repeat(n % 7 + 1);
        made.push_str(&format!(
            "commit refs/heads/b{n:03}\ncommitter t <t@t> {n} +0000\ndata 1\nx\nfrom {base}\nM 100644 \
             inline own.txt\ndata {}\n{own}\n",
            own.len()
        ));
    }
    let mut import = git()
        .arg("-C")
        .arg(&root)
        .args(["fast-import", "--quiet"])
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    import
        .stdin
        .take()
        .unwrap()
        .write_all(made.as_bytes())
        .unwrap();
    assert!(import.wait().unwrap().success());
    let out = bin()
        .args(["-c", &cfg, "--output", "json", "milestone", "branches", "x"])
        .output()
        .unwrap();
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let rows = report["branches"].as_array().unwrap();
    assert_eq!(rows.len(), MANY);
    for (n, row) in rows.iter().enumerate() {
        assert_eq!(
            (&row["name"], &row["call"], &row["changed"], &row["commits"]),
            (
                &format!("b{n:03}").into(),
                &"land".into(),
                &(n % 7 + 1).into(),
                &1.into()
            ),
            "{row}"
        );
    }
}
