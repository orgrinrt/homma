//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The rows `[release.commit_texts]` declares, handed by the engine to the check and to the run,
//! through the binary, off the network.

mod support;

use std::path::{Path, PathBuf};

use predicates::prelude::*;
use support::{bin, committed_crate, git, git_in, minimal_config_toml};

/// A manifest whose `[release.commit_texts]` table is `table`.
fn manifest(dir: &Path, table: &str) -> PathBuf {
    let cfg = dir.join("homma.toml");
    std::fs::write(&cfg, format!("{}\n{table}", minimal_config_toml())).unwrap();
    cfg
}

/// The repo `x`, released at `v0.1.0` and publishing nowhere, with one commit past the tag whose
/// body holds `body`, everything on an origin git reaches; and that commit's id.
fn released_and_one_more(dir: &Path, body: &str) -> String {
    committed_crate(dir, "x");
    let repo = dir.join("x");
    std::fs::write(
        repo.join("Cargo.toml"),
        "[package]\nname = \"x\"\nversion = \"0.1.0\"\npublish = false\n",
    )
    .unwrap();
    // under the tag, so a check that reads past the slice is refused by it too
    git_in(&repo, &[
        "commit",
        "-qam",
        "chore: publish nowhere, says a badger",
    ]);
    let bare = dir.join("origin.git");
    git_in(dir, &["init", "-q", "--bare", bare.to_str().unwrap()]);
    git_in(&repo, &[
        "config",
        &format!("url.{}.insteadOf", bare.display()),
        "https://github.com/woodland/x.git",
    ]);
    git_in(&repo, &["config", "tag.gpgsign", "false"]);
    git_in(&repo, &["tag", "-a", "v0.1.0", "-m", "v0.1.0"]);
    git_in(&repo, &["switch", "-qc", "dev"]);
    std::fs::write(repo.join("more.rs"), "// x\n").unwrap();
    git_in(&repo, &["add", "."]);
    git_in(&repo, &["commit", "-qm", "fix: more", "-m", body]);
    git_in(&repo, &[
        "push",
        "-q",
        "origin",
        "main",
        "dev",
        "refs/tags/v0.1.0",
    ]);
    let out = git()
        .args(["-C", repo.to_str().unwrap(), "rev-parse", "dev"])
        .output()
        .unwrap();
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

const ROW: &str = "[[release.commit_texts.rows]]\nrefuses = \"badger\"\nwhy = \"names the sett\"\n";

#[test]
fn a_commit_a_declared_row_refuses_blocks_the_check_and_is_named_without_its_text() {
    // Mutation: the verb hands the check no rows, or the finding quotes the message.
    let dir = tempfile::tempdir().unwrap();
    let cfg = manifest(dir.path(), ROW);
    let sha = released_and_one_more(dir.path(), "seen by the badger");
    bin()
        .args(["-c", cfg.to_str().unwrap(), "release", "check", "x"])
        .assert()
        .failure()
        .stdout(predicate::str::is_match("(?m)^error +hist\\.text ").unwrap())
        .stdout(predicate::str::contains(format!(
            "`{}`: names the sett",
            &sha[.. 8]
        )))
        .stdout(predicate::str::contains("badger").not());
}

#[test]
fn a_commit_ruled_to_stay_is_a_warning_and_the_check_passes() {
    // Mutation: a kept commit blocks as any other, or is left unsaid.
    let dir = tempfile::tempdir().unwrap();
    let sha = released_and_one_more(dir.path(), "seen by the badger");
    let cfg = manifest(
        dir.path(),
        &format!("[release.commit_texts]\nkept = [\"{sha}\"]\n{ROW}"),
    );
    bin()
        .args(["-c", cfg.to_str().unwrap(), "release", "check", "x"])
        .assert()
        .success()
        .stdout(predicate::str::is_match("(?m)^warn +hist\\.text .*names the sett").unwrap());
}

#[test]
fn a_run_refuses_what_the_check_refuses() {
    // Mutation: the run's setup is handed the default and not the table's rows.
    let dir = tempfile::tempdir().unwrap();
    let cfg = manifest(dir.path(), ROW);
    released_and_one_more(dir.path(), "seen by the badger");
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
        .stdout(predicate::str::contains("hist.text"));
}
