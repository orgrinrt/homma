//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A produced key is laid by `put` alone, into both places, and `check` compares it at the
//! project's local file against its value in the user settings.

mod support;

use std::path::{Path, PathBuf};

use support::seats::{put, run_git, seat, text};
use support::surface::{config, over, over_in, present, put_value};

/// The session's variables a `check` over the fixture is run with.
const SESSION: [(&str, &str); 2] = [("FIXTURE_REGION", "north"), ("FIXTURE_TOKEN", "x")];

/// The fixture with a produced row `threshold` committed, bound, written, and given 4321 by a `put`.
fn put_once() -> tempfile::TempDir {
    let d = present();
    put(
        d.path(),
        "registry/produced.toml",
        "[[surface_key]]\nid = \"threshold\"\nkey = [\"FIXTURE_THRESHOLD\"]\nform = \
         \"variable\"\nproduced = true\nmiss = \"report\"\n",
    );
    run_git(d.path(), &["add", "."]);
    run_git(d.path(), &["commit", "-q", "-m", "a produced row"]);
    let out = seat(d.path(), None, &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    let out = over(d.path(), &["write"]);
    assert!(out.status.success(), "{}", text(&out));
    let out = put_value(d.path(), "threshold", "4321");
    assert!(out.status.success(), "{}", text(&out));
    d
}

fn local(root: &Path) -> PathBuf {
    root.join(".claude/settings.local.json")
}

/// The lines of a `check` that name the produced key.
fn lines(root: &Path) -> Vec<String> {
    let said = text(&over_in(root, &["check"], &SESSION));
    said.lines()
        .filter(|l| l.contains("FIXTURE_THRESHOLD"))
        .map(str::to_string)
        .collect()
}

/// The local file with the produced key's value replaced by `to`, or taken out where none.
fn local_holding(root: &Path, to: Option<i64>) {
    let mut held: serde_json::Value =
        serde_json::from_slice(&std::fs::read(local(root)).unwrap()).unwrap();
    let env = held["env"].as_object_mut().unwrap();
    match to {
        Some(n) => env.insert("FIXTURE_THRESHOLD".to_string(), n.into()),
        None => env.remove("FIXTURE_THRESHOLD"),
    };
    std::fs::write(local(root), serde_json::to_vec_pretty(&held).unwrap()).unwrap();
}

#[test]
fn a_produced_key_after_a_put_is_compared_between_its_two_places() {
    let d = put_once();
    // Mutation: a check that compares the key against nothing, or against the row, names a line
    // here or none below.
    assert!(lines(d.path()).is_empty(), "{:?}", lines(d.path()));
    local_holding(d.path(), Some(1));
    let differs = lines(d.path());
    assert!(
        differs.len() == 1
            && differs[0].contains("project_settings")
            && differs[0].contains("differs"),
        "{differs:?}"
    );
    local_holding(d.path(), None);
    let missing = lines(d.path());
    assert!(
        missing.len() == 1
            && missing[0].contains("project_settings")
            && missing[0].contains("missing"),
        "{missing:?}"
    );
}

#[test]
fn a_write_after_a_put_leaves_a_produced_key_in_both_places_as_the_put_left_it() {
    let d = put_once();
    let places = [config(d.path()).join("settings.json"), local(d.path())];
    let before: Vec<Vec<u8>> = places.iter().map(|p| std::fs::read(p).unwrap()).collect();
    // Mutation: a write that lays or takes away the produced key changes a place here.
    let out = over(d.path(), &["write"]);
    assert!(out.status.success(), "{}", text(&out));
    let after: Vec<Vec<u8>> = places.iter().map(|p| std::fs::read(p).unwrap()).collect();
    assert_eq!(after, before);
    assert!(lines(d.path()).is_empty());
}
