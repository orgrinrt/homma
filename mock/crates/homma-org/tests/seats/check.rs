//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The check: one fixture a line, each refused with its one line, and a clean
//! fixture composing every seat and every role naming classes.

use homma_api::Workspace;
use homma_org::seats::{self, ComposedSeat, Content, SeatOf};

use super::put;

const CLASSES: &str = include_str!("../fixtures/seats/classes.toml");

const ORG: &str = r#"
content_repo = "git@example.invalid:someone/content.git"

[org.oz]
role = "king"
handle = "oz"

[org.pike]
role = "hand"
handle = "pike"
aliases = ["pk"]
"#;

fn ws() -> Workspace {
    Workspace::parse(ORG).unwrap()
}

/// The check over the classes fixture and `rows` beside it.
pub(super) fn checked(rows: &str) -> Result<Vec<ComposedSeat>, Vec<String>> {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "registry/classes.toml", CLASSES);
    put(d.path(), "registry/rows.toml", rows);
    let lines = |refused: Vec<seats::Refusal>| -> Vec<String> {
        refused.iter().map(|r| r.line().to_string()).collect()
    };
    let loaded = seats::load(&Content::new(d.path(), Vec::new())).map_err(lines)?;
    seats::check(&loaded, &ws(), &[]).map_err(lines)
}

/// The one line `rows` is refused with, which carries every word of `words`.
fn one_line(rows: &str, words: &[&str]) {
    let refused = checked(rows).expect_err("refused");
    assert_eq!(refused.len(), 1, "one line: {refused:?}");
    for w in words {
        assert!(refused[0].contains(w), "`{w}` in {refused:?}");
    }
}

#[test]
fn a_clean_fixture_composes_every_seat_and_every_role_naming_classes() {
    let seats = checked(include_str!("../fixtures/seats/clean.toml")).unwrap();
    let of: Vec<&SeatOf> = seats.iter().map(ComposedSeat::of).collect();
    assert_eq!(of, [
        &SeatOf::Seat("coord".into()),
        &SeatOf::Seat("pair".into()),
        &SeatOf::Formed("review".into()),
    ]);
}

#[test]
fn a_clash_names_the_seat_the_key_each_class_and_a_text_as_text() {
    one_line(include_str!("../fixtures/seats/clash.toml"), &[
        "`pair`",
        "agent facet",
        "`lead` gives text",
        "`reviewer` gives text",
        "`agent`",
    ]);
}

#[test]
fn a_clash_never_prints_the_value_a_class_gives() {
    let refused = checked(include_str!("../fixtures/seats/clash.toml")).unwrap_err();
    assert!(!refused[0].contains("leading") && !refused[0].contains("reviewing"));
}

#[test]
fn an_answer_where_fewer_than_two_classes_carry_a_facet_is_an_answer_to_nothing() {
    one_line(include_str!("../fixtures/seats/answer_to_nothing.toml"), &[
        "`solo`",
        "answer to nothing",
    ]);
}

#[test]
fn a_seat_with_no_class_is_refused() {
    one_line(include_str!("../fixtures/seats/no_class.toml"), &[
        "`empty`", "no class",
    ]);
}

#[test]
fn a_seat_s_agent_naming_a_class_it_does_not_hold_is_refused() {
    one_line(include_str!("../fixtures/seats/agent_not_held.toml"), &[
        "`pair`",
        "`builder`",
        "does not hold",
    ]);
}

#[test]
fn a_seat_s_agent_naming_a_class_with_no_facet_is_refused() {
    one_line(include_str!("../fixtures/seats/agent_no_facet.toml"), &[
        "`trio`",
        "`plain`",
        "no agent facet",
    ]);
}

#[test]
fn a_class_dispatching_a_class_with_no_facet_is_refused() {
    one_line(include_str!("../fixtures/seats/dispatch_no_facet.toml"), &[
        "`odd`",
        "`plain`",
        "no agent facet",
    ]);
}

#[test]
fn two_classes_naming_one_template_are_refused() {
    one_line(include_str!("../fixtures/seats/one_template.toml"), &[
        "`lead`",
        "`twin`",
        "`leading`",
    ]);
}

#[test]
fn a_role_naming_both_a_seat_and_classes_is_refused() {
    one_line(include_str!("../fixtures/seats/role_both.toml"), &[
        "`both`", "both",
    ]);
}

#[test]
fn a_role_naming_neither_is_refused() {
    one_line(include_str!("../fixtures/seats/role_neither.toml"), &[
        "`neither`",
        "neither",
    ]);
}

#[test]
fn a_role_naming_an_empty_list_of_classes_is_refused() {
    one_line(include_str!("../fixtures/seats/role_empty.toml"), &[
        "`empty`",
        "empty list",
    ]);
}

#[test]
fn a_role_or_a_seat_of_no_shape_the_types_hold_is_refused_by_the_load() {
    for (rows, line) in [
        (
            include_str!("../fixtures/seats/role_both.toml"),
            "the role `both` names both a seat and classes, and names exactly one",
        ),
        (
            include_str!("../fixtures/seats/role_neither.toml"),
            "the role `neither` names neither a seat nor classes, and names exactly one",
        ),
        (
            include_str!("../fixtures/seats/role_empty.toml"),
            "the role `empty` names an empty list of classes",
        ),
        (
            include_str!("../fixtures/seats/no_class.toml"),
            "the seat `empty` holds no class, and a seat is given everything by its classes",
        ),
    ] {
        let d = tempfile::tempdir().unwrap();
        put(d.path(), "registry/classes.toml", CLASSES);
        put(d.path(), "registry/rows.toml", rows);
        let refused: Vec<String> = seats::load(&Content::new(d.path(), Vec::new()))
            .expect_err("refused by the load")
            .iter()
            .map(|r| r.line().to_string())
            .collect();
        assert_eq!(refused, [line]);
    }
}

#[test]
fn the_composed_seat_is_the_same_for_every_order_of_its_classes_and_a_repeat() {
    let rows = |classes: &str| {
        format!(
            "[[seat]]\nid = \"duo\"\ndescription = \"Two.\"\nclasses = {classes}\n\n[[role]]\nid \
             = \"duo_formed\"\ndescription = \"Forms two.\"\nclasses = {classes}\n"
        )
    };
    let first = checked(&rows("[\"reviewer\", \"plain\"]")).unwrap();
    for other in ["[\"plain\", \"reviewer\"]", "[\"reviewer\", \"plain\", \"reviewer\"]"] {
        assert_eq!(checked(&rows(other)).unwrap(), first, "{other}");
    }
    assert_eq!(first[0].classes().as_slice(), ["plain", "reviewer"]);
}

#[test]
fn a_class_dispatching_itself_composes_a_seat_that_may_dispatch_it() {
    let seats = checked(
        "[[seat_class]]\nid = \"echo\"\ndescription = \"Dispatches itself.\"\nagent = \
         \"echoing\"\ndispatches = [\"echo\"]\n\n[[seat]]\nid = \"loop\"\ndescription = \
         \"Holds it.\"\nclasses = [\"echo\"]\n",
    )
    .unwrap();
    let held = seats
        .iter()
        .find(|s| *s.of() == SeatOf::Seat("loop".into()))
        .unwrap();
    assert_eq!(held.dispatches().allowed.keys().collect::<Vec<_>>(), [
        "echo"
    ]);
    assert_eq!(held.dispatches().allowed["echo"], ["echo"]);
}

#[test]
fn a_role_whose_classes_clash_is_refused() {
    one_line(include_str!("../fixtures/seats/role_clash.toml"), &[
        "`mixed`",
        "`lead` gives text",
        "`reviewer` gives text",
    ]);
}

#[test]
fn an_identity_answers_to_an_agent_s_entry_by_handle_or_alias_and_never_the_king_s() {
    let refused = checked(include_str!("../fixtures/seats/identity.toml")).unwrap_err();
    assert_eq!(refused.len(), 2, "{refused:?}");
    assert!(
        refused
            .iter()
            .any(|l| l.contains("`unknown`") && l.contains("`nobody`") && l.contains("no entry")),
        "{refused:?}"
    );
    assert!(
        refused
            .iter()
            .any(|l| l.contains("`crowned`") && l.contains("`oz`") && l.contains("king")),
        "{refused:?}"
    );
    assert!(
        !refused
            .iter()
            .any(|l| l.contains("`by_handle`") || l.contains("`by_alias`")),
        "{refused:?}"
    );
}

#[test]
fn an_alias_is_composed_as_the_entry_s_handle() {
    let rows = include_str!("../fixtures/seats/identity.toml")
        .split("\n\n")
        .take(2)
        .collect::<Vec<_>>()
        .join("\n\n");
    let seats = checked(&rows).unwrap();
    assert_eq!(seats.len(), 2, "{seats:?}");
    assert!(
        seats.iter().all(|s| s.identity() == Some("pike")),
        "{seats:?}"
    );
}

#[test]
fn naming_a_seat_checks_that_seat_alone() {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "registry/classes.toml", CLASSES);
    put(
        d.path(),
        "registry/rows.toml",
        &format!(
            "{}\n{}",
            include_str!("../fixtures/seats/clean.toml"),
            include_str!("../fixtures/seats/clash.toml").replace("\"pair\"", "\"other\"")
        ),
    );
    let rows = seats::load(&Content::new(d.path(), Vec::new())).unwrap();
    let only = seats::check(&rows, &ws(), &["coord".to_string()]).unwrap();
    assert_eq!(only.len(), 1);
    assert_eq!(only[0].of(), &SeatOf::Seat("coord".into()));
    assert!(seats::check(&rows, &ws(), &[]).is_err());
}

#[test]
fn a_seat_or_a_role_whose_id_is_formed_or_any_is_refused_by_name_in_its_own_line() {
    let row = |kind: &str, id: &str| {
        format!("[[{kind}]]\nid = \"{id}\"\ndescription = \"A probe.\"\nclasses = [\"plain\"]\n\n")
    };
    for word in ["formed", "any"] {
        for kind in ["seat", "role"] {
            let begins = format!("{word}_too");
            let rows = format!("{}{}", row(kind, word), row(kind, &begins));
            let refused = checked(&rows).expect_err("refused");
            assert_eq!(refused.len(), 1, "{kind} {word}: {refused:?}");
            assert!(
                refused[0].contains(&format!("`{word}`")),
                "{kind} {word}: {refused:?}"
            );
            assert!(!refused[0].contains(&begins), "{kind} {word}: {refused:?}");
            assert!(checked(&row(kind, &begins)).is_ok(), "{kind} {begins}");
        }
    }
}
