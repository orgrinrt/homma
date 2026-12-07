//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface write` writes what the start checked: a hook row of the
//! user place reaches the user settings only as the bind read it, and a row of
//! the surface keys only as the checked-out head holds it.

mod support;

use std::path::Path;

use support::seats::{put, run_git, seat, text};
use support::surface::{over, present, user};

/// A hook row of the user place none of the fixture's rows give.
const LATE: &str = "\n[[agent.hooks.Stop]]\nplace = \"user\"\nrun = \"scripts/late\"\n";

/// Every command the user settings register.
fn commands(root: &Path) -> Vec<String> {
    let v = user(root);
    v["hooks"]
        .as_object()
        .into_iter()
        .flat_map(|events| events.values())
        .flat_map(|groups| groups.as_array().into_iter().flatten())
        .flat_map(|g| g["hooks"].as_array().into_iter().flatten())
        .filter_map(|h| h["command"].as_str().map(str::to_string))
        .collect()
}

/// Whether the user settings register a command running `script`.
fn registers(root: &Path, script: &str) -> bool {
    commands(root).iter().any(|c| c.contains(script))
}

/// The fixture bound and written once, its own rows registered.
fn written() -> tempfile::TempDir {
    let d = present();
    let out = over(d.path(), &["write"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(
        registers(d.path(), "scripts/greet"),
        "{:?}",
        commands(d.path())
    );
    assert!(!registers(d.path(), "scripts/late"));
    d
}

/// Append `extra` to the file at `rel`.
fn append(root: &Path, rel: &str, extra: &str) {
    let mut t = std::fs::read_to_string(root.join(rel)).unwrap_or_default();
    t.push_str(extra);
    put(root, rel, &t);
}

#[test]
fn a_user_hook_row_an_untracked_layer_gains_after_the_start_is_not_registered() {
    let d = written();
    append(d.path(), "homma.local.toml", LATE);
    let out = over(d.path(), &["write"]);
    assert!(!registers(d.path(), "scripts/late"), "{}", text(&out));
    assert!(
        registers(d.path(), "scripts/greet"),
        "{:?}",
        commands(d.path())
    );
}

#[test]
fn a_user_hook_row_the_manifest_gains_uncommitted_is_not_registered() {
    let d = written();
    append(d.path(), "homma.toml", LATE);
    let out = over(d.path(), &["write"]);
    assert!(!registers(d.path(), "scripts/late"), "{}", text(&out));
    assert!(
        registers(d.path(), "scripts/greet"),
        "{:?}",
        commands(d.path())
    );
}

#[test]
fn a_user_hook_row_committed_after_the_start_is_registered_only_after_a_new_start() {
    let d = written();
    append(d.path(), "homma.toml", LATE);
    run_git(d.path(), &["commit", "-q", "-am", "a late row"]);
    let out = over(d.path(), &["write"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(
        !registers(d.path(), "scripts/late"),
        "{:?}",
        commands(d.path())
    );
    let out = seat(d.path(), None, &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    let out = over(d.path(), &["write"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(
        registers(d.path(), "scripts/late"),
        "{:?}",
        commands(d.path())
    );
    assert!(
        registers(d.path(), "scripts/greet"),
        "{:?}",
        commands(d.path())
    );
}

/// A produced row none of the fixture's rows give.
const LATE_PRODUCED: &str = "\n[[surface_key]]\nid = \"late\"\nkey = [\"lateProduced\"]\nform = \"setting\"\nproduced = \
     true\nmiss = \"report\"\n";

/// `put` of the produced row `late` refuses, and neither place gains its key.
fn late_not_put(root: &Path) {
    let out = support::surface::put_value(root, "late", "\"later\"");
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(user(root).get("lateProduced").is_none(), "{}", user(root));
    let local = std::fs::read(root.join(".claude/settings.local.json")).unwrap_or_default();
    assert!(
        !String::from_utf8_lossy(&local).contains("lateProduced"),
        "{}",
        String::from_utf8_lossy(&local)
    );
}

#[test]
fn a_produced_row_an_untracked_file_gains_after_the_start_is_not_put() {
    let d = written();
    put(d.path(), "registry/late.toml", LATE_PRODUCED);
    late_not_put(d.path());
}

#[test]
fn a_produced_row_a_row_file_gains_uncommitted_is_not_put() {
    let d = written();
    append(d.path(), "registry/tables.toml", LATE_PRODUCED);
    late_not_put(d.path());
}

#[test]
fn a_produced_row_committed_after_the_start_is_refused_and_a_new_start_lets_it_be_put() {
    let d = written();
    let before = std::fs::read(support::surface::config(d.path()).join("settings.json")).unwrap();
    append(d.path(), "registry/tables.toml", LATE_PRODUCED);
    run_git(d.path(), &["commit", "-q", "-am", "a late produced row"]);
    late_not_put(d.path());
    assert_eq!(
        std::fs::read(support::surface::config(d.path()).join("settings.json")).unwrap(),
        before,
        "nothing is written"
    );
    let out = seat(d.path(), None, &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    let out = support::surface::put_value(d.path(), "late", "\"later\"");
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(user(d.path())["lateProduced"], "later");
}

#[test]
fn a_key_row_edited_and_not_committed_after_the_start_is_not_written() {
    let d = written();
    assert_eq!(user(d.path())["fixtureModel"], "fixture-model");
    let rel = "registry/tables.toml";
    let edited = std::fs::read_to_string(d.path().join(rel))
        .unwrap()
        .replace("\"fixture-model\"", "\"edited-model\"");
    put(d.path(), rel, &edited);
    let out = over(d.path(), &["write"]);
    assert_eq!(
        user(d.path())["fixtureModel"],
        "fixture-model",
        "{}",
        text(&out)
    );
}
