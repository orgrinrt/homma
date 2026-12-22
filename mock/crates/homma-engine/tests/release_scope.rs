//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Which clones each release verb finds, through the built binary: one named outside the clone's scope is
//! found by every verb that names a repository, and the run that names none passes over the scope alone.
//!
//! The clones are bare `.git` directories, so each verb stops at the clone it found and changes nothing.

use assert_cmd::Command;

fn said(dir: &std::path::Path, args: &[&str]) -> String {
    let out = Command::cargo_bin("homma-engine")
        .expect("binary built")
        .arg("--dir")
        .arg(dir)
        .arg("release")
        .args(args)
        .output()
        .expect("the binary runs");
    String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr)
}

/// Two clones, `inside` and `outside`, and a local file whose scope is `inside`.
fn workspace() -> tempfile::TempDir {
    let ws = tempfile::tempdir().unwrap();
    homma_core::testing::two_clones_and_a_scope_of_one(ws.path());
    ws
}

#[test]
fn a_verb_that_names_a_repository_finds_one_outside_the_scope() {
    let ws = workspace();
    for args in [
        &["check", "outside"][..],
        &["plan", "outside", "--level", "patch"],
        &["run", "outside", "--level", "patch", "--dry-run"],
        &["gate", "outside"],
        &["badges", "outside"],
        &["versions", "outside"],
        &["versions", "plan", "outside"],
        &["versions", "tag", "outside"],
        &["versions", "retag", "outside"],
    ] {
        let text = said(ws.path(), args);
        assert!(!text.contains("no repository named"), "{args:?}: {text}");
    }
    // THE CONTROL: a name no clone has is refused by that sentence.
    let text = said(ws.path(), &["check", "nowhere"]);
    assert!(text.contains("no repository named `nowhere`"), "{text}");
}

#[test]
fn the_run_that_names_no_repository_passes_over_the_scope_alone() {
    let ws = workspace();
    let text = said(ws.path(), &["run", "--level", "patch", "--dry-run"]);
    assert!(text.contains("inside: "), "{text}");
    assert!(!text.contains("outside"), "{text}");
}
