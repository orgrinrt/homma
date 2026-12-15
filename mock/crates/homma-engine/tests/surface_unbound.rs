//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A session with no binding: `homma surface write` and `put` are refused
//! before any row is read and leave both places and both records as they
//! were, and `check` names only what depends on the rows alone.

mod support;

use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use support::seats::{put, record_path, run_git, seat, text};
use support::surface::{config, over, over_in, present, put_value, user};

/// The two places the generator writes and the records beside them.
fn places_and_records(root: &Path) -> [PathBuf; 4] {
    [
        config(root).join("settings.json"),
        root.join(".claude/settings.local.json"),
        config(root).join("homma/written.toml"),
        root.join(".git/homma/written.toml"),
    ]
}

/// The bytes and the inode of each place and record, none where it is not
/// there.
fn held(root: &Path) -> Vec<Option<(Vec<u8>, u64)>> {
    places_and_records(root)
        .iter()
        .map(|p| {
            std::fs::read(p)
                .ok()
                .map(|b| (b, std::fs::metadata(p).unwrap().ino()))
        })
        .collect()
}

/// Keys of nobody's added to the settings file `file`, made where it is not
/// there.
fn add_nobody_s(file: &Path) {
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let mut held: serde_json::Value = std::fs::read(file).ok().map_or_else(
        || serde_json::json!({}),
        |b| serde_json::from_slice(&b).unwrap(),
    );
    held["nobodysKey"] = serde_json::json!(1);
    held["nobodys"] = serde_json::json!({ "nested": ["kept"] });
    std::fs::write(file, serde_json::to_string_pretty(&held).unwrap()).unwrap();
}

/// The fixture with its binding record removed: a session no start bound.
fn unbound(d: &tempfile::TempDir) {
    std::fs::remove_file(record_path(d.path())).unwrap();
}

/// Exit 0 and exactly one line, that no seat is bound and nothing is written.
fn refused_unbound(out: &std::process::Output) {
    assert_eq!(out.status.code(), Some(0), "{}", text(out));
    let said = text(out);
    assert_eq!(said.lines().count(), 1, "{said}");
    for w in ["no seat is bound", "nothing is written", "homma seat bind"] {
        assert!(said.contains(w), "`{w}` in {said}");
    }
}

#[test]
fn a_write_with_no_binding_over_a_bound_seat_s_places_leaves_both_places_and_both_records() {
    let d = present();
    let out = over(d.path(), &["write"]);
    assert!(out.status.success(), "the bound write: {}", text(&out));
    let user = user(d.path());
    for lines in ["allow", "deny"] {
        assert!(
            user["permissions"][lines]
                .as_array()
                .is_some_and(|l| !l.is_empty()),
            "the seat's {lines} lines are written: {user}"
        );
    }
    assert!(
        user["hooks"].as_object().is_some_and(|h| !h.is_empty()),
        "the seat's user hook registrations are written: {user}"
    );
    for file in &places_and_records(d.path())[.. 2] {
        add_nobody_s(file);
    }
    unbound(&d);
    let before = held(d.path());
    assert!(
        before.iter().all(Option::is_some),
        "both places and both records"
    );
    let out = over(d.path(), &["write"]);
    refused_unbound(&out);
    assert_eq!(held(d.path()), before, "the same bytes and the same inodes");
    let home = std::fs::read_to_string(config(d.path()).join("homma/written.toml")).unwrap();
    assert!(
        home.contains(&d.path().display().to_string()) && home.contains("builder_seat"),
        "the home's record names the clone and the seat of the earlier write: {home}"
    );
}

#[test]
fn a_first_write_with_no_record_and_no_binding_writes_nothing_and_makes_no_record() {
    let d = present();
    unbound(&d);
    for file in &places_and_records(d.path())[.. 2] {
        add_nobody_s(file);
    }
    let before = held(d.path());
    let out = over(d.path(), &["write"]);
    refused_unbound(&out);
    assert_eq!(held(d.path()), before);
    assert!(
        before[2].is_none() && before[3].is_none(),
        "no record is made"
    );
}

/// A produced row of a variable and one of a setting.
const PRODUCED: &str = "[[surface_key]]\nid = \"threshold\"\nkey = [\"FIXTURE_THRESHOLD\"]\nform \
                        = \"variable\"\nproduced = true\nmiss = \"report\"\n\n[[surface_key]]\nid \
                        = \"exclusions\"\nkey = [\"ruleExclusions\"]\nform = \
                        \"setting\"\nproduced = true\nmiss = \"report\"\n";

/// The fixture with [`PRODUCED`] committed.
fn with_produced() -> tempfile::TempDir {
    let d = present();
    put(d.path(), "registry/produced.toml", PRODUCED);
    run_git(d.path(), &["add", "."]);
    run_git(d.path(), &["commit", "-qm", "produced rows"]);
    d
}

#[test]
fn a_put_with_no_binding_writes_nothing_and_says_so() {
    let d = with_produced();
    unbound(&d);
    for file in &places_and_records(d.path())[.. 2] {
        add_nobody_s(file);
    }
    let before = held(d.path());
    refused_unbound(&put_value(d.path(), "threshold", "40"));
    refused_unbound(&put_value(d.path(), "exclusions", "[\"a\"]"));
    assert_eq!(held(d.path()), before, "nothing is written");
}

/// A session holding every variable the fixture's by-hand rows name.
const EVERY_VARIABLE: [(&str, &str); 2] = [("FIXTURE_REGION", "north"), ("FIXTURE_TOKEN", "t")];

/// `check` in a session holding `vars`: its exit code and the lines of its
/// standard output, none carrying a sentinel.
fn checked(root: &Path, vars: &[(&str, &str)]) -> (Option<i32>, Vec<String>) {
    let out = over_in(root, &["check"], vars);
    let said = text(&out);
    assert!(!said.contains("SENTINEL"), "{said}");
    let lines = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect();
    (out.status.code(), lines)
}

#[test]
fn check_with_no_binding_after_a_bound_write_names_only_what_the_rows_alone_give() {
    let d = with_produced();
    let out = seat(d.path(), None, &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    let out = over(d.path(), &["write"]);
    assert!(out.status.success(), "the bound write: {}", text(&out));
    for file in &places_and_records(d.path())[.. 2] {
        let mut held: serde_json::Value =
            serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
        held["greeting"] = serde_json::json!("SENTINEL_drift");
        held["permissions"]["allow"] = serde_json::json!(["Edit"]);
        std::fs::write(file, serde_json::to_string_pretty(&held).unwrap()).unwrap();
    }
    unbound(&d);
    let (code, lines) = checked(d.path(), &EVERY_VARIABLE);
    assert_eq!(code, Some(0), "{lines:?}");
    assert!(
        lines.is_empty(),
        "no drift of a seat, no stale key and no produced miss: {lines:?}"
    );
    let (code, lines) = checked(d.path(), &EVERY_VARIABLE[1 ..]);
    assert_eq!(code, Some(0), "{lines:?}");
    assert_eq!(lines, ["FIXTURE_REGION env_dialog missing"]);
    let (code, lines) = checked(d.path(), &EVERY_VARIABLE[.. 1]);
    assert_eq!(code, Some(2), "{lines:?}");
    assert_eq!(lines, ["set FIXTURE_TOKEN in env_dialog"]);
}

#[test]
fn check_with_no_binding_still_names_a_row_s_key_in_the_shared_project_file() {
    let d = with_produced();
    unbound(&d);
    let (code, lines) = checked(d.path(), &EVERY_VARIABLE);
    assert_eq!(code, Some(0), "{lines:?}");
    assert!(lines.is_empty(), "{lines:?}");
    put(
        d.path(),
        ".claude/settings.json",
        r#"{ "greeting": "SENTINEL_shared", "ownKey": 1 }"#,
    );
    let (code, lines) = checked(d.path(), &EVERY_VARIABLE);
    assert_eq!(code, Some(0), "{lines:?}");
    assert_eq!(lines, [
        "greeting is found in the shared project settings differs"
    ]);
}

/// `homma agent regen` over the fixture, its manifest's own rows only.
fn regen(root: &Path) -> std::process::Output {
    support::bin()
        .arg("--config")
        .arg(root.join("homma.toml"))
        .args(["agent", "regen", "--skip-cargo-mock", "--skip-configs", "--skip-surfaces"])
        .env("CLAUDE_CONFIG_DIR", config(root))
        .output()
        .unwrap()
}

/// Whether the project's local settings register the wrapper of a hook row
/// of the project place on `PreToolUse`.
fn registers_the_project_row(root: &Path) -> bool {
    let local: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join(".claude/settings.local.json")).unwrap())
            .unwrap();
    local["hooks"]["PreToolUse"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|g| g["hooks"].as_array().into_iter().flatten())
        .any(|h| {
            h["command"]
                .as_str()
                .is_some_and(|c| c.contains(".claude/hooks/_declared--PreToolUse--"))
        })
}

#[test]
fn a_regen_with_no_binding_writes_its_registrations_and_leaves_the_local_record() {
    let d = present();
    let manifest = d.path().join("homma.toml");
    let mut text_of = std::fs::read_to_string(&manifest).unwrap();
    text_of.push_str(
        "\n[[agent.hooks.PreToolUse]]\nplace = \"project\"\nmatcher = \"Edit\"\nrun = \
         \"scripts/guard\"\n",
    );
    std::fs::write(&manifest, text_of).unwrap();
    put(d.path(), "scripts/guard", "#!/bin/sh\nexit 0\n");
    std::fs::set_permissions(
        d.path().join("scripts/guard"),
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .unwrap();
    run_git(d.path(), &["add", "."]);
    run_git(d.path(), &["commit", "-qm", "a project row"]);
    let local_record = d.path().join(".git/homma/written.toml");

    unbound(&d);
    let out = regen(d.path());
    assert!(out.status.success(), "{}", text(&out));
    assert!(
        registers_the_project_row(d.path()),
        "no record and no binding"
    );
    assert!(!local_record.exists(), "the regen makes no record");

    let out = seat(d.path(), None, &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    let out = over(d.path(), &["write"]);
    assert!(out.status.success(), "the bound write: {}", text(&out));
    unbound(&d);
    let record = std::fs::read(&local_record).unwrap();
    let out = regen(d.path());
    assert!(out.status.success(), "{}", text(&out));
    assert!(
        registers_the_project_row(d.path()),
        "over a bound seat's write"
    );
    assert_eq!(
        std::fs::read(&local_record).unwrap(),
        record,
        "the record of the local settings, byte for byte"
    );
}

/// Each case a session with no binding passes over unread: a row file
/// differing from the head, a guarded row, and a row file that does not parse.
const PASSED_OVER: [(&str, &str); 3] = [
    ("registry/overlay.toml", ""),
    (
        "registry/guarded.toml",
        "[[surface_key]]\nid = \"granted\"\nkey = [\"permissions\", \"allow\"]\nform = \
         \"setting\"\nitems = [\"Bash\"]\n",
    ),
    ("registry/broken.toml", "[[surface_key]\nid = \"broken\n"),
];

#[test]
fn with_no_binding_rows_off_the_head_guarded_or_unparsed_are_passed_over_unread() {
    for (file, text_of) in PASSED_OVER {
        let d = present();
        if text_of.is_empty() {
            support::surface::edit(d.path(), file, "north", "south");
        } else {
            put(d.path(), file, text_of);
            run_git(d.path(), &["add", file]);
            run_git(d.path(), &["commit", "-qm", file]);
        }
        unbound(&d);
        let before = held(d.path());
        refused_unbound(&over(d.path(), &["write"]));
        refused_unbound(&put_value(d.path(), "region", "\"south\""));
        assert_eq!(held(d.path()), before, "{file}");
    }
}
