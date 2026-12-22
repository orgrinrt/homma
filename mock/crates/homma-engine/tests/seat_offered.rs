//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma seat offered`: the verbs the bound seat is offered from the binding record, or a seat
//! or role composed from the head; the verbs a deny line takes off with `--denied`; the json form;
//! and the streams and exits for no binding and for a record that does not read.

mod support;

use std::path::Path;

use support::seats::{content, put, record_path, run_git, seat};

const TOOLS: &str = "[[tool]]\nid = \"checks\"\ndescription = \"d\"\nverb = [\"seat\", \
                     \"check\"]\nreach = \"host\"\n\n[[tool]]\nid = \"given\"\ndescription = \
                     \"d\"\nverb = [\"seat\", \"given\"]\nreach = \"host\"\n\n[[tool]]\nid = \
                     \"denied\"\ndescription = \"d\"\nverb = [\"seat\", \"denied\"]\nreach = \
                     \"host\"\n\n[[denial]]\nid = \"no_given\"\nreason = \"r\"\ninstead = \
                     \"i\"\nwords = [\"homma\", \"seat\", \"given\"]\n\n[[seat_class]]\nid = \
                     \"offerer\"\ndescription = \"d\"\ntools = [\"checks\", \"given\", \
                     \"denied\"]\ndenies = [\"no_given\"]\n\n[[seat]]\nid = \"offering_seat\"\n\
                     description = \"d\"\nclasses = [\"offerer\"]\n\n[[role]]\nid = \
                     \"offering\"\ndescription = \"d\"\nseat = \"offering_seat\"\n";

/// The orders of the three classes `both_a`, `both_b` and `denier` in a seat.
const ORDERS: [[&str; 3]; 6] = [
    ["both_a", "both_b", "denier"],
    ["both_a", "denier", "both_b"],
    ["both_b", "both_a", "denier"],
    ["both_b", "denier", "both_a"],
    ["denier", "both_a", "both_b"],
    ["denier", "both_b", "both_a"],
];

/// The tool rows and the denial of [`TOOLS`], the classes `both_a` and `both_b` that each give
/// `checks` and one tool more, the class `denier` that gives none and denies the tool `given`, a
/// seat an order of the three, `order_0` to `order_5`, and the seat `undenied` of the first two.
/// Each seat has a role of its id.
fn three_classes() -> String {
    let (tools, _) = TOOLS.split_once("[[seat_class]]").unwrap();
    let mut rows = format!(
        "{tools}[[seat_class]]\nid = \"both_a\"\ndescription = \"d\"\ntools = [\"checks\", \
         \"given\"]\n\n[[seat_class]]\nid = \"both_b\"\ndescription = \"d\"\ntools = [\"checks\", \
         \"denied\"]\n\n[[seat_class]]\nid = \"denier\"\ndescription = \"d\"\ndenies = \
         [\"no_given\"]\n"
    );
    let mut seat = |id: &str, classes: &[&str]| {
        rows.push_str(&format!(
            "\n[[seat]]\nid = \"{id}\"\ndescription = \"d\"\nclasses = {classes:?}\n\n[[role]]\nid = \
             \"{id}\"\ndescription = \"d\"\nseat = \"{id}\"\n"
        ));
    };
    for (nth, order) in ORDERS.iter().enumerate() {
        seat(&format!("order_{nth}"), order);
    }
    seat("undenied", &["both_a", "both_b"]);
    rows
}

/// The fixture with the rows above committed and `[start] shell_tool` set, the role `offering`
/// bound.
fn bound() -> tempfile::TempDir {
    bound_over(TOOLS, "offering")
}

/// The fixture with `rows` committed and `[start] shell_tool` set, the role `role` bound.
fn bound_over(rows: &str, role: &str) -> tempfile::TempDir {
    let d = content(None);
    let manifest = std::fs::read_to_string(d.path().join("homma.toml")).unwrap();
    put(
        d.path(),
        "homma.toml",
        &format!("{manifest}\n[start]\nshell_tool = \"Bash\"\n"),
    );
    put(d.path(), "registry/offered.toml", rows);
    run_git(d.path(), &["add", "homma.toml", "registry/offered.toml"]);
    run_git(d.path(), &["commit", "-qm", "the tool rows"]);
    let out = seat(d.path(), None, &["bind", "--role", role]);
    assert!(out.status.success(), "{:?}", out);
    d
}

/// What `seat offered` with `args` printed: its exit, its standard output and its standard error.
fn offered(root: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    let mut all = vec!["offered"];
    all.extend_from_slice(args);
    let out = seat(root, None, &all);
    (
        out.status.code(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

#[test]
fn the_bound_seat_is_offered_the_verbs_no_deny_line_matches_one_a_line_with_id_verb_and_reach() {
    // Mutation: an answer that reads no denial lists `given`; one that prints no reach or no verb
    // fails the line; one that prints on the error stream fails the last assertion.
    let d = bound();
    let (code, said, err) = offered(d.path(), &[]);
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(
        said,
        "checks\tseat check\thost\ndenied\tseat denied\thost\n"
    );
    assert_eq!(err, "");
}

#[test]
fn denied_prints_the_verbs_a_deny_line_takes_off_with_the_denial_that_matched() {
    // Mutation: a listing that prints the offered verbs under the flag fails the line.
    let d = bound();
    let (code, said, err) = offered(d.path(), &["--denied"]);
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(said, "given\tseat given\thost\tno_given\n");
}

#[test]
fn three_classes_give_a_seat_the_union_of_their_verbs_less_what_any_one_denies_in_every_order() {
    // Mutation: a seat composed at the head that is asked for its first class alone lacks a verb
    // the second gives, and one asked for no denial of another class is offered `given`; a listing
    // from the record that reads no denial row does the same for the bound seat.
    const OFFERED: &str = "checks\tseat check\thost\ndenied\tseat denied\thost\n";
    const TAKEN: &str = "given\tseat given\thost\tno_given\n";
    let d = bound_over(&three_classes(), "undenied");
    let every = "checks\tseat check\thost\ndenied\tseat denied\thost\ngiven\tseat given\thost\n";
    for args in [&[][..], &["undenied"]] {
        assert_eq!(
            offered(d.path(), args).1,
            every,
            "no class denies: {args:?}"
        );
    }
    for (nth, order) in ORDERS.iter().enumerate() {
        let id = format!("order_{nth}");
        assert_eq!(
            offered(d.path(), &[&id]).1,
            OFFERED,
            "{order:?} at the head"
        );
        assert_eq!(
            offered(d.path(), &[&id, "--denied"]).1,
            TAKEN,
            "{order:?} at the head"
        );
        let out = seat(d.path(), None, &["bind", "--role", &id]);
        assert!(out.status.success(), "{out:?}");
        assert_eq!(offered(d.path(), &[]).1, OFFERED, "{order:?} bound");
        assert_eq!(offered(d.path(), &["--denied"]).1, TAKEN, "{order:?} bound");
    }
}

#[test]
fn json_carries_the_same_lines_as_an_array_of_objects() {
    // Mutation: a json form that prints the text lines, or an object, fails the parse.
    let d = bound();
    let (code, said, err) = offered(d.path(), &["--format", "json"]);
    assert_eq!(code, Some(0), "{err}");
    let got: serde_json::Value = serde_json::from_str(&said).unwrap();
    assert_eq!(
        got,
        serde_json::json!([
            {"id": "checks", "verb": "seat check", "reach": "host"},
            {"id": "denied", "verb": "seat denied", "reach": "host"},
        ])
    );
    let (_, said, _) = offered(d.path(), &["--denied", "--format", "json"]);
    let got: serde_json::Value = serde_json::from_str(&said).unwrap();
    assert_eq!(
        got,
        serde_json::json!([
            {"id": "given", "verb": "seat given", "reach": "host", "denied_by": "no_given"},
        ])
    );
}

#[test]
fn a_seat_or_a_role_named_is_composed_from_the_head_and_answers_as_the_bound_seat_does() {
    // Mutation: an answer that reads the record whatever the id is says nothing of a seat that is
    // not bound; here the record is bound to the seat `offering_seat`, and `coord` is another seat,
    // so the answer must come from the head.
    let d = bound();
    let bound_said = offered(d.path(), &[]).1;
    assert_eq!(offered(d.path(), &["offering_seat"]).1, bound_said);
    assert_eq!(offered(d.path(), &["offering"]).1, bound_said);
    let (code, said, _) = offered(d.path(), &["coord"]);
    assert_eq!(code, Some(0));
    assert_eq!(said, "", "the seat `coord` gives no tool row");
    let (code, said, err) = offered(d.path(), &["nobody"]);
    assert_eq!(code, Some(1), "{said}");
    assert!(!err.contains("nobody"), "{err}");
}

#[test]
fn with_no_seat_bound_it_says_so_on_the_error_stream_and_prints_the_listing_of_nothing() {
    // Mutation: a line on standard output, or a json form that prints nothing, fails.
    let d = content(None);
    let manifest = std::fs::read_to_string(d.path().join("homma.toml")).unwrap();
    put(
        d.path(),
        "homma.toml",
        &format!("{manifest}\n[start]\nshell_tool = \"Bash\"\n"),
    );
    run_git(d.path(), &["commit", "-qam", "a shell tool"]);
    let (code, said, err) = offered(d.path(), &[]);
    assert_eq!(code, Some(0));
    assert_eq!(said, "");
    assert_eq!(err.lines().count(), 1, "{err}");
    assert!(err.contains("no seat is bound"), "{err}");
    let (code, said, _) = offered(d.path(), &["--format", "json"]);
    assert_eq!(code, Some(0));
    assert_eq!(said.trim(), "[]");
}

#[test]
fn a_record_that_does_not_read_is_one_line_on_the_error_stream_and_exit_1() {
    // Mutation: a record that does not read answered as no binding exits 0.
    let d = bound();
    std::fs::write(record_path(d.path()), "not = [toml").unwrap();
    let (code, said, err) = offered(d.path(), &[]);
    assert_eq!(code, Some(1), "{err}");
    assert_eq!(said, "");
    assert_eq!(err.lines().count(), 1, "{err}");
}

#[test]
fn a_record_of_an_earlier_build_without_the_tool_rows_does_not_read() {
    // Mutation: a read that defaults an absent field to none answers from a record of an earlier
    // build as a seat offered nothing. The record is read, its `tools` field taken out and written
    // back.
    let d = bound();
    let path = record_path(d.path());
    let mut table: toml::Table = std::fs::read_to_string(&path).unwrap().parse().unwrap();
    assert!(
        table.remove("tools").is_some(),
        "the record holds its tool rows"
    );
    std::fs::write(&path, toml::to_string(&table).unwrap()).unwrap();
    let (code, said, err) = offered(d.path(), &[]);
    assert_eq!(code, Some(1), "{err}");
    assert_eq!(said, "");
    assert!(err.contains("does not read"), "{err}");
}

#[test]
fn a_record_without_the_tool_rows_or_the_removal_rows_is_refused_by_the_read_of_the_record_itself()
{
    // Mutation: the record's own read taking either field with `#[serde(default)]` hands the record
    // on to the read of its rows, which also refuses it, with a line that does not say a start that
    // binds writes it again; the test of the read of the rows is `homma-org`'s and is the other
    // guard.
    for field in ["tools", "removals"] {
        let d = bound();
        let path = record_path(d.path());
        let mut table: toml::Table = std::fs::read_to_string(&path).unwrap().parse().unwrap();
        assert!(
            table.remove(field).is_some(),
            "the record holds its {field} rows"
        );
        std::fs::write(&path, toml::to_string(&table).unwrap()).unwrap();
        let (code, said, err) = offered(d.path(), &[]);
        assert_eq!(code, Some(1), "{field}: {err}");
        assert_eq!(said, "");
        assert!(
            err.contains("a start that binds writes it again"),
            "{field}: {err}"
        );
    }
}

#[test]
fn a_tool_row_committed_after_the_start_reaches_no_answer_before_a_new_start() {
    // Mutation: an answer that reads the rows at the head lists `later` at once.
    let d = bound();
    let rows = std::fs::read_to_string(d.path().join("registry/offered.toml")).unwrap();
    let rows = rows.replace(
        "tools = [\"checks\", \"given\", \"denied\"]",
        "tools = [\"checks\", \"given\", \"denied\", \"later\"]",
    ) + "\n[[tool]]\nid = \"later\"\ndescription = \"d\"\nverb = [\"seat\", \"offered\"]\nreach = \"host\"\n";
    put(d.path(), "registry/offered.toml", &rows);
    run_git(d.path(), &["commit", "-qam", "a later tool row"]);
    let (_, said, err) = offered(d.path(), &[]);
    assert!(!said.contains("later"), "{said}");
    assert_eq!(err, "", "{err}");
    let out = seat(d.path(), None, &["bind", "--role", "offering"]);
    assert!(out.status.success());
    let (_, said, _) = offered(d.path(), &[]);
    assert!(said.contains("later\tseat offered\thost"), "{said}");
}
