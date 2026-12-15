//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The digest of the binding record, read first by a verb answering from the
//! record: over unchanged files the verb prints no line; a changed
//! description changes the digest and prints no line; a changed value prints
//! the one line; a changed list file changes the digest.

mod support;

use std::path::Path;

use support::seats::{record, run_git, seat, text};
use support::surface::present;

/// The line a verb prints where the rows now compose the seat otherwise.
const OTHERWISE: &str = "compose this seat otherwise";

/// The digest the binding record of `root` holds.
fn digest(root: &Path) -> String {
    let r: toml::Table = record(root).unwrap().parse().unwrap();
    r["digest"].as_str().unwrap().to_string()
}

/// What `may-dispatch` printed over `root`.
fn answered(root: &Path) -> String {
    text(&seat(root, None, &["may-dispatch", "building"]))
}

/// `file` under `root` with `from` replaced by `to`, committed.
fn commit_edit(root: &Path, file: &str, from: &str, to: &str) {
    let path = root.join(file);
    let was = std::fs::read_to_string(&path).unwrap();
    assert!(was.contains(from), "{file} holds {from}");
    std::fs::write(&path, was.replace(from, to)).unwrap();
    run_git(root, &["commit", "-qam", "an edit"]);
}

/// A bind over `root` again, and the digest it recorded.
fn bound_again(root: &Path) -> String {
    let out = seat(root, None, &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    digest(root)
}

#[test]
fn over_unchanged_files_a_verb_prints_no_line() {
    let d = present();
    assert!(!answered(d.path()).contains(OTHERWISE));
}

#[test]
fn a_changed_description_changes_the_digest_and_prints_no_line() {
    let d = present();
    let before = digest(d.path());
    commit_edit(
        d.path(),
        "registry/classes.toml",
        "description = \"Builds.\"",
        "description = \"Builds things.\"",
    );
    assert!(!answered(d.path()).contains(OTHERWISE));
    assert_ne!(bound_again(d.path()), before);
}

#[test]
fn a_changed_value_prints_the_one_line() {
    let d = present();
    commit_edit(
        d.path(),
        "registry/values.toml",
        "text = \"plain\"",
        "text = \"terse\"",
    );
    assert_eq!(answered(d.path()).matches(OTHERWISE).count(), 1);
}

#[test]
fn a_changed_list_file_changes_the_digest() {
    let d = present();
    let before = digest(d.path());
    commit_edit(d.path(), "lists/base.json", "\"Grep\"", "\"Glob\"");
    assert_ne!(bound_again(d.path()), before);
}
