//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma start`: what a start writes into its record, every refusal of it, the surface written
//! and checked, and the record across later starts.

mod support;

use std::path::Path;

use support::seats::{put, record as binding, text};
use support::start::{
    PROMPT_TABLE,
    TABLE,
    UNSET,
    asks,
    at,
    bound,
    by_hand,
    content,
    edit_record,
    prompt,
    record,
    run,
    said,
    sources,
    without_a_role,
    word,
};
use support::surface::user;

/// A refused payload, a layer that does not read, and a bind refused: each over a fixture that
/// would otherwise bind.
fn refusals() -> [(
    &'static str,
    &'static str,
    fn(&Path) -> std::process::Output,
); 3] {
    [
        ("config", "a layer that does not read", |root| {
            put(root, "homma.local.toml", "[session\n");
            at(root, "startup")
        }),
        ("payload", "a payload that is no object", |root| {
            run(root, &[], "[1]", &[])
        }),
        ("bind", "a row file off the head", |root| {
            let file = root.join("registry/classes.toml");
            let mut rows = std::fs::read_to_string(&file).unwrap();
            rows.push_str("\n# an edit not committed\n");
            std::fs::write(file, rows).unwrap();
            at(root, "startup")
        }),
    ]
}

#[test]
fn a_refused_config_payload_or_bind_exits_one() {
    for (_, what, refuse) in refusals() {
        let d = content(TABLE, "");
        let out = refuse(d.path());
        assert_eq!(out.status.code(), Some(1), "{what}: {}", said(&out));
        assert!(!text(&out).is_empty(), "{what}: a line is printed");
    }
}

#[test]
fn every_refusal_is_written_into_the_record_before_the_exit_and_the_start_no_longer_runs() {
    for (place, what, refuse) in refusals() {
        let d = content(TABLE, "");
        let out = refuse(d.path());
        assert_eq!(out.status.code(), Some(1), "{what}: {}", said(&out));
        assert_eq!(word(d.path(), "refused").as_deref(), Some(place), "{what}");
        let running = record(d.path()).and_then(|r| r.get("running").and_then(|v| v.as_bool()));
        assert_eq!(running, Some(false), "{what}: the mark is cleared");
    }
}

#[test]
fn a_start_that_is_not_refused_leaves_no_refusal_in_the_record() {
    let d = content(TABLE, "");
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(word(d.path(), "refused"), None);
    let r = record(d.path()).unwrap();
    assert_eq!(r.get("running").and_then(|v| v.as_bool()), Some(false));
}

/// The fixture whose seat asks the prompt for the field `ticket`, started at `startup` and its
/// prompt accepted by the verb.
fn accepted() -> tempfile::TempDir {
    let d = content(PROMPT_TABLE, "");
    asks(d.path(), &["ticket"]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    let out = prompt(d.path(), "ticket: t-1");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    d
}

#[test]
fn a_refusal_at_the_payload_adds_to_the_record_as_it_stood() {
    let d = accepted();
    let out = run(d.path(), &[], "[1]", &[]);
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    assert_eq!(word(d.path(), "refused").as_deref(), Some("payload"));
    let r = record(d.path()).unwrap();
    assert_eq!(
        r.get("accepted").and_then(|v| v.as_bool()),
        Some(true),
        "{r}"
    );
    assert_eq!(
        sources(d.path()),
        ["startup"],
        "the record was not begun afresh"
    );
}

#[test]
fn a_start_that_binds_begins_the_record_afresh_once_the_payload_is_read() {
    let d = accepted();
    edit_record(d.path(), |t| {
        t.insert("refused".into(), toml::Value::String("bind".into()));
    });
    let out = at(d.path(), "startup");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let r = record(d.path()).unwrap();
    assert_eq!(r.get("accepted"), None, "the accepted prompt is gone: {r}");
    assert_eq!(r.get("fields"), None, "{r}");
    assert_eq!(word(d.path(), "refused"), None);
    assert_eq!(sources(d.path()), ["startup"]);
}

#[test]
fn a_start_that_binds_begins_the_record_afresh_though_it_finds_no_role() {
    let d = accepted();
    without_a_role(d.path());
    let out = at(d.path(), "startup");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(!bound(d.path()), "no role is found");
    let r = record(d.path()).unwrap();
    assert_eq!(r.get("accepted"), None, "afresh: {r}");
    assert_eq!(sources(d.path()), ["startup"]);
}

#[test]
fn a_start_that_keeps_the_binding_keeps_the_record_and_adds_its_source() {
    let d = accepted();
    let out = at(d.path(), "resume");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let r = record(d.path()).unwrap();
    assert_eq!(
        r.get("accepted").and_then(|v| v.as_bool()),
        Some(true),
        "{r}"
    );
    assert_eq!(
        r.get("fields")
            .and_then(|f| f.get("ticket"))
            .and_then(|v| v.as_str()),
        Some("t-1"),
        "{r}"
    );
    assert_eq!(sources(d.path()), ["startup", "resume"]);
}

#[test]
fn a_failure_stays_in_the_record_across_a_start_that_keeps_the_binding() {
    let d = content(TABLE, "");
    let out = run(d.path(), &[], "{\"source\":\"startup\"}", &[(
        "FIXTURE_TOKEN",
        UNSET,
    )]);
    assert_eq!(out.status.code(), Some(2), "{}", said(&out));
    let stopped = record(d.path()).unwrap().get("stopped").cloned();
    assert!(stopped.is_some(), "the start stopped");
    let out = at(d.path(), "resume");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(record(d.path()).unwrap().get("stopped").cloned(), stopped);
    // The control: a start that binds begins the record afresh.
    let out = at(d.path(), "startup");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(record(d.path()).unwrap().get("stopped"), None);
}

#[test]
fn the_surface_is_written_and_checked_for_the_bound_seat() {
    let d = content(TABLE, "");
    let out = at(d.path(), "startup");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let settings = user(d.path());
    assert_eq!(
        settings["effort"], "deep",
        "the seat's value is written: {settings}"
    );
    let said = text(&out);
    assert!(
        said.lines()
            .any(|l| l.contains("FIXTURE_REGION") && l.contains("missing")),
        "the check ran and reported the miss: {said}"
    );
}

#[test]
fn a_stopping_miss_stops_the_start_with_exit_two_its_one_line_and_a_record_that_says_so() {
    let d = content(TABLE, "");
    let out = run(d.path(), &[], "{\"source\":\"startup\"}", &[(
        "FIXTURE_TOKEN",
        UNSET,
    )]);
    assert_eq!(out.status.code(), Some(2), "{}", said(&out));
    let said = text(&out);
    assert!(
        said.lines()
            .any(|l| l.starts_with("set ") && l.contains("FIXTURE_TOKEN")),
        "{said}"
    );
    let r = record(d.path()).unwrap();
    let stopped = r.get("stopped").expect("the record says the start stopped");
    let line = stopped.get("line").and_then(|v| v.as_str()).unwrap();
    assert!(
        line.starts_with("set ") && line.contains("FIXTURE_TOKEN"),
        "{line}"
    );
    assert_eq!(stopped.get("step"), None, "no step made the stop");
    assert_eq!(r.get("running").and_then(|v| v.as_bool()), Some(false));
}

#[test]
fn a_session_with_no_binding_gets_the_surface_verbs_as_for_one() {
    let d = content(TABLE, "");
    without_a_role(d.path());
    let out = by_hand(d.path());
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(!bound(d.path()));
    assert_eq!(binding(d.path()), None);
    let record = record(d.path()).unwrap();
    assert_eq!(record.get("refused"), None, "nothing is refused: {record}");
    assert_eq!(record.get("stopped"), None, "{record}");
}
