//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Where the rows came from: a start composes from the checked-out head only,
//! and a layer of the manifest git does not track carries no guarded table.

use std::fs;
use std::path::Path;
use std::process::Command;

use homma_org::seats::{self, Content, Status};

use super::{CLASSES, SEATS, put};

fn git(root: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap()
}

const MANIFEST: &str = "[workspace]\nname = \"w\"\n";

/// A content repository with the rows and the manifest committed.
fn committed() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "registry/classes.toml", CLASSES);
    put(d.path(), "registry/seats.toml", SEATS);
    put(d.path(), "homma.toml", MANIFEST);
    git(d.path(), &["init", "-q"]);
    git(d.path(), &["add", "."]);
    git(d.path(), &[
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@example.invalid",
        "commit",
        "-q",
        "-m",
        "rows",
    ]);
    d
}

/// The head check's lines over the repository at `root` as it stands.
fn refused(root: &Path) -> Vec<String> {
    let layers = vec![(
        "homma.toml".to_string(),
        fs::read_to_string(root.join("homma.toml")).unwrap_or_default(),
    )];
    let content = Content::new(root, layers);
    let rows = seats::load(&content).unwrap_or_default();
    let status = Status::parse(&git(root, &[
        "status",
        "--porcelain=v1",
        "-z",
        "--untracked-files=all",
    ]));
    seats::head_check(&content, &rows, &status, &[])
        .iter()
        .map(|r| r.line().to_string())
        .collect()
}

fn one_naming(lines: &[String], file: &str, word: &str) {
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].contains(&format!("`{file}`")) && lines[0].contains(word),
        "{lines:?}"
    );
}

#[test]
fn a_clean_tree_binds() {
    let d = committed();
    assert_eq!(refused(d.path()), Vec::<String>::new());
}

#[test]
fn a_row_file_modified_in_the_working_tree_is_refused_by_name() {
    let d = committed();
    put(
        d.path(),
        "registry/seats.toml",
        &SEATS.replace("primary", "first"),
    );
    one_naming(&refused(d.path()), "registry/seats.toml", "modified");
}

#[test]
fn a_row_file_staged_is_refused_by_name() {
    let d = committed();
    put(
        d.path(),
        "registry/seats.toml",
        &SEATS.replace("primary", "first"),
    );
    git(d.path(), &["add", "registry/seats.toml"]);
    one_naming(&refused(d.path()), "registry/seats.toml", "staged");
}

#[test]
fn a_row_file_removed_is_refused_by_name() {
    let d = committed();
    fs::remove_file(d.path().join("registry/classes.toml")).unwrap();
    let lines = refused(d.path());
    assert!(
        lines
            .iter()
            .any(|l| l.contains("`registry/classes.toml`") && l.contains("removed")),
        "{lines:?}"
    );
}

#[test]
fn a_new_file_under_the_registry_that_the_head_does_not_hold_is_refused_by_name() {
    let d = committed();
    put(
        d.path(),
        "registry/more/extra.toml",
        "[[seat_class]]\nid = \"extra\"\ndescription = \"New.\"\n",
    );
    one_naming(&refused(d.path()), "registry/more/extra.toml", "new");
}

#[test]
fn a_tracked_layer_of_the_manifest_differing_from_the_head_is_refused_by_name() {
    let d = committed();
    put(
        d.path(),
        "homma.toml",
        &format!("{MANIFEST}\n[session]\nrole = \"coordinator\"\n"),
    );
    one_naming(&refused(d.path()), "homma.toml", "modified");
}

#[test]
fn a_file_outside_the_registry_and_the_manifest_is_no_concern_of_the_head_check() {
    let d = committed();
    put(d.path(), "notes/draft.md", "a draft");
    put(d.path(), "README.md", "changed");
    assert_eq!(refused(d.path()), Vec::<String>::new());
}
