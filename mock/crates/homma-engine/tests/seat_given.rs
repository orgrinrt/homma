//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma seat given` prints what a seat is given through the printer: each key by its levels,
//! its value where it is a number or a flag and a word where it is not, and the classes that gave
//! it or the word `row`, never a value of text.

mod support;

use std::path::Path;

use support::seats::{put, run_git, text};
use support::surface::PRESENT;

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
