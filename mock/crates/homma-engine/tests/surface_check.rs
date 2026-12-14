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
    held.get_mut("settings")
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
    assert!(
        lines[0].starts_with("oldKey "),
        "a stale key whose row is gone is named by the levels the record holds: {lines:?}"
    );
}

#[test]
fn a_variable_whose_row_is_gone_is_named_stale_by_its_levels_its_one_name() {
    let d = written();
    support::surface::edit(
        d.path(),
        "registry/tables.toml",
        "[[surface_key]]\nid = \"output\"\nkey = [\"FIXTURE_MAX_OUTPUT\"]\nform = \
         \"variable\"\nnumber = 8000\n",
        "",
    );
    support::seats::run_git(d.path(), &["commit", "-qam", "a variable row gone"]);
    let out = support::seats::seat(d.path(), None, &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    let mut lines = check(d.path(), &SESSION);
    lines.sort();
    assert_eq!(lines, [
        "FIXTURE_MAX_OUTPUT project_settings stale",
        "FIXTURE_MAX_OUTPUT user_settings stale",
    ]);
}

#[test]
fn a_key_a_class_taken_off_gave_is_named_stale_by_its_row_or_its_guarded_entry() {
    let d = written();
    let classes = d.path().join("registry/classes.toml");
    let rows = std::fs::read_to_string(&classes).unwrap().replace(
        "classes = [\"building\", \"reading\"]",
        "classes = [\"reading\"]",
    );
    std::fs::write(&classes, rows).unwrap();
    support::seats::run_git(d.path(), &["commit", "-qam", "reading only"]);
    let out = support::seats::seat(d.path(), None, &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    let mut lines = check(d.path(), &SESSION);
    lines.sort();
    let mut want: Vec<String> = ["effort", "voice.tone", "FIXTURE_TURNS", "shownTools"]
        .iter()
        .flat_map(|k| [format!("{k} project_settings stale"), format!("{k} user_settings stale")])
        .chain([
            "enabledPlugins user_settings stale".to_string(),
            // The lines the class gave are still held until the next write.
            "permissions user_settings differs".to_string(),
        ])
        .collect();
    want.sort();
    assert_eq!(lines, want);
}

#[test]
fn a_guarded_key_of_a_list_changed_or_taken_out_is_named_by_its_entry() {
    let d = written();
    let file = config(d.path()).join("settings.json");
    let bytes = std::fs::read(&file).unwrap();
    for (path, value, want) in [
        (
            &["permissions", "allow"][..],
            Some(serde_json::json!(["Read", "Bash(curl:*)"])),
            "permissions user_settings differs",
        ),
        (
            &["enabledMcpjsonServers"][..],
            None,
            "enabledMcpjsonServers user_settings missing",
        ),
        (
            &["enabledPlugins", "old-tools@fixture-market"][..],
            Some(true.into()),
            "enabledPlugins user_settings differs",
        ),
    ] {
        changed(&file, path, value);
        assert_eq!(check(d.path(), &SESSION), [want], "{path:?}");
        std::fs::write(&file, &bytes).unwrap();
    }
}

#[test]
fn the_permission_lines_are_compared_as_sets() {
    let d = written();
    let file = config(d.path()).join("settings.json");
    let mut v: serde_json::Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    v["permissions"]["allow"].as_array_mut().unwrap().reverse();
    std::fs::write(&file, serde_json::to_string_pretty(&v).unwrap()).unwrap();
    assert_eq!(check(d.path(), &SESSION), Vec::<String>::new());
}

#[test]
fn a_hook_registration_of_homma_s_taken_out_or_added_is_named_by_its_entry() {
    let d = written();
    let file = config(d.path()).join("settings.json");
    let bytes = std::fs::read(&file).unwrap();
    changed(&file, &["hooks", "SessionStart"], None);
    assert_eq!(check(d.path(), &SESSION), ["hooks user_settings missing"]);
    std::fs::write(&file, &bytes).unwrap();
    // A registration the write record does not hold is a person's, its
    // command under the workspace root or not, and no drift.
    let under = d.path().join("scripts/extra").display().to_string();
    changed(
        &file,
        &["hooks", "Stop"],
        Some(serde_json::json!([{ "hooks": [{ "type": "command", "command": under }] }])),
    );
    assert_eq!(check(d.path(), &SESSION), Vec::<String>::new());
    // One the record holds and no row gives is homma's, and differs.
    let record = config(d.path()).join("homma/written.toml");
    let mut held = std::fs::read_to_string(&record).unwrap();
    held.push_str(&format!(
        "\n[[registrations]]\nevent = \"Stop\"\ncommand = \"{under}\"\n"
    ));
    std::fs::write(&record, held).unwrap();
    assert_eq!(check(d.path(), &SESSION), ["hooks user_settings differs"]);
    std::fs::write(&file, &bytes).unwrap();
    changed(
        &file,
        &["hooks", "Stop"],
        Some(
            serde_json::json!([{ "hooks": [{ "type": "command", "command": "/elsewhere/own" }] }]),
        ),
    );
    assert_eq!(check(d.path(), &SESSION), Vec::<String>::new());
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

/// `check` in a session holding `vars`: its exit code and its lines, no line
/// carrying a sentinel.
fn missed(root: &Path, vars: &[(&str, &str)], args: &[&str]) -> (Option<i32>, String) {
    let mut all = vec!["check"];
    all.extend(args);
    let out = over_in(root, &all, vars);
    let said = text(&out);
    assert!(!said.contains("SENTINEL"), "{said}");
    (out.status.code(), String::from_utf8(out.stdout).unwrap())
}

#[test]
fn a_reported_miss_prints_its_line_and_passes() {
    let d = written();
    let (code, said) = missed(d.path(), &[("FIXTURE_TOKEN", "SENTINEL_secret")], &[]);
    assert_eq!(code, Some(0), "{said}");
    assert_eq!(said.lines().collect::<Vec<_>>(), [
        "FIXTURE_REGION env_dialog missing"
    ]);
}

#[test]
fn a_stopping_miss_stops_the_start_with_one_line_naming_what_and_where() {
    let d = written();
    let (code, said) = missed(d.path(), &[("FIXTURE_REGION", "north")], &[]);
    assert_eq!(code, Some(2), "{said}");
    assert_eq!(said.lines().collect::<Vec<_>>(), [
        "set FIXTURE_TOKEN in env_dialog"
    ]);
}

#[test]
fn a_drift_of_a_stop_row_in_the_session_stops_the_check_with_exit_2_and_one_line() {
    // Mutation: a drift that never stops, so the exit is 0 where the variable differs.
    let d = written();
    support::seats::put(
        d.path(),
        "registry/zone.toml",
        "[[surface_key]]\nid = \"zone\"\nkey = [\"FIXTURE_ZONE\"]\nform = \"variable\"\ntext = \
         \"inner\"\nby_hand = [\"env_dialog\"]\nmiss = \"stop\"\n",
    );
    support::seats::run_git(d.path(), &["add", "."]);
    support::seats::run_git(d.path(), &["commit", "-q", "-m", "a row that stops"]);
    let out = support::seats::seat(d.path(), None, &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    let out = over(d.path(), &["write"]);
    assert!(out.status.success(), "{}", text(&out));
    let session = |zone: &'static str| {
        [("FIXTURE_REGION", "north"), ("FIXTURE_TOKEN", "x"), ("FIXTURE_ZONE", zone)]
    };
    assert_eq!(check(d.path(), &session("inner")), Vec::<String>::new());
    let (code, said) = missed(d.path(), &session("outer"), &[]);
    assert_eq!(code, Some(2), "{said}");
    assert_eq!(said.lines().collect::<Vec<_>>(), [
        "FIXTURE_ZONE env_dialog differs"
    ]);
    let (code, said) = missed(d.path(), &session("outer"), &["--format", "json"]);
    assert_eq!(code, Some(2), "{said}");
    let lines: serde_json::Value = serde_json::from_str(&said).unwrap();
    let line = lines.as_array().unwrap();
    assert_eq!(line.len(), 1, "{said}");
    let words = line[0].to_string();
    assert!(
        words.contains("FIXTURE_ZONE") && words.contains("env_dialog") && words.contains("differs"),
        "the key, the place and the word are carried: {words}"
    );
}

#[test]
fn a_secret_is_checked_by_its_name_alone_and_never_printed() {
    let d = written();
    for value in ["SENTINEL_secret", ""] {
        let (code, said) = missed(
            d.path(),
            &[("FIXTURE_REGION", "north"), ("FIXTURE_TOKEN", value)],
            &["--format", "json"],
        );
        assert_eq!(code, Some(0), "{said}");
        assert_eq!(said.trim(), "[]");
    }
}

#[test]
fn every_miss_keeps_its_id_over_two_runs() {
    let d = written();
    let first = missed(d.path(), &[], &["--format", "json"]);
    let second = missed(d.path(), &[], &["--format", "json"]);
    assert_eq!(first.0, Some(2), "{}", first.1);
    assert_eq!(first, second);
    let lines: serde_json::Value = serde_json::from_str(&first.1).unwrap();
    let lines = lines.as_array().unwrap();
    assert_eq!(lines.len(), 2, "{lines:?}");
    for key in ["FIXTURE_REGION", "FIXTURE_TOKEN"] {
        assert_eq!(
            lines.iter().filter(|l| l.to_string().contains(key)).count(),
            1,
            "{key} once in {lines:?}"
        );
    }
}

#[test]
fn a_produced_row_no_put_wrote_is_a_miss() {
    let d = written();
    support::seats::put(
        d.path(),
        "registry/produced.toml",
        "[[surface_key]]\nid = \"threshold\"\nkey = [\"FIXTURE_THRESHOLD\"]\nform = \
         \"variable\"\nproduced = true\nmiss = \"report\"\n",
    );
    support::seats::run_git(d.path(), &["add", "."]);
    support::seats::run_git(d.path(), &["commit", "-q", "-m", "a produced row"]);
    let out = support::seats::seat(d.path(), None, &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    let (code, said) = missed(d.path(), &SESSION, &[]);
    assert_eq!(code, Some(0), "{said}");
    assert_eq!(said.lines().collect::<Vec<_>>(), [
        "FIXTURE_THRESHOLD produced missing"
    ]);
}
