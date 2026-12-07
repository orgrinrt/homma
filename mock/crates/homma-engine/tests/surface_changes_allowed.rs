//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface changes` over what a seat is allowed: every seat, and every
//! role naming classes, composed at both commits, a seat whose guarded lines
//! differ listed by its id, and a change of the hook registrations of the user
//! place listed; each route by which they change is listed and refused by
//! `--check` without the list or the blessing's words, and a list carried
//! byte for byte lists nothing.

mod support;

use std::path::Path;

use support::seats::{put, run_git, text};
use support::surface::{BLESSING, blessed, checked, edit, over};

/// The line a seat whose guarded lines changed is listed by.
fn seat_line(id: &str) -> String {
    format!("{id} items of its guarded lists changed")
}

/// The line a change of the user hook registrations is listed by.
const HOOKS: &str = "user hook registrations changed";

/// `homma surface changes HEAD~1..HEAD` over `root`, which must succeed.
fn listed(root: &Path) -> String {
    let out = over(root, &["changes", "HEAD~1..HEAD"]);
    assert!(out.status.success(), "{}", text(&out));
    text(&out)
}

/// The change staged by `change` over the blessed fixture: `--check` refuses a
/// message without `lines`, printing each, and one ending on the blessing's
/// words without them; it passes one carrying them and ending on the words;
/// and once committed, `changes` lists exactly `lines`.
fn held(change: impl Fn(&Path), lines: &[String]) {
    let d = blessed();
    change(d.path());
    run_git(d.path(), &["add", "."]);
    let out = checked(d.path(), &format!("feat: a change\n\n{BLESSING}\n"));
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    for line in lines {
        assert!(
            text(&out).lines().any(|l| l == line),
            "{line}: {}",
            text(&out)
        );
    }
    let list = lines.join("\n");
    let out = checked(d.path(), &format!("feat: a change\n\n{list}\n"));
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    let out = checked(
        d.path(),
        &format!("feat: a change\n\n{list}\n\n{BLESSING}\n"),
    );
    assert!(out.status.success(), "{}", text(&out));
    run_git(d.path(), &["commit", "-qm", "a change"]);
    let said = listed(d.path());
    let got: Vec<&str> = said.lines().collect();
    assert_eq!(got, lines, "{said}");
}

#[test]
fn a_line_of_a_list_file_is_listed_by_each_seat_it_reaches_and_refused_without_the_list() {
    held(
        |root| edit(root, "lists/base.json", "\"Grep\",", "\"Grep\", \"Glob\","),
        &[seat_line("builder_seat")],
    );
}

#[test]
fn a_deny_item_of_a_list_file_is_listed_by_each_seat_it_reaches_and_refused_without_the_list() {
    held(
        |root| {
            edit(
                root,
                "lists/base.json",
                "\"deny\": [\"Write(/etc/**)\"]",
                "\"deny\": [\"Write(/etc/**)\", \"Write(/usr/**)\"]",
            );
        },
        &[seat_line("builder_seat")],
    );
}

#[test]
fn a_class_s_lists_changed_are_listed_and_refused_without_the_list() {
    held(
        |root| {
            edit(
                root,
                "registry/classes.toml",
                "lists = [\"base\", \"building\"]",
                "lists = [\"base\"]",
            );
        },
        &[seat_line("builder_seat")],
    );
}

#[test]
fn a_seat_s_classes_changed_are_listed_and_refused_without_the_list() {
    held(
        |root| {
            edit(
                root,
                "registry/classes.toml",
                "classes = [\"building\", \"reading\"]",
                "classes = [\"reading\"]",
            );
        },
        &[seat_line("builder_seat")],
    );
}

/// A role naming classes, committed over the blessed fixture.
const FORMER: &str =
    "\n[[role]]\nid = \"former\"\ndescription = \"Forms a seat.\"\nclasses = [\"reading\"]\n";

#[test]
fn a_role_s_classes_changed_are_listed_by_the_role_and_refused_without_the_list() {
    held(
        |root| {
            let mut was = std::fs::read_to_string(root.join("registry/classes.toml")).unwrap();
            was.push_str(FORMER);
            put(root, "registry/classes.toml", &was);
            run_git(root, &["commit", "-qam", "a role naming classes"]);
            edit(
                root,
                "registry/classes.toml",
                "classes = [\"reading\"]\n",
                "classes = [\"reading\", \"building\"]\n",
            );
        },
        &[seat_line("former")],
    );
}

/// A seat of the class `reading` alone, committed over the blessed fixture.
const READER: &str =
    "\n[[seat]]\nid = \"reader_seat\"\ndescription = \"Reads.\"\nclasses = [\"reading\"]\n";

#[test]
fn a_role_row_naming_another_seat_is_listed_by_its_id_and_refused_without_the_list() {
    let d = blessed();
    let mut was = std::fs::read_to_string(d.path().join("registry/classes.toml")).unwrap();
    was.push_str(READER);
    put(d.path(), "registry/classes.toml", &was);
    run_git(d.path(), &["commit", "-qam", "a second seat"]);
    edit(
        d.path(),
        "registry/classes.toml",
        "seat = \"builder_seat\"",
        "seat = \"reader_seat\"",
    );
    run_git(d.path(), &["add", "registry/classes.toml"]);
    let line = "builder now names another seat";
    let out = checked(d.path(), &format!("feat: a change\n\n{BLESSING}\n"));
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(text(&out).lines().any(|l| l == line), "{}", text(&out));
    let out = checked(
        d.path(),
        &format!("feat: a change\n\n{line}\n\n{BLESSING}\n"),
    );
    assert!(out.status.success(), "{}", text(&out));
    run_git(d.path(), &["commit", "-qm", "a change"]);
    let said = listed(d.path());
    let got: Vec<&str> = said.lines().collect();
    assert_eq!(got, [line, BLESSING], "{said}");
}

#[test]
fn every_field_of_a_user_hook_row_changed_alone_is_listed_and_refused_without_the_list() {
    for (from, to) in [
        ("run = \"scripts/watch\"", "run = \"scripts/look\""),
        ("matcher = \"Bash\"", "matcher = \"Edit\""),
        (
            "args = [\"--quiet\", \"it's here\"]",
            "args = [\"--quiet\"]",
        ),
        ("handler = { timeout = 30 }", "handler = { timeout = 31 }"),
        ("[[agent.hooks.PreToolUse]]", "[[agent.hooks.PostToolUse]]"),
        (
            "place = \"user\"\nmatcher = \"Bash\"",
            "place = \"project\"\nmatcher = \"Bash\"",
        ),
    ] {
        held(|root| edit(root, "homma.toml", from, to), &[
            HOOKS.to_string()
        ]);
    }
}

#[test]
fn a_user_hook_row_added_in_a_tracked_layer_is_listed_and_refused_without_the_list() {
    held(
        |root| {
            put(
                root,
                "homma.local.toml",
                "[[agent.hooks.Stop]]\nplace = \"user\"\nrun = \"scripts/late\"\n",
            );
        },
        &[HOOKS.to_string()],
    );
}

#[test]
fn a_list_carried_byte_for_byte_in_another_order_lists_nothing() {
    let d = blessed();
    edit(
        d.path(),
        "lists/base.json",
        "[\"Read\", \"Grep\", \"Bash(rm:*)\"]",
        "[\"Grep\", \"Bash(rm:*)\", \"Read\"]",
    );
    run_git(d.path(), &["commit", "-qam", "the same lines"]);
    assert_eq!(listed(d.path()).trim(), "");
}
