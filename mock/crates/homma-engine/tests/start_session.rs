//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The session's id in the start record: written from the payload's field `[start] session_field`
//! names by every start that carries it, in place of the one before, and left as it was by a payload
//! that lacks it.

mod support;

use std::path::Path;

use support::start::{TABLE, content, record, run, said};

/// The `[start]` table with the payload's field of the session's id named.
fn table() -> String {
    format!("{TABLE}session_field = \"session_id\"\n")
}

/// A start with `payload` on its input, which must exit 0.
fn go(root: &Path, payload: &str) {
    let out = run(root, &[], payload, &[]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
}

/// The session's id the record of the tree holds.
fn session(root: &Path) -> Option<String> {
    record(root).and_then(|r| {
        r.get("session")
            .and_then(toml::Value::as_str)
            .map(str::to_string)
    })
}

#[test]
fn the_session_id_is_written_by_a_start_that_binds_and_by_one_that_keeps_the_binding() {
    // Mutation: the id written by a start that binds alone, or by one that keeps the binding alone,
    // or the earlier id kept where a later one is carried; each fails an assertion below.
    let d = content(&table(), "");
    go(d.path(), r#"{"source":"startup","session_id":"s-1"}"#);
    assert_eq!(session(d.path()).as_deref(), Some("s-1"));
    go(d.path(), r#"{"source":"resume","session_id":"s-2"}"#);
    assert_eq!(session(d.path()).as_deref(), Some("s-2"));
    go(d.path(), r#"{"source":"startup","session_id":"s-3"}"#);
    assert_eq!(session(d.path()).as_deref(), Some("s-3"));
}

#[test]
fn a_payload_lacking_the_session_field_leaves_the_id_as_it_was_and_refuses_nothing() {
    // Mutation: a start that binds beginning the record afresh with no id, or a payload without the
    // field refused, or an id that is no text written as an empty one.
    let d = content(&table(), "");
    go(d.path(), r#"{"source":"startup","session_id":"s-1"}"#);
    go(d.path(), r#"{"source":"resume"}"#);
    assert_eq!(session(d.path()).as_deref(), Some("s-1"));
    go(d.path(), r#"{"source":"startup"}"#);
    assert_eq!(session(d.path()).as_deref(), Some("s-1"));
    go(d.path(), r#"{"source":"resume","session_id":7}"#);
    assert_eq!(session(d.path()).as_deref(), Some("s-1"));
}

#[test]
fn with_the_session_field_unset_no_session_id_is_written() {
    // Mutation: a default field name, which writes the id where the key is unset.
    let d = content(TABLE, "");
    go(d.path(), r#"{"source":"startup","session_id":"s-1"}"#);
    assert_eq!(session(d.path()), None);
}

#[test]
fn a_session_id_is_written_where_the_source_field_is_unset() {
    // Mutation: the payload read only where `[start] source_field` is set, so no id is found.
    let d = content("[start]\nsession_field = \"session_id\"\n", "");
    go(d.path(), r#"{"session_id":"s-9"}"#);
    assert_eq!(session(d.path()).as_deref(), Some("s-9"));
}
