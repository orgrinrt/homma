//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface check` over the present fixture: every key the generator
//! writes, changed or taken out at each place alone, is named at that place
//! and nothing else is.

mod support;

use std::path::{Path, PathBuf};

use support::seats::text;
use support::surface::{config, over, over_in, present};

/// The session's environment of a start on the fixture's seat, so no place a
/// person writes misses.
const SESSION: [(&str, &str); 2] = [("FIXTURE_REGION", "north"), ("FIXTURE_TOKEN", "x")];

/// Every key the generator writes for the fixture's seat: the levels a line
/// shows, its path in a settings file, and whether its row takes it away.
const WRITTEN: [(&str, &[&str], bool); 12] = [
    ("fixtureModel", &["fixtureModel"], false),
    ("tidyAfterDays", &["tidyAfterDays"], false),
    ("signCommits", &["signCommits"], false),
    ("FIXTURE_MAX_OUTPUT", &["env", "FIXTURE_MAX_OUTPUT"], false),
    ("staleNote", &["staleNote"], true),
    ("view.pane", &["view", "pane"], false),
    ("FIXTURE_REGION", &["env", "FIXTURE_REGION"], false),
    ("greeting", &["greeting"], false),
    ("effort", &["effort"], false),
    ("voice.tone", &["voice", "tone"], false),
    ("FIXTURE_TURNS", &["env", "FIXTURE_TURNS"], false),
    ("shownTools", &["shownTools"], false),
];

/// The two places the generator writes, each its word and its file.
fn places(root: &Path) -> [(&'static str, PathBuf); 2] {
    [
        ("user_settings", config(root).join("settings.json")),
        ("project_settings", root.join(".claude/settings.local.json")),
    ]
}

/// The lines `check` printed in the fixture's session, its exit 0.
fn check(root: &Path, vars: &[(&str, &str)]) -> Vec<String> {
    let out = over_in(root, &["check"], vars);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    let said = String::from_utf8(out.stdout).unwrap();
    assert!(!said.contains("SENTINEL"), "{said}");
    said.lines().map(str::to_string).collect()
}

/// `file` with the key at `path` set to `value`, or taken out where it is
/// `None`.
fn changed(file: &Path, path: &[&str], value: Option<serde_json::Value>) {
    let mut v: serde_json::Value = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
    let (last, above) = path.split_last().unwrap();
    let mut at = &mut v;
    for k in above {
        at = &mut at[*k];
    }
    match value {
        Some(value) => at[*last] = value,
        None => {
            at.as_object_mut().unwrap().remove(*last);
        },
    }
    std::fs::write(file, serde_json::to_string_pretty(&v).unwrap()).unwrap();
}

fn written() -> tempfile::TempDir {
    let d = present();
    let out = over(d.path(), &["write"]);
    assert!(out.status.success(), "{}", text(&out));
    d
}

#[test]
fn a_seat_as_written_checks_with_no_line() {
    let d = written();
    assert_eq!(check(d.path(), &SESSION), Vec::<String>::new());
}

#[test]
fn each_key_changed_or_taken_out_at_each_place_is_named_there_and_nothing_else() {
    let d = written();
    for (place, file) in places(d.path()) {
        let bytes = std::fs::read(&file).unwrap();
        for (shown, path, absent) in WRITTEN {
            changed(&file, path, Some("SENTINEL_drift".into()));
            let lines = check(d.path(), &SESSION);
            assert_eq!(lines.len(), 1, "{shown} at {place}: {lines:?}");
            assert!(
                lines[0].starts_with(&format!("{shown} {place} differs")),
                "{shown} at {place}: {lines:?}"
            );
            std::fs::write(&file, &bytes).unwrap();
            if absent {
                continue;
            }
            changed(&file, path, None);
            let lines = check(d.path(), &SESSION);
            assert_eq!(lines.len(), 1, "{shown} at {place}: {lines:?}");
            assert!(
                lines[0].starts_with(&format!("{shown} {place} missing")),
                "{shown} at {place}: {lines:?}"
            );
            std::fs::write(&file, &bytes).unwrap();
        }
    }
}

#[test]
fn a_variable_of_the_session_differing_from_its_row_is_named_at_its_place() {
    let d = written();
    let lines = check(d.path(), &[
        ("FIXTURE_REGION", "SENTINEL_south"),
        ("FIXTURE_TOKEN", "x"),
    ]);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].starts_with("FIXTURE_REGION env_dialog differs"),
        "{lines:?}"
    );
}

#[test]
fn a_key_homma_set_that_no_row_gives_now_is_named_stale_at_its_place() {
    let d = written();
    let record = config(d.path()).join("homma/written.toml");
    let mut held: toml::Table = toml::from_str(&std::fs::read_to_string(&record).unwrap()).unwrap();
    held.get_mut("keys")
        .and_then(toml::Value::as_array_mut)
        .unwrap()
        .push(toml::Value::Array(vec!["oldKey".into()]));
    std::fs::write(&record, toml::to_string(&held).unwrap()).unwrap();
    changed(
        &config(d.path()).join("settings.json"),
        &["oldKey"],
        Some(1.into()),
    );
    let lines = check(d.path(), &SESSION);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].contains("user_settings") && lines[0].contains("stale"),
        "{lines:?}"
    );
}

#[test]
fn a_key_a_row_names_found_in_the_shared_project_file_is_named_there() {
    let d = written();
    std::fs::write(
        d.path().join(".claude/settings.json"),
        r#"{ "greeting": "SENTINEL_shared", "ownKey": 1 }"#,
    )
    .unwrap();
    let lines = check(d.path(), &SESSION);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].starts_with("greeting") && lines[0].contains("shared"),
        "{lines:?}"
    );
}
