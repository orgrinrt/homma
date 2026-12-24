//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The bound `[release] body_max_bytes` names, handed by the engine to the plan and to the run,
//! through the binary, off the network.

mod support;

use std::path::Path;

use predicates::prelude::*;
use support::{bin, committed_crate, git_in, minimal_config_toml};

/// A manifest whose `[release]` table bounds a body at `bound` bytes.
fn manifest(dir: &Path, bound: u64) -> std::path::PathBuf {
    let cfg = dir.join("homma.toml");
    std::fs::write(
        &cfg,
        format!(
            "{}\n[release]\nbody_max_bytes = {bound}\n",
            minimal_config_toml()
        ),
    )
    .unwrap();
    cfg
}

/// `n` commits of their own files on the repo at `repo`, so a release's block is long.
fn more_commits(repo: &Path, n: usize) {
    for i in 0 .. n {
        std::fs::write(repo.join(format!("g{i}.rs")), "// x\n").unwrap();
        git_in(repo, &["add", "."]);
        git_in(repo, &["commit", "-qm", &format!("fix: change number {i}")]);
    }
}

#[test]
fn the_plan_verb_plans_with_the_bound_of_the_release_table() {
    // Mutation: the plan made with the table's default bound, which cuts nothing of this block.
    let dir = tempfile::tempdir().unwrap();
    let cfg = manifest(dir.path(), 300);
    committed_crate(dir.path(), "x");
    more_commits(&dir.path().join("x"), 12);
    bin()
        .args(["-c", cfg.to_str().unwrap(), "release", "plan", "x", "--level", "patch"])
        .assert()
        .success()
        .stdout(predicate::str::contains("is cut at"))
        .stdout(predicate::str::contains("of 300 bytes"));
}

#[test]
fn the_run_verb_hands_the_bound_of_the_release_table_to_the_release() {
    // Mutation: the default bound put into the release's setup in place of the table's, which
    // plans the dry run over a bound that holds the block's heading and its closing line.
    use homma_api::{GateRun, Step, StepOutcome, Verdict};
    let dir = tempfile::tempdir().unwrap();
    let cfg = manifest(dir.path(), 20);
    committed_crate(dir.path(), "x");
    let repo = dir.path().join("x");
    // nothing of this crate is published, so no registry is asked
    std::fs::write(
        repo.join("Cargo.toml"),
        "[package]\nname = \"x\"\nversion = \"0.1.0\"\npublish = false\n",
    )
    .unwrap();
    git_in(&repo, &[
        "commit",
        "-qam",
        "chore: keep it off the registries",
    ]);
    // an origin git reaches where the repository's url names the forge the manifest configures
    let bare = dir.path().join("origin.git");
    git_in(dir.path(), &[
        "init",
        "-q",
        "--bare",
        bare.to_str().unwrap(),
    ]);
    git_in(&repo, &[
        "config",
        &format!("url.{}.insteadOf", bare.display()),
        "https://github.com/woodland/x.git",
    ]);
    git_in(&repo, &["branch", "-M", "main"]);
    git_in(&repo, &["branch", "dev"]);
    git_in(&repo, &["switch", "-q", "dev"]);
    more_commits(&repo, 3);
    git_in(&repo, &["push", "-q", "origin", "main", "dev"]);
    let tip = homma_core::testing::git_command()
        .args(["-C", repo.to_str().unwrap(), "rev-parse", "dev"])
        .output()
        .unwrap();
    let tip = String::from_utf8(tip.stdout).unwrap().trim().to_string();
    let mut step = StepOutcome::skipped(Step::Tests);
    step.skipped = false;
    step.passed = true;
    let run = GateRun {
        repo:    "x".into(),
        sha:     tip,
        ran_at:  "2026-09-02T22:00:00Z".into(),
        verdict: Verdict::Green,
        steps:   vec![step],
    };
    homma_store::Store::open(dir.path().join(".data/homma"))
        .append(&GateRun::kind(), &run.to_record())
        .unwrap();
    bin()
        .args([
            "-c",
            cfg.to_str().unwrap(),
            "release",
            "run",
            "x",
            "--level",
            "patch",
            "--dry-run",
        ])
        .assert()
        .failure()
        .stdout(predicate::str::contains(
            "`[release] body_max_bytes` is 20 bytes",
        ));
}
