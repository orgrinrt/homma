//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The capture's own copy of a transcript: brought current from the live file,
//! and read in its place, so what the live file lost is read from the copy.

use serde_json::json;

use super::*;
use crate::cmd::capture::copy::{heal, keep};
use crate::cmd::capture::store::scan;
use crate::cmd::capture::transcript::{Happened, read};

const T0: &str = "2026-09-24T10:00:00Z";
const T1: &str = "2026-09-24T11:00:00Z";
const T2: &str = "2026-09-24T12:00:00Z";

fn said(text: &str) -> Vec<String> {
    read(text)
        .expect("reads")
        .events
        .into_iter()
        .map(|e| {
            match e.what {
                Happened::Said(w) => w,
                other => panic!("not said: {other:?}"),
            }
        })
        .collect()
}

#[test]
fn with_no_copy_the_copy_is_the_live_file() {
    let live = lines(&[typed("a", T0, "one"), typed("b", T1, "two")]);
    let h = heal("", &live);
    assert_eq!(h.text, live);
    assert_eq!(h.restored, 0);
}

#[test]
fn a_file_that_only_grew_is_its_copy_again() {
    let copy = lines(&[typed("a", T0, "one")]);
    let live = lines(&[typed("a", T0, "one"), typed("b", T1, "two")]);
    let h = heal(&copy, &live);
    assert_eq!(h.text, live);
    assert_eq!(h.restored, 0);
    // And a file that has not moved is the copy as it was.
    let h = heal(&live, &live);
    assert_eq!(h.text, live);
    assert_eq!(h.restored, 0);
}

#[test]
fn a_file_that_lost_its_start_is_read_whole_from_the_copy() {
    let copy = lines(&[typed("a", T0, "one"), said_by_agent("x", T0, "reply")]);
    // The live file lost `a` and `x`, and went on.
    let live = lines(&[
        json!({"type": "assistant", "uuid": "y", "parentUuid": "x", "timestamp": T1,
               "message": {"content": [{"type": "text", "text": "more"}]}}),
        typed("b", T1, "two"),
    ]);
    let h = heal(&copy, &live);
    assert_eq!(h.restored, 2);
    assert_eq!(said(&h.text), ["one", "two"]);
    let t = read(&h.text).expect("reads");
    // Healed, nothing is cut: every line is there.
    assert!(!t.lost_start);
    assert_eq!(t.line_of("a"), Some(0));
    assert_eq!(t.line_of("b"), Some(3));
    // The control: the live file alone lost `one`, and is read as cut.
    assert_eq!(said(&live), ["two"]);
    assert!(read(&live).expect("reads").lost_start);
}

#[test]
fn a_capture_ending_on_a_line_the_live_file_lost_still_marks_where_it_ended() {
    let copy = lines(&[typed("a", T0, "one")]);
    let live = lines(&[
        json!({"type": "assistant", "uuid": "y", "parentUuid": "a", "timestamp": T1,
               "message": {"content": [{"type": "text", "text": "more"}]}}),
        typed("b", T1, "two"),
    ]);
    let dir = tempfile::tempdir().expect("a directory");
    std::fs::write(dir.path().join("x.md"), "---\nsource: s\nthrough: a\n---\n").unwrap();
    let healed = read(&heal(&copy, &live).text).expect("reads");
    let got = scan(dir.path(), "s", &healed).expect("not refused");
    assert_eq!(got.mark.map(|m| m.uuid), Some("a".to_string()));
    assert_eq!(got.passed, 0);
}

#[test]
fn lines_with_no_uuid_are_the_same_line_by_their_text_counted() {
    let snap = json!({"type": "file-history-snapshot", "messageId": "m"});
    let copy = lines(&[snap.clone(), snap.clone(), typed("a", T0, "one")]);
    // The live file holds one of the two and lost the rest.
    let live = lines(&[snap.clone(), typed("b", T1, "two")]);
    let h = heal(&copy, &live);
    assert_eq!(
        h.text,
        lines(&[snap.clone(), snap.clone(), typed("a", T0, "one"), typed("b", T1, "two")])
    );
    assert_eq!(h.restored, 2);
    // A third written later is a line of its own.
    let live = lines(&[snap.clone(), snap.clone(), typed("a", T0, "one"), snap.clone()]);
    let h = heal(&copy, &live);
    assert_eq!(h.text, live);
    assert_eq!(h.restored, 0);
}

#[test]
fn a_line_still_being_written_is_not_copied() {
    let whole = typed("a", T0, "one").to_string();
    let half = &typed("b", T1, "two").to_string()[.. 20];
    let h = heal("", &format!("{whole}\n{half}"));
    assert_eq!(h.text, format!("{whole}\n"));
}

#[test]
fn a_cut_write_and_its_whole_object_are_one_line() {
    let head = r#"{"parentUuid":"p0","message":{"content":[{"type":"text","text":"stops"#;
    let b = typed("b", T1, "two");
    let copy = format!("{}\n{head}{b}\n", typed("a", T0, "one"));
    // The live file holds the same line, and then the next.
    let live = format!(
        "{}\n{head}{b}\n{}\n",
        typed("a", T0, "one"),
        typed("c", T2, "three")
    );
    let h = heal(&copy, &live);
    assert_eq!(h.text, live);
    assert_eq!(h.restored, 0);
}

#[test]
fn the_copy_is_kept_per_session_and_written_only_when_it_moved() {
    let dir = tempfile::tempdir().expect("a directory");
    let d = dir.path().join("copies");
    let first = lines(&[typed("a", T0, "one")]);
    let h = keep(&d, "s", &first).expect("kept");
    assert_eq!(h.text, first);
    assert_eq!(std::fs::read_to_string(d.join("s.jsonl")).unwrap(), first);
    // The live file loses its start: the copy keeps it and reads it.
    let later = lines(&[typed("b", T1, "two")]);
    let h = keep(&d, "s", &later).expect("kept");
    assert_eq!(h.restored, 1);
    assert_eq!(said(&h.text), ["one", "two"]);
    assert_eq!(std::fs::read_to_string(d.join("s.jsonl")).unwrap(), h.text);
    // Another session's copy is its own.
    let h = keep(&d, "t", &later).expect("kept");
    assert_eq!(said(&h.text), ["two"]);
    // Nothing but the copies is left in the directory.
    let mut names: Vec<String> = std::fs::read_dir(&d)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names, ["s.jsonl", "t.jsonl"]);
}
