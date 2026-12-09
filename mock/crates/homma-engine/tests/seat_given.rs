//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma seat given` prints what a seat is given through the printer: each key by its levels,
//! its value where it is a number or a flag and a word where it is not, and the classes that gave
//! it or the word `row`, never a value of text.

mod support;

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use support::seats::{put, run_git, seat, text};
use support::surface::{PRESENT, over, user};

/// The value of every text row and list item of the fixture, none of which a line may carry.
const VALUES: [&str; 12] = [
    "fixture-model",
    "deep",
    "plain",
    "hello",
    "split",
    "north",
    "Bash(rm:*)",
    "Bash(make:*)",
    "notes",
    "scripts/watch",
    "scripts/greet",
    "it's here",
];

/// The fixture committed, with no seat bound.
fn unbound() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    for (rel, body) in PRESENT {
        put(d.path(), rel, body);
    }
    run_git(d.path(), &["init", "-q"]);
    run_git(d.path(), &["add", "."]);
    run_git(d.path(), &["commit", "-q", "-m", "rows"]);
    d
}

/// `homma seat given <args>` over `root`, in the format given.
fn given(root: &Path, output: &str, args: &[&str]) -> std::process::Output {
    support::bin()
        .arg("--config")
        .arg(root.join("homma.toml"))
        .args(["--output", output, "seat", "given"])
        .args(args)
        .env_remove(support::seats::VAR)
        .output()
        .unwrap()
}

fn said(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn the_bound_seat_is_printed_by_levels_and_words_and_no_value_of_text() {
    let d = support::surface::present();
    let out = given(d.path(), "human", &[]);
    assert!(out.status.success(), "{}", text(&out));
    let said = said(&out);
    // Mutation: a line that carries the text of a value fails on the fixture's values below.
    for value in VALUES {
        assert!(!said.contains(value), "{value} is printed: {said}");
    }
    let lines: Vec<&str> = said.lines().collect();
    let user = lines.iter().position(|l| *l == "user_settings").unwrap();
    let project = lines.iter().position(|l| *l == "project_settings").unwrap();
    // Mutation: the places printed in the other order.
    assert!(user < project, "the user settings first: {said}");
    for want in [
        "tidyAfterDays 30 row",
        "signCommits false row",
        "staleNote absent row",
        "fixtureModel text row",
        "FIXTURE_TURNS text given by `building`",
        "FIXTURE_MAX_OUTPUT text row",
        "effort text given by `building`",
        "permissions allowed 4",
        "permissions denied 2",
        "registrations on SessionStart 1",
        "registrations on PreToolUse 1",
    ] {
        assert!(
            lines[user .. project].contains(&want),
            "{want} is among the user settings' lines: {said}"
        );
    }
    // Mutation: a hook registration printed at the project's local settings too.
    assert!(
        !lines[project ..]
            .iter()
            .any(|l| l.starts_with("registrations")),
        "the registrations are the user settings' alone: {said}"
    );
}

#[test]
fn a_seat_named_is_given_what_the_bound_seat_is_given() {
    let d = support::surface::present();
    let bound = said(&given(d.path(), "human", &[]));
    // Mutation: a composed seat laid by a layout or a guard of its own gives other lines.
    for id in ["builder_seat", "builder"] {
        let out = given(d.path(), "human", &[id]);
        assert!(out.status.success(), "{}", text(&out));
        assert_eq!(said(&out), bound, "the seat {id}");
    }
}

#[test]
fn a_seat_named_is_composed_where_no_seat_is_bound_and_nothing_is_written() {
    let d = unbound();
    let before = run_git(d.path(), &["status", "--porcelain", "--ignored"]);
    let out = given(d.path(), "human", &["builder_seat"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(
        said(&out).contains("tidyAfterDays 30 row"),
        "{}",
        said(&out)
    );
    // Mutation: a verb that writes the record or a place leaves the tree otherwise.
    let after = run_git(d.path(), &["status", "--porcelain", "--ignored"]);
    assert_eq!(after, before);
}

#[test]
fn a_session_with_no_binding_prints_the_one_line_that_none_is_bound() {
    let d = unbound();
    let out = given(d.path(), "human", &[]);
    // Mutation: a verb answering from the rows at the head prints the seat.
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(said(&out), "no seat is bound, so nothing is given\n");
}

#[test]
fn an_id_no_row_answers_is_refused_naming_the_seats_and_the_roles() {
    let d = support::surface::present();
    let out = given(d.path(), "human", &["no_such_seat"]);
    // Mutation: an unknown id read as the bound seat prints it and exits 0.
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    let said = said(&out);
    assert!(
        said.contains("builder_seat") && said.contains("builder"),
        "{said}"
    );
    assert!(!said.contains("no_such_seat"), "{said}");
}

#[test]
fn the_json_form_carries_the_same_lines_and_no_value_of_text() {
    let d = support::surface::present();
    let human = said(&given(d.path(), "human", &[]));
    let out = given(d.path(), "json", &[]);
    assert!(out.status.success(), "{}", text(&out));
    let said = said(&out);
    // Mutation: a JSON part that serialises a value or a registration's command.
    for value in VALUES {
        assert!(!said.contains(value), "{value} is in the json: {said}");
    }
    let lines: serde_json::Value = serde_json::from_str(&said).unwrap();
    assert_eq!(
        lines.as_array().unwrap().len(),
        human.lines().count(),
        "one entry a printed line"
    );
}

/// What the bound seat's `write` put in the user settings, edited by `edit` and kept as a file
/// under the root, where `--against` reads it.
fn written(d: &tempfile::TempDir, edit: impl FnOnce(&mut Value)) -> PathBuf {
    let out = over(d.path(), &["write"]);
    assert!(out.status.success(), "{}", text(&out));
    let mut file = user(d.path());
    edit(&mut file);
    let path = d.path().join("against.json");
    std::fs::write(&path, serde_json::to_string_pretty(&file).unwrap()).unwrap();
    path
}

/// `homma seat given <args> --against <file>` over `root`.
fn against(root: &Path, file: &Path, args: &[&str]) -> std::process::Output {
    let file = file.to_str().unwrap();
    given(root, "human", &[args, &["--against", file]].concat())
}

/// The fixture with one row of a produced value added, the role bound.
fn with_produced() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    for (rel, body) in PRESENT {
        let row = "\n[[surface_key]]\nid = \"mark\"\nkey = [\"producedMark\"]\nform = \"setting\"\nproduced = true\n";
        let body = if *rel == "registry/tables.toml" {
            format!("{body}{row}")
        } else {
            body.to_string()
        };
        put(d.path(), rel, &body);
    }
    run_git(d.path(), &["init", "-q"]);
    run_git(d.path(), &["add", "."]);
    run_git(d.path(), &["commit", "-q", "-m", "rows"]);
    let out = seat(d.path(), None, &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    d
}

#[test]
fn a_file_equal_to_the_seat_prints_nothing_and_exits_0() {
    let d = with_produced();
    let file = written(&d, |f| f["producedMark"] = json!(1));
    // Mutation: the settings laid are the project's local settings' and not the user's, and differ
    // from the file.
    let ids: [&[&str]; 3] = [&[], &["builder_seat"], &["builder"]];
    for id in ids {
        let out = against(d.path(), &file, id);
        assert!(out.status.success(), "{id:?}: {}", text(&out));
        assert_eq!(text(&out), "", "{id:?}");
    }
}

#[test]
fn each_differing_path_is_printed_with_its_word_and_no_value() {
    let d = support::surface::present();
    let file = written(&d, |f| {
        f["fixtureModel"] = json!("SENTINEL_model");
        f.as_object_mut().unwrap().remove("signCommits");
        f["staleNote"] = json!("SENTINEL_note");
        f["permissions"]["allow"] = json!(["Read", "Edit", "Grep", "SENTINEL_line"]);
    });
    let out = against(d.path(), &file, &[]);
    // Mutation: a verb that exits 0 where a path differs.
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    // Mutation: the words of a difference swapped, or a value printed beside its path.
    assert_eq!(
        said(&out),
        "fixtureModel differs\npermissions allowed 1 1\nsignCommits missing\nstaleNote extra\n"
    );
    assert!(!text(&out).contains("SENTINEL"), "{}", text(&out));
}

#[test]
fn a_set_is_compared_by_its_items_and_any_other_array_by_position() {
    let d = support::surface::present();
    let file = written(&d, |f| {
        f["permissions"]["allow"] = json!(["Read", "Grep", "Edit", "Bash(make:*)"]);
        f["permissions"]["deny"] = json!(["Write(/etc/**)", "Bash(rm:*)"]);
        f["shownTools"] = json!(["edit", "read"]);
    });
    let out = against(d.path(), &file, &[]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    // Mutation: a set compared by position counts the reordered permission lines too; an array
    // compared as a set counts nothing for the reordered `shownTools`.
    assert_eq!(said(&out), "2 paths of the seat that no line can name\n");
}

#[test]
fn a_produced_key_is_compared_only_for_being_there() {
    let d = with_produced();
    let lacks = written(&d, |_| {});
    let out = against(d.path(), &lacks, &[]);
    // Mutation: a produced key left out of the comparison reports nothing where the file lacks it.
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert_eq!(said(&out), "producedMark missing\n");
    let holds = written(&d, |f| f["producedMark"] = json!("SENTINEL_anything"));
    let out = against(d.path(), &holds, &[]);
    // Mutation: a produced key compared by value reports the file's value as extra.
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(text(&out), "");
}

#[test]
fn a_path_no_line_can_name_is_counted_and_never_cut_to_a_key_above_it() {
    let d = with_produced();
    let file = written(&d, |f| {
        f["producedMark"] = json!(1);
        f["voice"]["pitch"] = json!("SENTINEL_pitch");
        f["view"]["zoom"] = json!(2);
        f["unknownKey"] = json!(true);
        f["shownTools"] = json!(["read", "edit", "SENTINEL_tool"]);
    });
    let out = against(d.path(), &file, &[]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    // Mutation: a path with its place in an array dropped, so the row above it names it, prints
    // `shownTools extra` and counts one path fewer.
    assert_eq!(said(&out), "4 paths only the file holds\n");
    assert!(!text(&out).contains("SENTINEL"), "{}", text(&out));
}

#[test]
fn a_file_outside_the_root_and_the_config_directory_is_refused_and_one_not_there_too() {
    let d = support::surface::present();
    let elsewhere = tempfile::tempdir().unwrap();
    let file = elsewhere.path().join("settings.json");
    std::fs::write(&file, "{}").unwrap();
    let out = against(d.path(), &file, &[]);
    // Mutation: a read that is not contained prints the difference of an empty file.
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(
        said(&out)
            .contains("lies under neither the workspace root nor the host's config directory"),
        "{}",
        text(&out)
    );
    let out = against(d.path(), &d.path().join("none.json"), &[]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(said(&out).contains("is not a file"), "{}", text(&out));
}
