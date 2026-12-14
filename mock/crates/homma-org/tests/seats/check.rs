//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The check: one fixture a line, each refused with its one line, and a clean
//! fixture composing every seat and every role naming classes.

use homma_api::Workspace;
use homma_org::seats::{self, ComposedSeat, Content, Rows, SeatOf};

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
    checked_with(rows, Some("Bash"), &[])
}

/// The check over the classes fixture and `rows` beside it, the shell tool's name
/// the host key gives (none where it is unset) and the guarded lists named, each a
/// name and the text of its file.
pub(super) fn checked_with(
    rows: &str,
    shell_tool: Option<&str>,
    lists: &[(&str, &str)],
) -> Result<Vec<ComposedSeat>, Vec<String>> {
    checked_rows(rows, shell_tool, lists).map(|(_, seats)| seats)
}

/// [`checked_with`] with the rows it loaded beside the seats it composed.
pub(super) fn checked_rows(
    rows: &str,
    shell_tool: Option<&str>,
    lists: &[(&str, &str)],
) -> Result<(Rows, Vec<ComposedSeat>), Vec<String>> {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "registry/classes.toml", CLASSES);
    put(d.path(), "registry/rows.toml", rows);
    let mut named = std::collections::BTreeMap::new();
    for (name, text) in lists {
        let file = format!("lists/{name}.json");
        put(d.path(), &file, text);
        named.insert((*name).to_string(), file);
    }
    let lines = |refused: Vec<seats::Refusal>| -> Vec<String> {
        refused.iter().map(|r| r.line().to_string()).collect()
    };
    let content = Content::new(d.path(), Vec::new())
        .lists(named)
        .shell_tool(shell_tool.map(str::to_string));
    let loaded = seats::load(&content).map_err(lines)?;
    let composed = seats::check(&loaded, &ws(), &[]).map_err(lines)?;
    Ok((loaded, composed))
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
fn two_classes_naming_one_template_are_refused_by_their_ids_and_the_template_is_not_printed() {
    let rows = include_str!("../fixtures/seats/one_template.toml");
    one_line(rows, &["`lead`", "`twin`", "template"]);
    let refused = checked(rows).expect_err("refused");
    assert!(!refused[0].contains("leading"), "{refused:?}");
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
            .any(|l| l.contains("`unknown`") && l.contains("no entry")),
        "{refused:?}"
    );
    assert!(
        refused
            .iter()
            .any(|l| l.contains("`crowned`") && l.contains("king")),
        "{refused:?}"
    );
    // The identity a seat names is no row's id, so no line prints it.
    assert!(
        !refused
            .iter()
            .any(|l| l.contains("nobody") || l.contains("`oz`")),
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

/// The seats of the identity fixture's first two rows composed against the catalogue `org`.
fn resolved_against(org: &str) -> Vec<ComposedSeat> {
    let rows = include_str!("../fixtures/seats/identity.toml")
        .split("\n\n")
        .take(2)
        .collect::<Vec<_>>()
        .join("\n\n");
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "registry/classes.toml", CLASSES);
    put(d.path(), "registry/rows.toml", &rows);
    let loaded = seats::load(&Content::new(d.path(), Vec::new())).unwrap();
    seats::check(&loaded, &Workspace::parse(org).unwrap(), &[]).unwrap()
}

const WITH_ADDRESSES: &str = r#"
content_repo = "git@example.invalid:someone/content.git"

[org.oz]
role = "king"
handle = "oz"

[org.pike]
role = "hand"
handle = "pike"
aliases = ["pk"]
git_email = "Pike+Old@Example.invalid"
committer_email = "committer@example.invalid"
"#;

#[test]
fn a_resolved_identity_holds_the_entry_s_handle_and_its_author_address_as_the_catalogue_compares_it()
 {
    // Mutation: the address taken as written (case and plus tag kept), or the committer's address
    // in the author's place, or the address left out of the composed seat.
    let seats = resolved_against(WITH_ADDRESSES);
    assert_eq!(seats.len(), 2);
    for seat in &seats {
        assert_eq!(seat.identity(), Some("pike"));
        assert_eq!(seat.address(), Some("pike@example.invalid"), "{seat:?}");
    }
}

#[test]
fn a_resolved_identity_of_an_entry_with_no_address_holds_the_handle_and_no_address() {
    // Mutation: a made-up address, or the handle in the address's place.
    let seats = resolved_against(ORG);
    assert!(
        seats
            .iter()
            .all(|s| s.identity() == Some("pike") && s.address().is_none()),
        "{seats:?}"
    );
}

#[test]
fn a_resolved_identity_is_one_table_of_the_record_whose_address_is_left_out_where_there_is_none() {
    // Mutation: the handle written under another name in the table, or the address an empty text
    // where there is none; the identity as the bare handle, as the record held it before, is not
    // a table and fails the indexing.
    let written = |seat: &ComposedSeat| toml::Value::try_from(seat).unwrap()["identity"].clone();
    let with = &resolved_against(WITH_ADDRESSES)[0];
    let table = written(with);
    assert_eq!(table["handle"].as_str(), Some("pike"));
    assert_eq!(table["address"].as_str(), Some("pike@example.invalid"));
    let without = written(&resolved_against(ORG)[0]);
    assert_eq!(without["handle"].as_str(), Some("pike"));
    assert!(without.get("address").is_none(), "{without:?}");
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

/// Every value type a class can give, as the fields of three surface values
/// of it, every two of them different: a flag has two values, so its third is
/// of another type.
const VALUE_TYPES: [(&str, [&str; 3]); 5] = [
    ("text", [
        "text = \"SENTINEL_left\"",
        "text = \"SENTINEL_right\"",
        "text = \"SENTINEL_third\"",
    ]),
    ("number", ["number = 1", "number = 2", "number = 3"]),
    ("flag", ["flag = true", "flag = false", "absent = true"]),
    ("items", [
        "items = [\"SENTINEL_left\"]\nitem_field = \"name\"",
        "items = [\"SENTINEL_right\"]\nitem_field = \"name\"",
        "items = [\"SENTINEL_third\"]\nitem_field = \"name\"",
    ]),
    ("absent", ["absent = true", "number = 1", "number = 2"]),
];

/// The rows of a key `probe` and its three values `v0` to `v2`, the class
/// `left` giving `v0` and `right` giving `v1`, and the seat `duo` holding both
/// and answering with the values `answers` numbers.
fn answered(values: [&str; 3], answers: &[usize]) -> String {
    let mut rows = String::from(
        "[[surface_key]]\nid = \"probe\"\nkey = [\"probeLevel\"]\nform = \"setting\"\n\n",
    );
    for (i, v) in values.iter().enumerate() {
        rows.push_str(&format!(
            "[[surface_value]]\nid = \"v{i}\"\nkey = \"probe\"\n{v}\n\n"
        ));
    }
    let answers: Vec<String> = answers.iter().map(|i| format!("\"v{i}\"")).collect();
    rows.push_str(&format!(
        "[[seat_class]]\nid = \"left\"\ndescription = \"Gives one.\"\nvalues = [\"v0\"]\n\n\
         [[seat_class]]\nid = \"right\"\ndescription = \"Gives the other.\"\nvalues = [\"v1\"]\n\n\
         [[seat]]\nid = \"duo\"\ndescription = \"Two that clash.\"\nclasses = [\"left\", \
         \"right\"]\nanswers = [{}]\n",
        answers.join(", ")
    ));
    rows
}

/// The one line the seat `duo` is refused with under `answers`, naming the
/// seat and the key and printing no value.
fn refused_naming_the_seat_and_the_key(ty: &str, values: [&str; 3], answers: &[usize]) -> String {
    let mut refused = checked(&answered(values, answers))
        .expect_err(&format!("{ty} answered by {answers:?}: refused"));
    assert_eq!(
        refused.len(),
        1,
        "{ty} answered by {answers:?}: {refused:?}"
    );
    for w in ["`duo`", "`probe`"] {
        assert!(refused[0].contains(w), "{ty}: `{w}` in {refused:?}");
    }
    assert!(!refused[0].contains("SENTINEL"), "{ty}: {refused:?}");
    refused.remove(0)
}

#[test]
fn two_answers_of_a_seat_at_one_key_are_refused_naming_the_seat_and_the_key_for_every_value_type() {
    for (ty, values) in VALUE_TYPES {
        for answers in [[0, 1], [1, 0], [1, 2]] {
            let line = refused_naming_the_seat_and_the_key(ty, values, &answers);
            assert!(line.contains("two answers"), "{ty}: {line}");
        }
        // The control: one answer of what a class gives is taken.
        assert!(
            checked(&answered(values, &[1])).is_ok(),
            "{ty} answered once"
        );
    }
}

#[test]
fn an_answer_whose_value_no_clashing_class_gives_is_refused_naming_the_seat_and_the_key() {
    for (ty, values) in VALUE_TYPES {
        let line = refused_naming_the_seat_and_the_key(ty, values, &[2]);
        assert!(line.contains("none of"), "{ty}: {line}");
        assert!(
            checked(&answered(values, &[0])).is_ok(),
            "{ty} answered by `left`"
        );
    }
}

#[test]
fn a_class_naming_a_template_the_corpus_does_not_hold_is_refused_by_its_id() {
    let (rows, _) = checked_rows(
        include_str!("../fixtures/seats/clean.toml"),
        Some("Bash"),
        &[],
    )
    .expect("clean");
    // Mutation: a check that reads no list of held templates, or accepts a name not in it, prints
    // nothing for the first and one line for the second.
    let none = seats::unauthored(&rows, &[]);
    let said: Vec<&str> = none.iter().map(seats::Refusal::line).collect();
    assert_eq!(
        said.len(),
        3,
        "one line a class naming a template: {said:?}"
    );
    for class in ["`lead`", "`reviewer`", "`builder`"] {
        assert_eq!(
            said.iter().filter(|l| l.contains(class)).count(),
            1,
            "{said:?}"
        );
    }
    // The template is no row's id, and the file of it is no part of the line.
    for line in &said {
        assert!(
            !line.contains("leading") && !line.contains(".tmpl"),
            "{line}"
        );
    }
    let held = seats::unauthored(&rows, &["leading", "reviewing"]);
    assert_eq!(held.len(), 1, "{held:?}");
    assert!(held[0].line().contains("`builder`"), "{held:?}");
    assert!(seats::unauthored(&rows, &["leading", "reviewing", "building"]).is_empty());
}
