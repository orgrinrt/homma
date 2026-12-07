//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma seat` prints through the printer: every seat, role or class a line
//! names is the id of the row the name answers in the rows the verb reads, and
//! a name no row answers is said to answer none and is not printed, whether it
//! comes from an argument, the variable, the key or a hand-edited record.

use std::fs;

mod support;

use support::seats::{content, put, record, record_path, run_git, seat, text};

/// A name no row of the fixture answers, of a role name's shape.
const SENTINEL: &str = "sentinel_zq7";

/// What a run printed, holding no sentinel.
fn clean(out: &std::process::Output) -> String {
    let said = text(out);
    assert!(!said.contains(SENTINEL), "{said}");
    said
}

#[test]
fn a_role_no_row_answers_from_the_option_the_variable_or_the_key_is_said_and_not_printed() {
    let d = content(None);
    let out = seat(d.path(), None, &["bind", "--role", SENTINEL]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    let said = clean(&out);
    assert!(said.contains("answers no row"), "{said}");
    assert!(
        said.contains("`coordinator`") && said.contains("`review`"),
        "{said}"
    );
    assert!(record(d.path()).is_none());

    let d = content(Some("coordinator"));
    let out = seat(d.path(), Some(SENTINEL), &["bind"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    let said = clean(&out);
    assert!(
        said.contains("`[session] role` names the role `coordinator`"),
        "{said}"
    );

    let d = content(Some(SENTINEL));
    let out = seat(d.path(), Some("review"), &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    let said = clean(&out);
    assert!(said.contains("names the role `review`"), "{said}");
    assert!(said.contains("a role no row answers"), "{said}");

    let out = seat(d.path(), None, &["bind"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    clean(&out);
}

#[test]
fn the_override_line_and_the_bind_line_name_both_roles_and_the_seat_by_their_ids() {
    let d = content(Some("coordinator"));
    let out = seat(d.path(), Some("review"), &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(
        text(&out),
        "the variable `[session] role_var` names the role `review` and `[session] role` names \
         the role `coordinator`; the variable's is taken\nbound the role `review` to a seat \
         formed of `plain`, `reviewer`\n"
    );
    let out = seat(d.path(), None, &["bind"]);
    assert_eq!(
        text(&out),
        "bound the role `coordinator` to the seat `coord`\n"
    );
}

#[test]
fn may_dispatch_names_no_class_no_row_answers() {
    let d = content(Some("coordinator"));
    assert!(seat(d.path(), None, &["bind"]).status.success());
    let out = seat(d.path(), None, &["may-dispatch", SENTINEL]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    let said = clean(&out);
    assert_eq!(
        said,
        "the seat `coord` may not dispatch a class no row answers; it may dispatch `reviewer`\n"
    );
}

#[test]
fn a_hand_edited_record_reaches_a_line_only_as_the_ids_rows_answer() {
    let d = content(Some("coordinator"));
    assert!(seat(d.path(), None, &["bind"]).status.success());
    let mut r: toml::Table = record(d.path()).unwrap().parse().unwrap();
    r.insert("seat".into(), SENTINEL.into());
    r.insert("role".into(), SENTINEL.into());
    r["composed"]["dispatches"]["allowed"]
        .as_table_mut()
        .unwrap()
        .insert(
            SENTINEL.into(),
            vec![toml::Value::from("coordinator")].into(),
        );
    fs::write(record_path(d.path()), toml::to_string(&r).unwrap()).unwrap();
    let out = seat(d.path(), None, &["may-dispatch", "reviewer"]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(
        clean(&out),
        "`reviewer` may be dispatched, and runs under a seat no row answers\n"
    );
    let out = seat(d.path(), None, &["may-dispatch", "plain"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert_eq!(
        clean(&out),
        "a seat no row answers may not dispatch `plain`; it may dispatch `reviewer` and 1 that \
         no row answers\n"
    );
    let out = seat(d.path(), None, &["may-dispatch", SENTINEL]);
    assert!(out.status.success(), "{}", text(&out));
    clean(&out);

    // A formed seat whose role and classes were edited by hand.
    assert!(
        seat(d.path(), None, &["bind", "--role", "review"])
            .status
            .success()
    );
    let mut r: toml::Table = record(d.path()).unwrap().parse().unwrap();
    r["composed"]["of"]
        .as_table_mut()
        .unwrap()
        .insert("formed".into(), SENTINEL.into());
    r.insert(
        "classes".into(),
        vec![toml::Value::from(SENTINEL), toml::Value::from("plain")].into(),
    );
    fs::write(record_path(d.path()), toml::to_string(&r).unwrap()).unwrap();
    let out = seat(d.path(), None, &["may-dispatch", "plain"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert_eq!(
        clean(&out),
        "a role no row answers, formed of `plain` and 1 that no row answers, may not dispatch \
         `plain`; it may dispatch nothing\n"
    );
}

#[test]
fn seat_check_names_no_seat_or_role_no_row_answers() {
    let d = content(None);
    let out = seat(d.path(), None, &["check", SENTINEL]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert_eq!(
        clean(&out),
        "no seat row and no role row answers a name given; the seats there are `coord`, and the \
         roles `coordinator`, `review`\n"
    );
}

#[test]
fn the_clash_lines_name_the_seat_the_role_the_classes_and_the_key_by_their_ids() {
    let d = content(None);
    put(
        d.path(),
        "registry/pair.toml",
        "[[seat]]\nid = \"pair\"\ndescription = \"Two facets.\"\nclasses = [\"coordinator\", \
         \"reviewer\"]\n\n[[role]]\nid = \"both\"\ndescription = \"Two facets.\"\nclasses = \
         [\"coordinator\", \"reviewer\"]\n",
    );
    run_git(d.path(), &["add", "registry/pair.toml"]);
    run_git(d.path(), &["commit", "-q", "-m", "a clash"]);
    let out = seat(d.path(), None, &["check"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    let said = text(&out);
    for line in [
        "the seat `pair` clashes at the agent facet of the main thread: `coordinator` gives \
         text, `reviewer` gives text; its row answers it in `agent`",
        "the role `both` forms a seat that clashes at the agent facet of the main thread: \
         `coordinator` gives text, `reviewer` gives text; a role has no answers, so a mix that \
         needs one is a seat",
    ] {
        assert!(said.lines().any(|l| l == line), "{line}\n in\n{said}");
    }
}

#[test]
fn a_reference_of_a_row_to_a_name_no_row_answers_is_refused_without_the_name() {
    let d = content(None);
    put(
        d.path(),
        "registry/odd.toml",
        &format!(
            "[[seat]]\nid = \"odd\"\ndescription = \"An agent no row gives.\"\nclasses = \
             [\"plain\"]\nagent = \"{SENTINEL}\"\n"
        ),
    );
    run_git(d.path(), &["add", "registry/odd.toml"]);
    run_git(d.path(), &["commit", "-q", "-m", "a reference to nothing"]);
    for args in [&["check"][..], &["bind", "--role", "coordinator"][..]] {
        let out = seat(d.path(), None, args);
        assert_eq!(out.status.code(), Some(1), "{args:?}: {}", text(&out));
        assert_eq!(
            clean(&out),
            "the seat `odd` in registry/odd.toml names in `agent` a seat_class no row answers\n",
            "{args:?}"
        );
    }
}
