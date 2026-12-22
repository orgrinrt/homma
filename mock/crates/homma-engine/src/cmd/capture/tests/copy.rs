//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The capture's own copy of a transcript: brought current from the live file,
//! and read in its place, so what the live file lost is read from the copy.

use std::time::Duration;

use serde_json::json;

use super::*;
use crate::cmd::capture::copy::{Healed, Kept, LOCK_WAIT, heal};

/// The copy of `session` in `dir` brought current from `live`, under its lock,
/// as one run does it.
fn keep(dir: &std::path::Path, session: &str, live: &str) -> anyhow::Result<Healed> {
    Kept::take(dir, session, LOCK_WAIT)?.heal(live)
}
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
fn a_copy_holding_lines_gains_only_the_complete_ones() {
    let a = typed("a", T0, "one").to_string();
    let b = typed("b", T1, "two").to_string();
    let half = &typed("c", T2, "three").to_string()[.. 20];
    let h = heal(&format!("{a}\n"), &format!("{a}\n{b}\n{half}"));
    assert_eq!(h.text, format!("{a}\n{b}\n"));
    assert_eq!(h.restored, 0);
    // And once the line is whole, it is gained.
    let c = typed("c", T2, "three").to_string();
    let h = heal(&h.text, &format!("{a}\n{b}\n{c}\n"));
    assert_eq!(h.text, format!("{a}\n{b}\n{c}\n"));
}

#[test]
fn a_cut_write_is_the_same_line_by_its_text() {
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
    // Nothing but the copies, their lock files and the ignore file is left in
    // the directory: no temporary file.
    assert_eq!(names(&d), [
        ".gitignore",
        "s.jsonl",
        "s.jsonl.lock",
        "t.jsonl",
        "t.jsonl.lock"
    ]);
    // A copy that does not move is not written: its stamp is left as it was.
    let old = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(3600);
    let set_old = || {
        std::fs::File::options()
            .write(true)
            .open(d.join("s.jsonl"))
            .unwrap()
            .set_modified(old)
            .unwrap();
    };
    let stamp = || {
        std::fs::metadata(d.join("s.jsonl"))
            .unwrap()
            .modified()
            .unwrap()
    };
    set_old();
    keep(&d, "s", &later).expect("kept");
    assert_eq!(stamp(), old, "written though nothing moved");
    // The control: one that moves is written.
    keep(
        &d,
        "s",
        &lines(&[typed("b", T1, "two"), typed("c", T2, "three")]),
    )
    .expect("kept");
    assert_ne!(stamp(), old, "not written though it moved");
}

fn names(d: &std::path::Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(d)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn the_copies_directory_homma_makes_keeps_itself_out_of_git() {
    let dir = tempfile::tempdir().expect("a directory");
    let d = dir.path().join("deep/copies");
    keep(&d, "s", &lines(&[typed("a", T0, "one")])).expect("kept");
    assert_eq!(
        std::fs::read_to_string(d.join(".gitignore")).unwrap(),
        "*\n"
    );
    // The control: a directory somebody else made is theirs, and gets none.
    let theirs = dir.path().join("theirs");
    std::fs::create_dir_all(&theirs).unwrap();
    keep(&theirs, "s", &lines(&[typed("a", T0, "one")])).expect("kept");
    assert_eq!(names(&theirs), ["s.jsonl", "s.jsonl.lock"]);
    // Made whole and renamed into place: nothing of the making is left beside
    // it.
    assert_eq!(names(&dir.path().join("deep")), ["copies"]);
}

#[test]
fn a_held_lock_refuses_the_run_after_its_wait_and_leaves_the_copy() {
    let dir = tempfile::tempdir().expect("a directory");
    let d = dir.path();
    let first = lines(&[typed("a", T0, "one")]);
    keep(d, "s", &first).expect("kept");
    // Another run of the session, alive and holding it.
    let other = Kept::take(d, "s", Duration::ZERO).expect("the other run");
    let err = Kept::take(d, "s", Duration::from_millis(50))
        .map(|_| ())
        .expect_err("refused while another run holds it");
    assert!(format!("{err:#}").contains("s.jsonl.lock"), "{err:#}");
    assert_eq!(std::fs::read_to_string(d.join("s.jsonl")).unwrap(), first);
    // Another session's lock is not this one's. The takes that must succeed wait as a run does: a
    // process started meanwhile holds a copy of every open file until it runs its program, the
    // lock among them, so a lock let go is still held for a moment.
    Kept::take(d, "t", LOCK_WAIT).expect("its own lock");
    // The other run done, the session's next run goes on.
    drop(other);
    Kept::take(d, "s", LOCK_WAIT)
        .expect("free")
        .heal(&first)
        .expect("kept");
}

#[test]
fn a_lock_file_a_killed_run_left_blocks_no_later_run() {
    // A run killed while it held the lock, by a hook's timeout or a stopped
    // machine, leaves its lock file and no holder: the next run takes it at
    // once.
    let dir = tempfile::tempdir().expect("a directory");
    let d = dir.path();
    let first = lines(&[typed("a", T0, "one")]);
    std::fs::write(d.join("s.jsonl.lock"), "").unwrap();
    Kept::take(d, "s", Duration::ZERO)
        .expect("nobody holds it")
        .heal(&first)
        .expect("kept");
    assert_eq!(std::fs::read_to_string(d.join("s.jsonl")).unwrap(), first);
}

#[test]
fn runs_at_once_on_one_session_lose_no_line() {
    // Each run sees the file as it stood when it read it: the lines before, and
    // one line of its own. Every line any of them saw ends in the copy.
    let dir = tempfile::tempdir().expect("a directory");
    let d = dir.path().to_path_buf();
    let runs = 12;
    std::thread::scope(|s| {
        for n in 0 .. runs {
            let d = d.clone();
            s.spawn(move || {
                let mine = typed(&format!("u{n}"), T1, &format!("line {n}"));
                for _ in 0 .. 20 {
                    keep(&d, "s", &lines(&[typed("a", T0, "one"), mine.clone()])).expect("kept");
                }
            });
        }
    });
    let copy = std::fs::read_to_string(d.join("s.jsonl")).unwrap();
    let t = read(&copy).expect("reads");
    for n in 0 .. runs {
        assert!(
            t.line_of(&format!("u{n}")).is_some(),
            "line {n} lost: {copy}"
        );
    }
    // No temporary file is left, only the lock's file; the directory was there
    // before, so it has no ignore file of homma's.
    assert_eq!(names(&d), ["s.jsonl", "s.jsonl.lock"]);
}

#[test]
fn a_warning_is_said_once_and_a_new_one_again() {
    let dir = tempfile::tempdir().expect("a directory");
    let d = dir.path();
    let say = |session: &str, w: &[&str]| -> Vec<String> {
        let k = Kept::take(d, session, Duration::from_millis(50)).expect("taken");
        k.unsaid(w.iter().map(|s| s.to_string()).collect())
            .expect("noted")
    };
    assert_eq!(say("s", &["lacks 1 line", "line 2 dropped"]), [
        "lacks 1 line",
        "line 2 dropped"
    ]);
    assert_eq!(
        say("s", &["lacks 1 line", "line 2 dropped"]),
        Vec::<String>::new()
    );
    // A loss that grows is another warning.
    assert_eq!(say("s", &["lacks 2 lines", "line 2 dropped"]), [
        "lacks 2 lines"
    ]);
    // Another session has said nothing yet.
    assert_eq!(say("t", &["line 2 dropped"]), ["line 2 dropped"]);
}
