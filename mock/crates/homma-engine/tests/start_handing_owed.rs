//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Handing a failure on where the program does not take it: kept owed, handed first at the next
//! start, bounded by `[start] file_seconds`, and one hander at a time under the hand-on lock.

mod support;

use std::path::Path;

use support::handing::{
    Held,
    Own,
    TAKES,
    TAKES_ON_GO,
    bare,
    filed,
    flaky,
    lines,
    owed,
    owed_ids,
    seed_owed,
    start,
    started,
    took,
    took_ids,
    with_file,
};
use support::start::{said, spawned};
use support::steps::verb;

/// What the steps' process and the start said, on the lines `wait` prints and the start printed.
fn text(out: &std::process::Output) -> String {
    support::seats::text(out)
}

fn create(root: &Path, name: &str) {
    std::fs::write(root.join(name), "").unwrap();
}

// Mutation: a failure the program refuses and that is not written to the file of failures owed is
// lost, which fails the second assertion; one handed with no refusal line fails the third; a hander
// that goes on to the next failure after one the program did not take, which a refusal that is
// rotated to the end of the file shows, runs the program a second time and fails the first.
#[test]
fn handing_a_program_that_exits_1_keeps_the_failure_owed_and_says_so_in_the_closing_line() {
    let d = with_file(&[flaky("flaky", "")], "", TAKES_ON_GO);
    let root = d.path();
    seed_owed(root, &[
        ("rehearsal:one", "owed"),
        ("rehearsal:two", "owed"),
    ]);
    let out = started(root, "startup");
    assert_eq!(
        lines(&root.join("refused.log")),
        ["rehearsal:one", "rehearsal:one"],
        "each hander, the start's own part and the steps' process, tries the first once and ends there"
    );
    assert_eq!(owed_ids(root), [
        "rehearsal:one",
        "rehearsal:two",
        "step:flaky"
    ]);
    assert!(
        text(&out)
            .lines()
            .any(|l| l.contains("step:flaky") && l.contains("owed")),
        "the steps' process says so in its line for the run: {}",
        said(&out)
    );
    assert!(filed(root).is_empty(), "a refused failure is not handed");
}

// Mutation: a start that hands the fresh failures before the owed ones reverses the order of the
// log; one that hands an owed failure only where its kind still fails leaves the first assertion
// short; one that does not take it out once taken hands it at every start, which fails the last.
#[test]
fn handing_every_later_start_hands_the_failures_owed_first_whether_or_not_the_kind_still_fails() {
    let d = with_file(&[flaky("flaky", "")], "", TAKES_ON_GO);
    let root = d.path();
    seed_owed(root, &[("rehearsal:old", "an older line")]);
    started(root, "startup");
    assert_eq!(owed_ids(root), ["rehearsal:old", "step:flaky"]);
    create(root, "take");
    create(root, "ok");
    started(root, "startup");
    let ids = took_ids(root);
    assert_eq!(
        ids,
        ["rehearsal:old", "step:flaky"],
        "the owed first, in the order kept"
    );
    assert!(owed_ids(root).is_empty(), "each taken out once taken");
    assert_eq!(
        filed(root),
        ["rehearsal:old"],
        "the step passed and left the file"
    );
    started(root, "startup");
    assert_eq!(took_ids(root).len(), 2, "nothing handed twice");
}

// Mutation: a program not found that is not read as a refusal makes the failure lost, which fails
// the first assertion.
#[test]
fn handing_a_program_that_is_not_found_keeps_every_failure_of_the_start_owed() {
    let d = with_file(&[flaky("one", ""), flaky("two", "")], "", TAKES);
    let root = d.path();
    std::fs::remove_file(root.join("scripts/file-it")).unwrap();
    started(root, "startup");
    assert_eq!(owed_ids(root), ["step:one", "step:two"]);
    assert!(filed(root).is_empty());
}

// Mutation: a budget given whole to each run lets twenty owed failures hold the start twenty
// budgets, which fails the count of runs; a hander that goes on past a failure the program did not
// take, with the next, makes two runs; a program ended without its group leaves the pid alive.
#[test]
fn handing_ends_a_program_at_the_budget_with_its_group_and_runs_it_once_over_twenty_owed() {
    let d = bare(
        "file_seconds = 1\n",
        "echo run >> runs.log\nsleep 300 &\necho $! > pid\ncat /proc/$!/stat > alive\nwait",
    );
    let root = d.path();
    let entries: Vec<(String, String)> = (0 .. 20)
        .map(|n| (format!("x{n:02}"), "owed".into()))
        .collect();
    let refs: Vec<(&str, &str)> = entries
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();
    seed_owed(root, &refs);
    let out = start(root, "startup");
    assert_eq!(
        lines(&root.join("runs.log")),
        ["run"],
        "one run, whatever is owed"
    );
    assert_eq!(owed_ids(root).len(), 20, "every failure stays owed");
    assert!(
        text(&out).contains("x00") && text(&out).contains("owed"),
        "{}",
        said(&out)
    );
    let pid: u32 = std::fs::read_to_string(root.join("pid"))
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    // The program read the process's state while it ran, so `/proc` answers here and a state read
    // after the end that finds no file is a process gone and not a path that never held one.
    let alive = std::fs::read_to_string(root.join("alive")).unwrap_or_default();
    let ended = |s: &str| s.rsplit(") ").next().is_some_and(|r| r.starts_with('Z'));
    let gone = match std::fs::read_to_string(format!("/proc/{pid}/stat")) {
        Ok(state) => ended(&state),
        Err(_) => alive.starts_with(&format!("{pid} (")),
    };
    if !gone {
        // End what the program started, by its number alone, so a failure leaves nothing running.
        let _ = std::process::Command::new("kill")
            .args(["-KILL", &pid.to_string()])
            .status();
    }
    assert!(gone, "the group of the program was ended with it");
}

// Mutation: a hander that waits on the lock, or takes it blocking, waits for the program of the
// holder and runs its own after, which fails the count of runs; one that hands without it hands
// nothing to the file and fails the owed assertion.
#[test]
fn handing_with_the_lock_held_a_start_hands_nothing_writes_its_failures_owed_and_says_so() {
    let d = bare("", TAKES);
    let root = d.path();
    let held = Held::of(root);
    let out = support::start::run(root, &[], "{\"source\":\"startup\"}", &[]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(took(root).is_empty());
    assert_eq!(owed_ids(root), ["FIXTURE_REGION"]);
    assert!(text(&out).contains("hand-on lock"), "{}", said(&out));
    drop(held);
    support::start::run(root, &[], "{\"source\":\"resume\"}", &[(
        "FIXTURE_REGION",
        "north",
    )]);
    assert_eq!(
        took_ids(root),
        ["FIXTURE_REGION"],
        "the next hander hands it"
    );
    assert!(owed_ids(root).is_empty());
}

// Mutation: failures of one kind pushed twice into the file are handed twice, which fails the
// count of the entries and of the log; the earlier line kept in place of the later fails the line.
#[test]
fn handing_an_owed_and_a_fresh_failure_of_one_kind_are_handed_as_one_with_the_later_line() {
    let d = with_file(&[flaky("flaky", "")], "", TAKES);
    let root = d.path();
    seed_owed(root, &[("step:flaky", "the old line")]);
    let held = Held::of(root);
    started(root, "startup");
    let kinds: Vec<_> = owed(root)
        .into_iter()
        .filter(|(id, ..)| id == "step:flaky")
        .collect();
    assert_eq!(kinds.len(), 1, "one entry: {kinds:?}");
    assert!(kinds[0].1.contains("`flaky`"), "the later line: {kinds:?}");
    drop(held);
    support::start::run(root, &[], "{\"source\":\"resume\"}", &[(
        "FIXTURE_REGION",
        "north",
    )]);
    let got = took(root);
    assert_eq!(got.len(), 1, "handed once: {got:?}");
    assert!(got[0].contains("`flaky`"), "with the later line: {got:?}");
}

// Mutation: a pass seen where the lock is not held and written nowhere leaves the id in the file,
// which fails the last assertion; one the holder applies before it writes its own leaves a kind
// that failed before the pass handed once and kept, which fails the second.
#[test]
fn handing_a_pass_seen_without_the_lock_is_written_beside_the_owed_failures_and_applied_by_the_holder()
 {
    let d = with_file(&[flaky("flaky", "")], "", TAKES);
    let root = d.path();
    let held = Held::of(root);
    started(root, "startup");
    assert_eq!(owed_ids(root), ["step:flaky"], "the failure, owed");
    create(root, "ok");
    started(root, "startup");
    let marks = owed(root);
    assert!(
        marks
            .iter()
            .any(|(id, _, passed)| id == "step:flaky" && *passed),
        "{marks:?}"
    );
    drop(held);
    support::start::run(root, &[], "{\"source\":\"resume\"}", &[(
        "FIXTURE_REGION",
        "north",
    )]);
    assert_eq!(
        took_ids(root),
        ["step:flaky"],
        "handed once, as it was seen failing"
    );
    assert!(
        filed(root).is_empty(),
        "taken out once its own write of the kind is done"
    );
    assert!(owed(root).is_empty());
    std::fs::remove_file(root.join("ok")).unwrap();
    started(root, "startup");
    assert_eq!(
        took_ids(root),
        ["step:flaky", "step:flaky"],
        "a kind that passed is handed anew"
    );
}

// Mutation: a pass of a kind that was never handed written to the file of failures owed grows it
// at every start, which fails the assertion that the file is not there.
#[test]
fn handing_a_pass_of_a_kind_nobody_holds_writes_nothing() {
    let d = with_file(&[flaky("flaky", "")], "", TAKES);
    let root = d.path();
    create(root, "ok");
    let held = Held::of(root);
    started(root, "startup");
    started(root, "startup");
    drop(held);
    assert!(!support::handing::owed_path(root).exists());
}

// Two handers at once over one owed failure: a start's own part holds the lock inside its program,
// and the steps' process of the tree, run by hand meanwhile, finds the lock held, hands nothing and
// says so; the failure is handed once. The program waits for a file `go`, which the guard also
// creates where an assertion fails, so no process of the test outlives it.
#[test]
fn handing_two_handers_at_once_hand_one_owed_failure_once() {
    let program = "echo run >> runs.log\nwhile [ ! -e go ]; do sleep 0.05; done\nprintf '%s|%s\\n' \"$1\" \"$2\" >> filed.log";
    let d = bare("file_seconds = 60\n", program);
    let root = d.path();
    seed_owed(root, &[("x", "owed")]);
    let mut child = Own(spawned(root, &[]), root.join("go"));
    {
        use std::io::Write;
        let mut input = child.0.stdin.take().unwrap();
        input.write_all(b"{\"source\":\"startup\"}").unwrap();
    }
    assert!(
        support::steps::within(30, || lines(&root.join("runs.log")).len() == 1),
        "the first hander is in its program"
    );
    let second = verb(root, &["run"]);
    assert_eq!(second.status.code(), Some(0), "{}", said(&second));
    assert_eq!(
        lines(&root.join("runs.log")).len(),
        1,
        "the second did not run the program"
    );
    create(root, "go");
    let status = child.0.wait().unwrap();
    assert!(status.success(), "{status:?}");
    let ids = took_ids(root);
    assert_eq!(ids.iter().filter(|i| *i == "x").count(), 1, "once: {ids:?}");
}
