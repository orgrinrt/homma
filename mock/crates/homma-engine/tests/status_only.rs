//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma status --only`, through the binary: what is read, what the document carries of it, and
//! what is not there.

mod support;

use support::{bin, committed_crate, minimal_config_toml};

/// The populations, by the document's keys.
const POPULATIONS: [&str; 7] =
    ["forges", "repos", "injected", "agent", "configs", "worktrees", "stray_targets"];

/// A workspace with the one repository `x`, and an injected tool that leaves the file `ran` behind.
fn workspace() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let inject = "[[status.inject]]\ntool = \"tools/leaves\"\n";
    std::fs::write(
        dir.path().join("homma.toml"),
        format!("content_repo = \"c\"\n{}\n{inject}", minimal_config_toml()),
    )
    .unwrap();
    std::fs::create_dir_all(dir.path().join("tools")).unwrap();
    homma_fixture::script(
        &dir.path().join("tools/leaves"),
        "#!/bin/sh\necho here > ran\necho said\n",
        0o755,
    );
    committed_crate(dir.path(), "x");
    dir
}

/// What `homma status` with `only` named wrote, in the format `output`.
fn status(dir: &tempfile::TempDir, output: &str, only: &[&str]) -> std::process::Output {
    let mut call = bin();
    call.arg("--dir").arg(dir.path());
    call.args(["--output", output, "status"]);
    for name in only {
        call.args(["--only", name]);
    }
    call.output().unwrap()
}

/// The document of [`status`].
fn document(dir: &tempfile::TempDir, only: &[&str]) -> serde_json::Value {
    let out = status(dir, "json", only);
    assert!(out.status.success(), "{only:?}: {out:?}");
    serde_json::from_slice(&out.stdout).unwrap()
}

/// The populations `doc` has a key for.
fn carried(doc: &serde_json::Value) -> Vec<&'static str> {
    POPULATIONS
        .into_iter()
        .filter(|key| doc.get(key).is_some())
        .collect()
}

// Mutation that fails it: a population not asked for carried empty, which reads as one with nothing
// in it, or a name that selects another population than the key it is.
#[test]
fn each_name_gives_the_document_its_own_key_and_no_other_and_none_gives_all() {
    let dir = workspace();
    for name in POPULATIONS {
        let doc = document(&dir, &[name]);
        assert_eq!(carried(&doc), [name]);
        // The workspace and what the clone is for are in every answer.
        assert_eq!(doc["workspace"]["name"], "test-ws");
        assert!(doc["workspace"]["path"].is_string(), "{doc}");
        assert!(doc.get("instance").is_some(), "{doc}");
    }
    assert_eq!(carried(&document(&dir, &["worktrees", "repos"])), [
        "repos",
        "worktrees"
    ]);
    assert_eq!(carried(&document(&dir, &[])), POPULATIONS);
}

// Mutation that fails it: the injected tools run before the selection is asked.
#[test]
fn a_status_of_the_repositories_gives_their_branches_and_runs_no_injected_tool() {
    let dir = workspace();
    let ran = dir.path().join("ran");
    let doc = document(&dir, &["repos"]);
    assert!(!ran.exists(), "the injected tool ran");
    let whole = document(&dir, &[]);
    assert_eq!(doc["repos"], whole["repos"]);
    assert_eq!(doc["repos"][0]["name"], "x");
    assert_eq!(doc["repos"][0]["working_branch"], "dev");
    assert_eq!(doc["repos"][0]["public_branch"], "main");
    // The control: the tool does run where its population is asked for.
    std::fs::remove_file(&ran).unwrap();
    document(&dir, &["injected"]);
    assert!(ran.exists());
}

// Mutation that fails it: the repositories or the forges printed only under `--full`, which answers a
// call that names them with nothing.
#[test]
fn a_person_is_printed_the_population_they_name_and_nothing_of_the_rest() {
    let dir = workspace();
    let print = |only: &[&str]| {
        let out = status(&dir, "human", only);
        assert!(out.status.success(), "{only:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    let named = print(&["repos"]);
    assert!(named.contains("workspace: test-ws"), "{named}");
    assert!(named.contains("repos:\n  x -> "), "{named}");
    assert!(!named.contains("said"), "{named}");
    assert!(!named.contains("forges:"), "{named}");
    let forges = print(&["forges"]);
    assert!(forges.contains("forges:\n  github "), "{forges}");
    assert!(!forges.contains("repos:"), "{forges}");
    // The control: the plain status leaves the repositories to `--full`, and prints what was said.
    let plain = print(&[]);
    assert!(!plain.contains("repos:"), "{plain}");
    assert!(plain.contains("said"), "{plain}");
}

// Mutation that fails it: a word that names none taken for no selection, which reads everything.
#[test]
fn a_word_that_names_no_population_is_refused_naming_them() {
    let dir = workspace();
    let out = status(&dir, "json", &["repositories"]);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    let err = String::from_utf8(out.stderr).unwrap();
    assert_eq!(err.lines().count(), 1, "{err}");
    for name in POPULATIONS {
        assert!(err.contains(&format!("`{name}`")), "{name}: {err}");
    }
}
