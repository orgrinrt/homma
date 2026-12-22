//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use super::{Failure, Files, State, drift_kind, is_drift, is_miss, step_kind};

/// The files of a fixture directory.
fn files(dir: &std::path::Path) -> Files {
    Files {
        record: dir.join("start.toml"),
        filed:  dir.join("start-filed"),
        owed:   dir.join("start-owed.toml"),
        lock:   dir.join("start-hand-on.lock"),
        notes:  std::sync::Mutex::new(Vec::new()),
    }
}

fn failure(id: &str, line: &str) -> Failure {
    Failure {
        id:   id.to_string(),
        line: line.to_string(),
    }
}

// Mutation: a change that reads the files outside the record's lock loses one thread's addition to
// the other's write, which fails the count of the ids; one that writes the ids of its own alone
// loses every removal of the other, which fails the second assertion. Two threads of this process
// stand for two handers, since the lock is the system's lock on a file, held per open file.
#[test]
fn filing_two_writers_never_lose_each_others_write_or_removal() {
    let dir = tempfile::tempdir().unwrap();
    let files = files(dir.path());
    files
        .change(|s| s.filed.extend((0 .. 20).map(|n| format!("old{n}"))))
        .unwrap();
    std::thread::scope(|scope| {
        scope.spawn(|| {
            for n in 0 .. 40 {
                files.change(|s| s.filed.push(format!("add{n}"))).unwrap();
            }
        });
        scope.spawn(|| {
            for n in 0 .. 20 {
                files
                    .change(|s| s.filed.retain(|i| *i != format!("old{n}")))
                    .unwrap();
            }
        });
    });
    let state = files.read().unwrap();
    assert_eq!(
        state.filed.iter().filter(|i| i.starts_with("add")).count(),
        40
    );
    assert!(
        state.filed.iter().all(|i| !i.starts_with("old")),
        "{:?}",
        state.filed
    );
}

// Mutation: a failure pushed where an unpassed one of its kind is owed adds a second entry, which
// fails the first count; one merged across a pass hands a kind that passed in between as one, which
// fails the second.
#[test]
fn filing_a_failure_merges_into_one_owed_with_no_pass_after_it_and_not_across_one() {
    let mut state = State::default();
    state.fail(failure("k", "first"), "t1");
    state.fail(failure("k", "later"), "t2");
    assert_eq!(state.owed.owed.len(), 1);
    assert_eq!(state.owed.owed[0].line, "later");
    assert_eq!(state.owed.owed[0].seen, "t1", "first seen is kept");
    state.pass("k".to_string(), "t3");
    state.fail(failure("k", "again"), "t4");
    assert_eq!(
        state.owed.owed.len(),
        3,
        "a failure after a pass is a failure of its own"
    );
}

// Mutation: a pass kept for a kind nobody holds grows the file at every start, which fails the
// first assertion; a second pass kept after a pass grows it at every start, which fails the second.
#[test]
fn filing_a_pass_is_kept_only_for_a_kind_held_or_owed_and_once() {
    let mut state = State::default();
    state.pass("none".to_string(), "t");
    assert!(state.owed.owed.is_empty());
    state.filed.push("held".to_string());
    state.pass("held".to_string(), "t");
    state.pass("held".to_string(), "t");
    assert_eq!(state.owed.owed.len(), 1);
}

// Mutation: a pass applied after the failures that follow it leaves a kind that failed again handed
// no more; one applied before the failure before it leaves the id in the file.
#[test]
fn filing_entries_are_applied_in_the_order_seen() {
    let mut state = State::default();
    state.fail(failure("k", "one"), "t1");
    state.filed.push("k".to_string());
    state.pass("k".to_string(), "t2");
    state.fail(failure("k", "two"), "t3");
    let next = state.next().expect("the failure after the pass is handed");
    assert_eq!(next.line, "two");
    assert!(state.filed.is_empty(), "the pass took the id out first");
}

// Mutation: a failure of a kind the file holds handed again fails the first assertion.
#[test]
fn filing_a_failure_of_a_kind_already_handed_is_dropped_and_not_handed() {
    let mut state = State::default();
    state.filed.push("k".to_string());
    state.fail(failure("k", "one"), "t1");
    assert!(state.next().is_none());
    assert!(state.owed.owed.is_empty());
}

#[test]
fn filing_a_miss_is_the_kind_with_no_word_leading_its_id() {
    // Mutation: a prefix left out of the list reads that kind's pass as a miss's.
    assert!(is_miss("FIXTURE_REGION") && is_miss("a.b"));
    assert!(!is_miss(&step_kind("a")));
    assert!(!is_miss("drift:row:place"));
    assert!(!is_miss("rehearsal:session"));
}

#[test]
fn filing_a_removal_is_the_kind_led_by_removal_and_its_row_s_id_and_no_miss() {
    // Mutation: the removal's word left out of the leading words reads a removal's pass as a miss's;
    // a kind made of the id alone fails the first assertion.
    assert_eq!(super::removal_kind("tidy"), "removal:tidy");
    assert!(!is_miss(&super::removal_kind("tidy")));
}

// Mutation: a kind that leaves out its place, or a test of a drift that reads any id as one, fails
// the first assertion or the second.
#[test]
fn filing_a_drift_kind_names_its_row_and_its_place_and_is_told_from_the_others() {
    let kind = drift_kind("FIXTURE_REGION", "env_dialog");
    assert_eq!(kind, "drift:FIXTURE_REGION:env_dialog");
    assert_ne!(kind, drift_kind("FIXTURE_REGION", "user_settings"));
    assert!(is_drift(&kind) && !is_miss(&kind));
    assert!(!is_drift("FIXTURE_REGION") && !is_drift(&step_kind("a")));
}

// Mutation: a file that does not read refused where it is replaced fails the start that finds it,
// which fails the unwrap; one replaced without saying so leaves no note.
#[test]
fn filing_a_file_of_failures_owed_that_does_not_read_is_replaced_and_said_so() {
    let dir = tempfile::tempdir().unwrap();
    let files = files(dir.path());
    std::fs::write(&files.owed, "owed = 7\n").unwrap();
    files.change(|s| s.fail(failure("k", "line"), "t")).unwrap();
    let notes = files.take_notes();
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(notes[0].contains("does not read"), "{notes:?}");
    assert_eq!(files.read().unwrap().owed.owed.len(), 1);
}
