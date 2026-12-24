//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma milestone` through the binary, over repositories built here.

mod support;

use std::path::Path;

use predicates::prelude::*;
use support::milestone::{commit_file, workspace};
use support::{bin, git_in};

#[test]
fn milestone_is_listed_and_a_mark_is_quiet_while_base_prints_the_sha() {
    let (dir, cfg) = workspace();
    let root = dir.path().join("x");
    bin()
        .args(["--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("milestone"));
    let first = commit_file(&root, "a.txt", "one\n");
    bin()
        .args(["-c", &cfg, "milestone", "base", "x"])
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "no milestone is marked and no `milestone/*` tag is on the trunk; `homma milestone mark <repo> <sha>` records one",
        ));
    bin()
        .args(["-c", &cfg, "milestone", "mark", "x", &first])
        .assert()
        .success()
        .stdout(predicate::str::is_empty());
    // base reads what the trunk commits, so the caller's commit comes first
    bin()
        .args(["-c", &cfg, "milestone", "base", "x"])
        .assert()
        .failure();
    git_in(&root, &["add", ".homma/milestones.toml"]);
    git_in(&root, &["commit", "-qm", "test: record the milestone"]);
    bin()
        .args(["-c", &cfg, "milestone", "base", "x"])
        .assert()
        .success()
        .stdout(format!("{first}\n"));
    bin()
        .args(["-c", &cfg, "--output", "json", "milestone", "base", "x"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"source\": \"record\""))
        .stdout(predicate::str::contains(&first));
    bin()
        .args(["-c", &cfg, "milestone", "mark", "x", &first])
        .assert()
        .failure()
        .stderr(predicate::str::contains("is already marked"));
    bin()
        .args(["-c", &cfg, "milestone", "base", "nowhere"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("no repository named `nowhere`"));
}

#[test]
fn the_range_reports_print_partitions_and_stand_ins_and_refuse_a_wrong_base() {
    let (dir, cfg) = workspace();
    let root = dir.path().join("x");
    let start = commit_file(&root, "seed.txt", "x\n");
    commit_file(
        &root,
        "mock/crates/k/src/lib.rs",
        "fn a() {}\n// FIXME: later\n",
    );
    commit_file(&root, "docs/guide.md", "g\n");
    bin()
        .args(["-c", &cfg, "milestone", "partition", "x", &start, "HEAD"])
        .assert()
        .success()
        .stdout(predicate::str::contains("2  k source  (1 file, +2 -0)"))
        .stdout(predicate::str::contains(
            "1  (root) document  (1 file, +1 -0)",
        ));
    bin()
        .args(["-c", &cfg, "milestone", "stand-ins", "x", &start, "HEAD"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "mock/crates/k/src/lib.rs:2  FIXME  // FIXME: later",
        ));
    bin()
        .args(["-c", &cfg, "--output", "json", "milestone", "stand-ins", "x", &start, "HEAD"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"marker\": \"FIXME\""));
    bin()
        .args(["-c", &cfg, "milestone", "partition", "x", "HEAD", &start])
        .assert()
        .failure()
        .stderr(predicate::str::contains("is not an ancestor of"));
}

fn head_of(root: &Path) -> String {
    let out = support::git()
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "HEAD"])
        .output()
        .unwrap();
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

fn commit_record(root: &Path) {
    git_in(root, &["add", ".homma/milestones.toml"]);
    git_in(root, &["commit", "-qm", "test: record the milestone"]);
}

#[test]
fn a_milestone_is_frozen_pinned_marked_and_shown_with_its_ranges() {
    let (dir, cfg) = workspace();
    let root = dir.path().join("x");
    let first = commit_file(&root, "a.txt", "one\n");
    let run = |args: &[&str]| {
        let mut all = vec!["-c", cfg.as_str(), "milestone"];
        all.extend_from_slice(args);
        bin().args(all).assert()
    };
    run(&["mark", "x", &first])
        .success()
        .stdout(predicate::str::is_empty());
    commit_record(&root);
    let frozen = head_of(&root);
    run(&["freeze", "x"])
        .success()
        .stdout(predicate::str::contains("milestone 2"))
        .stdout(predicate::str::contains(format!("  base    {first}")))
        .stdout(predicate::str::contains(format!("  freeze  {frozen}")));
    commit_record(&root);
    let tip = commit_file(&root, "a.txt", "two\n");
    // a step out of order is refused, naming the step that comes first
    run(&["mark", "x", &tip])
        .failure()
        .stderr(predicate::str::contains("milestone 2 is not pinned"));
    run(&["freeze", "x"])
        .failure()
        .stderr(predicate::str::contains("milestone 2 is still open"));
    run(&["pin", "x", &tip])
        .success()
        .stdout(predicate::str::contains(format!("  head    {tip}")));
    run(&["pin", "x"])
        .failure()
        .stderr(predicate::str::contains("milestone 2 is already pinned"));
    run(&["mark", "x", &tip]).success();
    commit_record(&root);
    run(&["show", "x"])
        .success()
        .stdout(predicate::str::contains("milestone 1"))
        .stdout(predicate::str::contains("milestone 2"))
        .stdout(predicate::str::contains(format!("  head    {tip}")))
        .stdout(predicate::str::contains(format!(
            "  review  {first}..{tip}"
        )));
    run(&["show", "x", "1"])
        .success()
        .stdout(predicate::str::contains("milestone 1"))
        .stdout(predicate::str::contains("milestone 2").not());
    run(&["show", "x", "9"])
        .failure()
        .stderr(predicate::str::contains("no milestone 9 is recorded"));
    bin()
        .args(["-c", &cfg, "--output", "json", "milestone", "show", "x", "2"])
        .assert()
        .success()
        .stdout(predicate::str::contains(format!(
            "\"epoch\": \"{first}..{frozen}\""
        )))
        .stdout(predicate::str::contains(format!("\"tip\": \"{tip}\"")));
    run(&["base", "x"]).success().stdout(format!("{tip}\n"));
}
