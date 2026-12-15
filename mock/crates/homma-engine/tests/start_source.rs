//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma start`: the payload and its source, which sources bind, and the refusals of a payload.

mod support;

use support::seats::{record as binding, text};
use support::start::{TABLE, at, bound, by_hand, content, run, said, sources, word};

#[test]
fn a_source_is_read_from_the_payload_s_field_and_a_listed_one_binds() {
    let d = content(TABLE, "");
    let out = at(d.path(), "startup");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(bound(d.path()), "a source `binds` names binds");
    assert_eq!(sources(d.path()), ["startup"]);
}

#[test]
fn the_field_is_the_one_the_table_names() {
    let table = TABLE.replace("\"source\"", "\"how\"");
    let d = content(&table, "");
    let out = run(
        d.path(),
        &[],
        "{\"how\":\"startup\",\"source\":\"resume\"}",
        &[],
    );
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(sources(d.path()), ["startup"]);
}

#[test]
fn a_start_by_hand_has_no_source_and_binds() {
    let d = content(TABLE, "");
    let out = by_hand(d.path());
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(bound(d.path()));
    assert!(
        sources(d.path()).is_empty(),
        "a start by hand names no source"
    );
}

#[test]
fn a_source_outside_binds_binds_nothing_and_adds_itself() {
    let d = content(TABLE, "");
    let out = at(d.path(), "resume");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(
        !bound(d.path()),
        "a source `binds` does not name binds nothing"
    );
    assert_eq!(sources(d.path()), ["resume"]);
}

#[test]
fn a_source_outside_binds_keeps_the_binding_there_is() {
    let d = content(TABLE, "");
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    let before = binding(d.path()).unwrap();
    let out = at(d.path(), "resume");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(
        binding(d.path()).unwrap(),
        before,
        "the binding is as it was"
    );
    assert_eq!(sources(d.path()), ["startup", "resume"]);
}

#[test]
fn with_binds_unset_every_source_binds() {
    let table = TABLE.replace("binds = [\"startup\"]\n", "");
    let d = content(&table, "");
    for source in ["startup", "resume", "clear"] {
        let out = at(d.path(), source);
        assert_eq!(out.status.code(), Some(0), "{source}: {}", said(&out));
        assert!(bound(d.path()), "{source} binds where `binds` is unset");
    }
}

#[test]
fn a_payload_that_is_no_object_refuses_the_verb_naming_the_field() {
    for payload in ["[\"startup\"]", "\"startup\"", "7", "{\"source\":", "startup"] {
        let d = content(TABLE, "");
        let out = run(d.path(), &[], payload, &[]);
        assert_eq!(out.status.code(), Some(1), "{payload}: {}", said(&out));
        let said = text(&out);
        assert_eq!(said.lines().count(), 1, "{payload}: {said}");
        assert!(said.contains("source"), "{payload}: {said}");
        assert!(!bound(d.path()), "{payload}: nothing is bound");
    }
}

#[test]
fn a_payload_that_lacks_the_field_refuses_the_verb_naming_it() {
    let d = content(TABLE, "");
    let out = run(d.path(), &[], "{\"other\":\"startup\"}", &[]);
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    assert_eq!(text(&out).lines().count(), 1, "{}", said(&out));
    assert!(text(&out).contains("source"), "{}", said(&out));
}

#[test]
fn a_source_that_is_no_text_refuses_the_verb_naming_the_field() {
    let d = content(TABLE, "");
    let out = run(d.path(), &[], "{\"source\":7}", &[]);
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    assert!(text(&out).contains("source"), "{}", said(&out));
}

#[test]
fn a_source_the_sources_do_not_list_refuses_the_start_naming_the_word() {
    let d = content(TABLE, "");
    let out = at(d.path(), "renamed");
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    let said = text(&out);
    assert_eq!(said.lines().count(), 1, "{said}");
    assert!(said.contains("renamed"), "{said}");
    assert!(!bound(d.path()), "nothing is bound");
    assert_eq!(word(d.path(), "refused").as_deref(), Some("payload"));
}

#[test]
fn with_sources_unset_any_source_is_taken_as_given() {
    let table = "[start]\nsource_field = \"source\"\n";
    let d = content(table, "");
    let out = at(d.path(), "renamed");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(bound(d.path()), "with `binds` unset every source binds");
    assert_eq!(sources(d.path()), ["renamed"]);
}

#[test]
fn with_the_source_field_unset_no_payload_is_read_and_the_start_has_no_source() {
    let d = content("[start]\n", "");
    let out = run(d.path(), &[], "not json at all", &[]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(bound(d.path()));
    assert!(sources(d.path()).is_empty());
}
