//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The binding record holds the removals of the bound seat as the law of a set with a denying side
//! gives them, and the removal rows of its classes in their row form, the kept ones among them, and
//! no row of a class the seat does not hold. No removal is run: the record only holds them.

mod support;

use support::seats::{content, put, record, run_git, seat};

const ROWS: &str = "[[removal]]\nid = \"a\"\ndescription = \"d\"\npaths = [\"/var/fixture/a\"]\nlimit = 4\n\n\
                    [[removal]]\nid = \"b\"\ndescription = \"d\"\npaths = [\"/var/fixture/b\", \
                    \"/var/fixture/c\"]\nlimit = 6\n\n[[removal]]\nid = \"elsewhere\"\ndescription = \
                    \"d\"\npaths = [\"/var/fixture/e\"]\nlimit = 2\n\n[[seat_class]]\nid = \
                    \"remover\"\ndescription = \"d\"\nremoves = [\"a\", \"b\"]\n\n[[seat_class]]\nid \
                    = \"keeper\"\ndescription = \"d\"\nkeeps = [\"b\"]\n\n[[seat_class]]\nid = \
                    \"stranger\"\ndescription = \"d\"\nremoves = [\"elsewhere\"]\n\n[[seat]]\nid = \
                    \"cleaning\"\ndescription = \"d\"\nclasses = [\"remover\", \"keeper\"]\n\n\
                    [[role]]\nid = \"cleaning\"\ndescription = \"d\"\nseat = \"cleaning\"\n";

#[test]
fn the_record_holds_the_removals_by_the_law_and_the_rows_of_the_seat_s_classes_and_no_other() {
    // Mutation: a record that writes every removal row holds `elsewhere`; one that composes the
    // given removals without the keeps holds `b` on the allowing side; one that writes no row of a
    // kept removal loses `b`'s paths.
    let d = content(None);
    let manifest = std::fs::read_to_string(d.path().join("homma.toml")).unwrap();
    put(
        d.path(),
        "homma.toml",
        &format!("{manifest}\n[start]\nremoval_roots = [\"/var/fixture\"]\n"),
    );
    put(d.path(), "registry/removals.toml", ROWS);
    run_git(d.path(), &["add", "homma.toml", "registry/removals.toml"]);
    run_git(d.path(), &["commit", "-qm", "the removals"]);
    let out = seat(d.path(), None, &["bind", "--role", "cleaning"]);
    assert!(out.status.success(), "{:?}", out);
    let held: toml::Table = record(d.path()).unwrap().parse().unwrap();
    let ids = |value: &toml::Value| -> Vec<String> {
        value.as_table().unwrap().keys().cloned().collect()
    };
    let removals = &held["composed"]["removals"];
    assert_eq!(ids(&removals["allowed"]), ["a"]);
    assert_eq!(ids(&removals["denied"]), ["b"]);
    assert_eq!(
        removals["denied"]["b"].as_array().unwrap()[0].as_str(),
        Some("keeper")
    );
    let rows = held["removals"].as_array().unwrap();
    let id = |r: &toml::Value| r["id"].as_str().unwrap().to_string();
    assert_eq!(rows.iter().map(id).collect::<Vec<_>>(), ["a", "b"]);
    let b = &rows[1]["fields"];
    assert_eq!(b["limit"].as_integer(), Some(6));
    assert_eq!(b["paths"].as_array().unwrap().len(), 2);
    assert!(held["tools"].as_array().unwrap().is_empty());
}

#[test]
fn a_removal_only_a_class_of_the_seat_keeps_has_its_row_in_the_record_on_the_denying_side() {
    // Mutation: a record that writes the row of a removal only where a class of the seat removes
    // it (the `keeps` clause of the filter in `RecordedRows::write` taken out) holds no row of
    // `solo`, which no class of the seat removes and one keeps.
    let rows = "[[removal]]\nid = \"solo\"\ndescription = \"d\"\npaths = [\"/var/fixture/s\"]\nlimit \
                = 3\n\n[[seat_class]]\nid = \"holder\"\ndescription = \"d\"\nkeeps = [\"solo\"]\n\n\
                [[seat]]\nid = \"holding\"\ndescription = \"d\"\nclasses = [\"holder\"]\n\n[[role]]\n\
                id = \"holding\"\ndescription = \"d\"\nseat = \"holding\"\n";
    let d = content(None);
    let manifest = std::fs::read_to_string(d.path().join("homma.toml")).unwrap();
    put(
        d.path(),
        "homma.toml",
        &format!("{manifest}\n[start]\nremoval_roots = [\"/var/fixture\"]\n"),
    );
    put(d.path(), "registry/kept_only.toml", rows);
    run_git(d.path(), &["add", "homma.toml", "registry/kept_only.toml"]);
    run_git(d.path(), &["commit", "-qm", "a removal only kept"]);
    let out = seat(d.path(), None, &["bind", "--role", "holding"]);
    assert!(out.status.success(), "{:?}", out);
    let held: toml::Table = record(d.path()).unwrap().parse().unwrap();
    let removals = &held["composed"]["removals"];
    assert!(removals["allowed"].as_table().unwrap().is_empty());
    assert_eq!(
        removals["denied"]
            .as_table()
            .unwrap()
            .keys()
            .collect::<Vec<_>>(),
        ["solo"]
    );
    let rows = held["removals"].as_array().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["id"].as_str(), Some("solo"));
    assert_eq!(rows[0]["fields"]["limit"].as_integer(), Some(3));
}
