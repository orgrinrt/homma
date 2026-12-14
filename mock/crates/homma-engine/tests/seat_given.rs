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
use support::surface::{PRESENT, edit, given, over, user};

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
    put(d.path(), ".gitignore", support::seats::IGNORED);
    run_git(d.path(), &["init", "-q"]);
    run_git(d.path(), &["add", "."]);
    run_git(d.path(), &["commit", "-q", "-m", "rows"]);
    d
}

fn said(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn the_bound_seat_is_printed_by_levels_and_words_and_no_value_of_text() {
    let d = support::surface::present();
    let out = given(d.path(), "text", &[]);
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
fn a_guarded_list_is_counted_by_the_side_it_was_on_and_never_by_the_name_of_its_key() {
    let d = unbound();
    edit(
        d.path(),
        "homma.toml",
        "[surface]\n",
        "[surface]\nguarded = [[\"fixtureGuarded\"]]\n",
    );
    edit(
        d.path(),
        "lists/building.json",
        "\"enabledPlugins\"",
        "\"fixtureGuarded\": {\"deny\": [\"one\", \"two\"], \"note\": [\"three\"]},\n  \
         \"enabledPlugins\"",
    );
    run_git(d.path(), &["commit", "-qam", "a guarded key named deny"]);
    let out = given(d.path(), "text", &["builder_seat"]);
    assert!(out.status.success(), "{}", text(&out));
    let said = said(&out);
    let lines: Vec<&str> = said.lines().collect();
    // Mutation: counts read off the name a key ends on take the two items of a key named `deny`,
    // which the seat allows, for denied ones, and print `fixtureGuarded denied 2`.
    assert!(lines.contains(&"fixtureGuarded allowed 2"), "{said}");
    assert!(lines.contains(&"fixtureGuarded allowed 1"), "{said}");
    assert!(
        !lines.iter().any(|l| l.starts_with("fixtureGuarded denied")),
        "{said}"
    );
    // Mutation: the switches counted by the shape of the flags alone, or the two sides of the
    // permission lines counted from their items, print other counts than the sides give.
    assert!(
        lines.contains(&"enabledPlugins allowed 1 denied 1"),
        "{said}"
    );
    assert!(lines.contains(&"permissions allowed 4"), "{said}");
    assert!(lines.contains(&"permissions denied 2"), "{said}");
}

#[test]
fn a_seat_named_is_given_what_the_bound_seat_is_given() {
    let d = support::surface::present();
    let bound = said(&given(d.path(), "text", &[]));
    // Mutation: a composed seat laid by a layout or a guard of its own gives other lines.
    for id in ["builder_seat", "builder"] {
        let out = given(d.path(), "text", &[id]);
        assert!(out.status.success(), "{}", text(&out));
        assert_eq!(said(&out), bound, "the seat {id}");
    }
}

#[test]
fn a_seat_named_is_composed_where_no_seat_is_bound_and_nothing_is_written() {
    let d = unbound();
    let before = run_git(d.path(), &["status", "--porcelain", "--ignored"]);
    let out = given(d.path(), "text", &["builder_seat"]);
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
    let out = given(d.path(), "text", &[]);
    // Mutation: a verb answering from the rows at the head prints the seat.
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(said(&out), "no seat is bound, so nothing is given\n");
}

#[test]
fn an_id_no_row_answers_is_refused_naming_the_seats_and_the_roles() {
    let d = support::surface::present();
    let out = given(d.path(), "text", &["no_such_seat"]);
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
    let human = said(&given(d.path(), "text", &[]));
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

#[test]
fn the_print_is_set_by_the_format_flag_of_the_verb_and_by_no_other_flag() {
    let d = support::surface::present();
    let out = support::bin()
        .arg("--config")
        .arg(d.path().join("homma.toml"))
        .args(["--output", "json", "seat", "given"])
        .env_remove(support::seats::VAR)
        .env("CLAUDE_CONFIG_DIR", support::surface::config(d.path()))
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", text(&out));
    // Mutation: a print that follows the global `--output` is one JSON array, and parses as one.
    assert!(
        serde_json::from_slice::<Value>(&out.stdout).is_err(),
        "{}",
        said(&out)
    );
    assert_eq!(said(&out), said(&given(d.path(), "text", &[])));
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
    given(root, "text", &[args, &["--against", file]].concat())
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
    put(d.path(), ".gitignore", support::seats::IGNORED);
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
        "fixtureModel differs\npermissions allowed 1 only the seat holds 1 only the file \
         holds\nsignCommits missing\nstaleNote extra\n"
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
    // compared as a set counts nothing for the reordered `shownTools`, whose two places that differ
    // are counted under its levels.
    assert_eq!(said(&out), "shownTools 2 paths below\n");
}

#[test]
fn a_bound_seat_is_compared_by_the_kinds_its_record_holds_and_no_row_added_at_the_head_since() {
    let d = support::surface::present();
    let file = written(&d, |_| {});
    let before = against(d.path(), &file, &[]);
    assert!(before.status.success(), "{}", text(&before));
    // A produced row added at the head after the start.
    let row = "\n[[surface_key]]\nid = \"mark\"\nkey = [\"producedMark\"]\nform = \"setting\"\nproduced = true\n";
    let tables = d.path().join("registry/tables.toml");
    let was = std::fs::read_to_string(&tables).unwrap();
    std::fs::write(&tables, format!("{was}{row}")).unwrap();
    run_git(d.path(), &[
        "commit",
        "-qam",
        "a produced row after the start",
    ]);
    let out = against(d.path(), &file, &[]);
    // Mutation: the kinds taken from the rows at the head ask for the produced key the seat was
    // never given and print `producedMark missing`, and exit 1.
    assert!(out.status.success(), "{}", text(&out));
    assert!(!text(&out).contains("producedMark"), "{}", text(&out));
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
    // `shownTools extra` and counts one path fewer; a path no read names counted under a key above
    // it, which no key names, or printed.
    assert_eq!(
        said(&out),
        "shownTools 1 paths below\n3 paths that no read of keys names\n"
    );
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

/// A list file of the vendor's keys kept under the root, its text `body`.
fn list_file(d: &tempfile::TempDir, body: &str) -> PathBuf {
    let path = d.path().join("vendor.txt");
    std::fs::write(&path, body).unwrap();
    path
}

/// `homma seat given --against <file> --list <list>` over `root`.
fn against_listed(root: &Path, file: &Path, list: &Path) -> std::process::Output {
    let (file, list) = (file.to_str().unwrap(), list.to_str().unwrap());
    given(root, "text", &["--against", file, "--list", list])
}

#[test]
fn a_key_of_the_list_names_a_path_and_a_path_with_a_dot_in_a_level_is_counted() {
    let d = with_produced();
    let file = written(&d, |f| {
        f["producedMark"] = json!(1);
        f["listedKey"] = json!(true);
        f["dotted.key"] = json!(true);
        f["unlisted"] = json!(true);
    });
    // Without the list no read names any of the three, and they are counted in one line.
    let out = against(d.path(), &file, &[]);
    assert_eq!(
        said(&out),
        "3 paths that no read of keys names\n",
        "{}",
        text(&out)
    );
    // Mutation: a path with a dot in a level named by the key of the list that joins to it, which
    // prints `dotted.key extra`, or a key of the list left unread, which counts all three.
    let list = list_file(&d, "# 2.1.0\nlistedKey\ndotted.key\n");
    let out = against_listed(d.path(), &file, &list);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert_eq!(
        said(&out),
        "listedKey extra\n2 paths that no read of keys names\n"
    );
}

#[test]
fn a_list_with_no_version_line_is_refused_naming_the_file_and_one_outside_the_roots_too() {
    let d = with_produced();
    let file = written(&d, |f| f["producedMark"] = json!(1));
    let list = list_file(&d, "listedKey\n");
    let out = against_listed(d.path(), &file, &list);
    // Mutation: the first line read as a key, which reads the list and prints nothing.
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(said(&out).contains("vendor.txt"), "{}", text(&out));
    assert!(
        said(&out).contains("names no host version"),
        "{}",
        text(&out)
    );
    let elsewhere = tempfile::tempdir().unwrap();
    let outside = elsewhere.path().join("vendor.txt");
    std::fs::write(&outside, "# 2.1.0\nlistedKey\n").unwrap();
    let out = against_listed(d.path(), &file, &outside);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(
        said(&out).contains("lies under neither the workspace root nor the host's config"),
        "{}",
        text(&out)
    );
}

#[test]
fn a_registration_that_differs_is_printed_by_its_event_where_a_hook_row_is_on_it() {
    let d = support::surface::present();
    let file = written(&d, |f| {
        f["hooks"]["SessionStart"][0]["SENTINEL_field"] = json!(1);
        f["hooks"]["Stop"] =
            json!([{ "hooks": [{ "type": "command", "command": "SENTINEL_stop" }] }]);
    });
    let out = against(d.path(), &file, &[]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    // Mutation: a registration named by the path's own word and not the row's, which prints `Stop
    // extra` too, or one counted where a row is on its event; the registration on `Stop`, no row
    // being on it, is counted under the levels of the key the registrations lie at.
    assert_eq!(said(&out), "SessionStart differs\nhooks 1 paths below\n");
    assert!(!text(&out).contains("SENTINEL"), "{}", text(&out));
}

#[test]
fn a_difference_below_a_named_key_is_counted_under_its_levels_and_never_printed_below_them() {
    let d = with_produced();
    let file = written(&d, |f| {
        f["producedMark"] = json!(1);
        f["shownTools"] = json!(["read", "edit", "SENTINEL_tool"]);
    });
    let out = against(d.path(), &file, &[]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    // Mutations that fail it, each run: the path cut to the key above it and printed as that key's
    // difference (failed with `shownTools extra`, where the line is `shownTools 1 paths below`), and
    // the path counted in the line of no read (failed with `1 paths that no read of keys names`).
    assert_eq!(said(&out), "shownTools 1 paths below\n");
    assert!(!text(&out).contains("SENTINEL"), "{}", text(&out));
}
