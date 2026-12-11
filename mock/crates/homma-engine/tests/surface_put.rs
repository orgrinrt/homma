//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface put <id>`: the value of a `produced` row, read as JSON of
//! a value's type on standard input, written to both places the generator
//! reaches and kept by a later write; any other row and a guarded key
//! refused; the value never echoed.

mod support;

use std::path::Path;

use support::seats::{put as put_file, run_git, seat, text};
use support::surface::{config, over, present, user};

/// Two produced rows of the fixture, a variable and a setting.
const PRODUCED: &str = "[[surface_key]]\nid = \"threshold\"\nkey = [\"FIXTURE_THRESHOLD\"]\nform \
                        = \"variable\"\nproduced = true\nmiss = \"report\"\n\n[[surface_key]]\nid \
                        = \"exclusions\"\nkey = [\"ruleExclusions\"]\nform = \
                        \"setting\"\nproduced = true\nmiss = \"report\"\n";

/// The fixture written, with the produced rows beside its own, committed and
/// bound.
fn written() -> tempfile::TempDir {
    let d = present();
    put_file(d.path(), "registry/produced.toml", PRODUCED);
    run_git(d.path(), &["add", "."]);
    run_git(d.path(), &["commit", "-q", "-m", "produced rows"]);
    let out = seat(d.path(), None, &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    let out = over(d.path(), &["write"]);
    assert!(out.status.success(), "{}", text(&out));
    d
}

/// `homma surface put <id>` with `value` on standard input: its exit code
/// and everything it printed, which carries no sentinel.
fn put(root: &Path, id: &str, value: &str) -> (Option<i32>, String) {
    let out = support::surface::put_value(root, id, value);
    let said = text(&out);
    assert!(!said.contains("SENTINEL"), "{said}");
    assert!(!said.contains("4321"), "{said}");
    (out.status.code(), said)
}

/// The project's local settings, parsed.
fn local(root: &Path) -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(root.join(".claude/settings.local.json")).unwrap())
        .unwrap()
}

#[test]
fn a_produced_variable_is_written_to_both_places_and_kept_by_a_write() {
    let d = written();
    let (code, said) = put(d.path(), "threshold", "4321");
    assert_eq!(code, Some(0), "{said}");
    for held in [user(d.path()), local(d.path())] {
        assert_eq!(held["env"]["FIXTURE_THRESHOLD"], "4321", "{held}");
    }
    let out = over(d.path(), &["write"]);
    assert!(out.status.success(), "{}", text(&out));
    for held in [user(d.path()), local(d.path())] {
        assert_eq!(held["env"]["FIXTURE_THRESHOLD"], "4321", "{held}");
    }
    let out = support::surface::over_in(d.path(), &["check"], &[
        ("FIXTURE_REGION", "north"),
        ("FIXTURE_TOKEN", "x"),
    ]);
    let said = String::from_utf8(out.stdout).unwrap();
    assert!(
        !said.contains("threshold") && !said.contains("FIXTURE_THRESHOLD"),
        "{said}"
    );
}

// Mutation: a put that writes the local file before it asks git, or never asks, writes the value
// there, which fails the equality of the file; one that asks and writes anyway fails the exit. The
// user settings lie outside the tree and are written by a run of their own before the local file's,
// whose ask is the one that refuses here; whether a put by hand asks of the local file before that
// first run is not settled by the design, so they are not observed.
#[test]
fn a_put_refuses_a_path_git_does_not_ignore_and_writes_no_local_file() {
    let d = written();
    let before = local(d.path());
    put_file(
        d.path(),
        ".gitignore",
        "/.claude/agents/\n/.claude/hooks/\n/homma.local.toml\n",
    );
    run_git(d.path(), &["add", ".gitignore"]);
    run_git(d.path(), &[
        "commit",
        "-qm",
        "the local file no longer ignored",
    ]);
    let (code, said) = put(d.path(), "threshold", "4321");
    assert_ne!(code, Some(0), "{said}");
    assert!(
        said.contains(".claude/settings.local.json is not ignored in this tree"),
        "{said}"
    );
    assert_eq!(local(d.path()), before, "the local file was not written");
}

/// `file`, a settings file, with `key` set to `value` as a person sets it.
fn set_by_hand(file: &Path, key: &str, value: serde_json::Value) {
    let mut held: serde_json::Value =
        serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
    held[key] = value;
    std::fs::write(file, serde_json::to_string_pretty(&held).unwrap()).unwrap();
}

#[test]
fn a_produced_row_no_put_wrote_leaves_a_person_s_value_at_its_key_theirs_when_the_row_goes() {
    let d = written();
    let (code, said) = put(d.path(), "threshold", "4321");
    assert_eq!(code, Some(0), "{said}");
    let places = [
        config(d.path()).join("settings.json"),
        d.path().join(".claude/settings.local.json"),
    ];
    for file in &places {
        set_by_hand(file, "ruleExclusions", serde_json::json!(["own"]));
    }
    let out = over(d.path(), &["write"]);
    assert!(out.status.success(), "{}", text(&out));
    run_git(d.path(), &["rm", "-q", "registry/produced.toml"]);
    run_git(d.path(), &["commit", "-q", "-m", "the produced rows gone"]);
    let out = seat(d.path(), None, &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    let check = || {
        let out = support::surface::over_in(d.path(), &["check"], &[
            ("FIXTURE_REGION", "north"),
            ("FIXTURE_TOKEN", "x"),
        ]);
        assert_eq!(out.status.code(), Some(0), "{}", text(&out));
        let mut lines: Vec<String> = String::from_utf8(out.stdout)
            .unwrap()
            .lines()
            .map(str::to_string)
            .collect();
        lines.sort();
        lines
    };
    // The key a `put` set is homma's and stale; the person's is no key of
    // homma's, so it is never stale.
    assert_eq!(check(), [
        "FIXTURE_THRESHOLD project_settings stale",
        "FIXTURE_THRESHOLD user_settings stale",
    ]);
    let out = over(d.path(), &["write"]);
    assert!(out.status.success(), "{}", text(&out));
    for held in [user(d.path()), local(d.path())] {
        assert_eq!(held["env"].get("FIXTURE_THRESHOLD"), None, "{held}");
        assert_eq!(held["ruleExclusions"], serde_json::json!(["own"]), "{held}");
    }
    assert_eq!(check(), Vec::<String>::new());
}

#[test]
fn a_produced_setting_takes_text_and_items_and_neither_is_echoed() {
    let d = written();
    for (value, want) in [
        (
            "\"SENTINEL_produced\"",
            serde_json::json!("SENTINEL_produced"),
        ),
        (
            "[\"SENTINEL_a\", \"SENTINEL_b\"]",
            serde_json::json!(["SENTINEL_a", "SENTINEL_b"]),
        ),
    ] {
        let (code, said) = put(d.path(), "exclusions", value);
        assert_eq!(code, Some(0), "{said}");
        assert_eq!(user(d.path())["ruleExclusions"], want);
        assert_eq!(local(d.path())["ruleExclusions"], want);
    }
}

#[test]
fn a_row_that_is_not_produced_is_refused_and_nothing_is_written() {
    let d = written();
    let before = std::fs::read(config(d.path()).join("settings.json")).unwrap();
    let (code, said) = put(d.path(), "greeting", "\"SENTINEL_greeting\"");
    assert_eq!(code, Some(1), "{said}");
    assert!(said.contains("greeting"), "{said}");
    assert_eq!(
        std::fs::read(config(d.path()).join("settings.json")).unwrap(),
        before
    );
}

#[test]
fn a_value_that_does_not_parse_or_is_not_of_a_row_s_type_is_refused_unechoed() {
    let d = written();
    let before = std::fs::read(config(d.path()).join("settings.json")).unwrap();
    for (id, value) in [
        ("threshold", "SENTINEL{"),
        ("threshold", "true"),
        ("threshold", "[\"SENTINEL_item\"]"),
        ("exclusions", "{\"SENTINEL_key\": 1}"),
        ("exclusions", "4321.5"),
    ] {
        let (code, said) = put(d.path(), id, value);
        assert_eq!(code, Some(1), "{id} {value}: {said}");
        assert_eq!(
            std::fs::read(config(d.path()).join("settings.json")).unwrap(),
            before,
            "{id} {value}"
        );
    }
}

#[test]
fn a_produced_row_whose_key_is_guarded_is_refused_and_nothing_is_written() {
    let d = written();
    let before = std::fs::read(config(d.path()).join("settings.json")).unwrap();
    // A start refuses a guarded row, so the row reaches `put` only by a hand
    // edit of the binding record, read back through the read of a row.
    let record = support::seats::record_path(d.path());
    let mut text_of = std::fs::read_to_string(&record).unwrap();
    text_of.push_str(
        "\n[[keys]]\nid = \"loader\"\nfile = \"registry/guarded.toml\"\nline = 1\n\n[keys.fields]\nkey \
         = [\"hooks\", \"Produced\"]\nform = \"setting\"\nproduced = true\nmiss = \"report\"\n",
    );
    std::fs::write(&record, text_of).unwrap();
    let (code, said) = put(d.path(), "loader", "\"SENTINEL_hook\"");
    assert_eq!(code, Some(1), "{said}");
    assert!(said.contains("it lies under hooks"), "{said}");
    assert_eq!(
        std::fs::read(config(d.path()).join("settings.json")).unwrap(),
        before
    );
}

#[test]
fn put_writes_each_type_a_form_takes_and_refuses_every_other_unechoed() {
    let d = written();
    // A variable takes text or an integer, written as the text the host reads.
    for (value, want) in [("\"SENTINEL_text\"", "SENTINEL_text"), ("4321", "4321")] {
        let (code, said) = put(d.path(), "threshold", value);
        assert_eq!(code, Some(0), "{value}: {said}");
        for held in [user(d.path()), local(d.path())] {
            assert_eq!(held["env"]["FIXTURE_THRESHOLD"], want, "{value}: {held}");
        }
    }
    // A setting takes text, an integer, a flag or a list of text.
    for (value, want) in [
        ("\"SENTINEL_text\"", serde_json::json!("SENTINEL_text")),
        ("4321", serde_json::json!(4321)),
        ("true", serde_json::json!(true)),
        ("false", serde_json::json!(false)),
        ("[\"SENTINEL_a\"]", serde_json::json!(["SENTINEL_a"])),
    ] {
        let (code, said) = put(d.path(), "exclusions", value);
        assert_eq!(code, Some(0), "{value}: {said}");
        for held in [user(d.path()), local(d.path())] {
            assert_eq!(held["ruleExclusions"], want, "{value}: {held}");
        }
    }
    // Every other type is refused, the value not echoed and nothing written.
    let before = [
        std::fs::read(config(d.path()).join("settings.json")).unwrap(),
        std::fs::read(d.path().join(".claude/settings.local.json")).unwrap(),
    ];
    for (id, value) in [
        ("threshold", "true"),
        ("threshold", "[\"SENTINEL_item\"]"),
        ("threshold", "{\"SENTINEL_key\": \"SENTINEL_value\"}"),
        ("threshold", "4321.5"),
        ("threshold", "null"),
        ("exclusions", "{\"SENTINEL_key\": \"SENTINEL_value\"}"),
        ("exclusions", "4321.5"),
        ("exclusions", "null"),
        ("exclusions", "[\"SENTINEL_a\", 4321]"),
        ("exclusions", "[[\"SENTINEL_a\"]]"),
    ] {
        let (code, said) = put(d.path(), id, value);
        assert_eq!(code, Some(1), "{id} {value}: {said}");
        assert_eq!(said.lines().count(), 1, "{id} {value}: {said}");
        assert_eq!(
            [
                std::fs::read(config(d.path()).join("settings.json")).unwrap(),
                std::fs::read(d.path().join(".claude/settings.local.json")).unwrap(),
            ],
            before,
            "{id} {value}"
        );
    }
}

#[test]
fn show_of_an_id_prints_that_row_its_places_with_their_writers_and_its_miss_rule_alone() {
    let d = written();
    let out = over(d.path(), &["show", "threshold"]);
    assert!(out.status.success(), "{}", text(&out));
    let said = String::from_utf8(out.stdout).unwrap();
    let lines: Vec<&str> = said.lines().collect();
    assert_eq!(lines.len(), 4, "{said}");
    assert!(
        lines[0].starts_with("FIXTURE_THRESHOLD (registry/produced.toml:1): variable produced"),
        "{said}"
    );
    for (line, place) in lines[1 .. 3]
        .iter()
        .zip(["user_settings", "project_settings"])
    {
        assert!(line.contains(place), "{place} in {said}");
        assert!(line.contains("homma"), "{place}'s writer in {said}");
        assert!(line.contains("not seen read"), "{place} in {said}");
    }
    assert_eq!(lines[3], "miss report", "{said}");
    assert!(!said.contains("ruleExclusions"), "{said}");
    let out = over(d.path(), &["show", "threshold", "--format", "json"]);
    assert!(out.status.success(), "{}", text(&out));
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json.as_array().map(Vec::len), Some(4), "{json}");
    assert!(!json.to_string().contains("ruleExclusions"), "{json}");
}

#[test]
fn an_id_no_row_has_is_refused() {
    let d = written();
    let (code, said) = put(d.path(), "nothing_here", "1");
    assert_eq!(code, Some(1), "{said}");
}
