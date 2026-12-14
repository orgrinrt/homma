//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Every verb that answers from the binding record reads the digest first:
//! over unchanged files it prints nothing of it; where the rows now compose the
//! bound seat otherwise it prints the one line and still answers from the
//! record; a changed description changes the digest and prints no line.

mod support;

use std::path::Path;

use support::bin;
use support::seats::{put, run_git, seat, text};
use support::surface::{config, over, present, put_value, user};

/// The line a verb prints where the rows now compose the seat otherwise.
const OTHERWISE: &str = "compose this seat otherwise";

/// `file` under `root` with `from` replaced by `to`, committed.
fn commit_edit(root: &Path, file: &str, from: &str, to: &str) {
    let path = root.join(file);
    let was = std::fs::read_to_string(&path).unwrap();
    assert!(was.contains(from), "{file} holds {from}");
    std::fs::write(&path, was.replace(from, to)).unwrap();
    run_git(root, &["commit", "-qam", "an edit"]);
}

/// `homma rules render` over `root`, a card of every role committed beside the
/// rows.
fn rendered(root: &Path) -> String {
    let out = bin()
        .arg("--config")
        .arg(root.join("homma.toml"))
        .args(["rules", "render"])
        .env("CLAUDE_CONFIG_DIR", config(root))
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", text(&out));
    text(&out)
}

/// The fixture, a card committed beside it.
fn with_a_card() -> tempfile::TempDir {
    let d = present();
    put(
        d.path(),
        ".shared/rules/everyone.md.tmpl",
        "---\ntopics: [everyone]\nfires: \"when it fires\"\nkind: reflex\n---\n\n# everyone\n\nThe \
         card.\n",
    );
    put(
        d.path(),
        "registry/produced.toml",
        "[[surface_key]]\nid = \"made\"\nkey = [\"madeValue\"]\nform = \"setting\"\nproduced = \
         true\nmiss = \"report\"\n",
    );
    run_git(d.path(), &["add", ".shared", "registry/produced.toml"]);
    run_git(d.path(), &["commit", "-qm", "a card and a produced row"]);
    let out = seat(d.path(), None, &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    d
}

/// What `write`, `check`, `put` and `rules render` print over `root`, each
/// once.
fn answered(root: &Path) -> [String; 4] {
    let write = over(root, &["write"]);
    assert!(write.status.success(), "{}", text(&write));
    let put = put_value(root, "made", "\"made\"");
    assert!(put.status.success(), "{}", text(&put));
    [text(&write), text(&over(root, &["check"])), text(&put), rendered(root)]
}

#[test]
fn over_unchanged_files_no_verb_prints_the_line() {
    let d = with_a_card();
    for said in answered(d.path()) {
        assert!(!said.contains(OTHERWISE), "{said}");
    }
}

#[test]
fn a_changed_description_prints_no_line() {
    let d = with_a_card();
    commit_edit(
        d.path(),
        "registry/classes.toml",
        "description = \"Builds.\"",
        "description = \"Builds things.\"",
    );
    for said in answered(d.path()) {
        assert!(!said.contains(OTHERWISE), "{said}");
    }
}

#[test]
fn a_key_row_committed_after_the_start_changes_the_digest_and_not_the_seat_so_no_line() {
    let d = with_a_card();
    commit_edit(
        d.path(),
        "registry/tables.toml",
        "\"fixture-model\"",
        "\"later-model\"",
    );
    for said in answered(d.path()) {
        assert!(!said.contains(OTHERWISE), "{said}");
    }
}

#[test]
fn a_seat_the_rows_now_compose_otherwise_is_said_once_by_each_verb_and_the_record_answers() {
    let d = with_a_card();
    commit_edit(
        d.path(),
        "registry/values.toml",
        "text = \"plain\"",
        "text = \"terse\"",
    );
    for said in answered(d.path()) {
        assert_eq!(said.matches(OTHERWISE).count(), 1, "{said}");
    }
    assert_eq!(user(d.path())["voice"]["tone"], "plain");
}
