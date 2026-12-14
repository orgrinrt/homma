//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma start held`: whether the session's calls are held until its start has passed, answered
//! from the record alone, silent with exit 0 or one line with exit 2.

mod support;

use std::path::Path;

use support::seats::{put, text};
use support::start::{TABLE, at, by_hand, record_path, run, said, without_a_role};
use support::steps::{held, marks, ran, step, wait, waits_for_go, with_own};

/// `held` printed nothing and exited 0.
fn passes(root: &Path, what: &str) {
    let out = held(root);
    assert_eq!(out.status.code(), Some(0), "{what}: {}", said(&out));
    assert_eq!(text(&out), "", "{what}: nothing is printed");
}

/// `held` printed one line holding every word of `words` and exited 2.
fn holds(root: &Path, what: &str, words: &[&str]) {
    let out = held(root);
    assert_eq!(out.status.code(), Some(2), "{what}: {}", said(&out));
    let said = text(&out);
    assert_eq!(said.lines().count(), 1, "{what}: one line: {said}");
    for w in words {
        assert!(said.contains(w), "{what}: `{w}` in {said}");
    }
}

#[test]
fn the_calls_pass_for_a_passed_start() {
    let d = with_own(&[marks("a", "")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    passes(d.path(), "a passed start");
}

#[test]
fn the_calls_pass_for_a_start_that_bound_nothing_and_refused_nothing() {
    let d = with_own(&[marks("a", "")]);
    without_a_role(d.path());
    assert_eq!(by_hand(d.path()).status.code(), Some(0));
    passes(d.path(), "a session with no binding");
}

#[test]
fn the_calls_are_held_while_the_steps_run() {
    let d = with_own(&[waits_for_go("a", "")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    holds(d.path(), "steps run", &["homma start wait"]);
    let line = text(&held(d.path()));
    assert!(
        line.trim_end()
            .ends_with(&format!("`homma start wait --dir {}`", d.path().display())),
        "{line}"
    );
    std::fs::write(d.path().join("go"), "").unwrap();
    assert_eq!(wait(d.path()).status.code(), Some(0));
    passes(d.path(), "the steps ended");
    assert_eq!(ran(d.path()), ["go"]);
}

#[test]
fn the_calls_are_held_while_steps_wait_on_a_prompt_and_the_line_names_the_verb() {
    let d = with_own(&[marks("a", ""), marks("b", "prompt = true")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(3));
    holds(d.path(), "a prompt is waited for", &[
        "homma start prompt --text",
    ]);
}

#[test]
fn the_calls_are_held_for_a_failed_step_naming_it() {
    let d = with_own(&[step("a_broken", &["sh", "-c", "exit 1"], "")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(1));
    holds(d.path(), "a step failed", &["a_broken"]);
}

#[test]
fn the_calls_are_held_for_a_stopped_start_with_the_line_it_stopped_on() {
    let d = with_own(&[step("a", &["sh", "-c", "echo halt here; exit 2"], "")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(2));
    holds(d.path(), "the start stopped", &["halt here"]);
}

#[test]
fn the_calls_are_held_for_a_stopping_miss_of_the_surface() {
    let d = with_own(&[marks("a", "")]);
    let out = run(d.path(), &[], "{\"source\":\"startup\"}", &[(
        "FIXTURE_TOKEN",
        support::start::UNSET,
    )]);
    assert_eq!(out.status.code(), Some(2), "{}", said(&out));
    holds(d.path(), "a stopping miss", &["FIXTURE_TOKEN"]);
    // Nothing is left running that a step could still come from.
    assert_eq!(wait(d.path()).status.code(), Some(2));
    assert!(ran(d.path()).is_empty());
}

#[test]
fn the_calls_are_held_for_a_refused_config_payload_and_bind_and_no_step_runs() {
    type Refuse = fn(&Path) -> std::process::Output;
    let cases: [(&str, Refuse); 3] = [
        ("a layer that does not read", |root| {
            put(root, "homma.local.toml", "[session\n");
            at(root, "startup")
        }),
        ("a payload that is no object", |root| {
            run(root, &[], "[1]", &[])
        }),
        ("a row file off the head", |root| {
            let file = root.join("registry/classes.toml");
            let mut rows = std::fs::read_to_string(&file).unwrap();
            rows.push_str("\n# an edit not committed\n");
            std::fs::write(file, rows).unwrap();
            at(root, "startup")
        }),
    ];
    for (what, refuse) in cases {
        let d = with_own(&[marks("a", "")]);
        assert_eq!(refuse(d.path()).status.code(), Some(1), "{what}");
        holds(d.path(), what, &["refused"]);
        // Nothing is left running that a step could still come from.
        assert_eq!(wait(d.path()).status.code(), Some(2), "{what}");
        assert!(ran(d.path()).is_empty(), "{what}: no step ran");
    }
}

#[test]
fn the_calls_are_held_where_there_is_no_record_since_none_means_no_start_ran() {
    let d = with_own(&[marks("a", "")]);
    assert!(!record_path(d.path()).exists());
    holds(d.path(), "no record", &["no start"]);
}

#[test]
fn a_failure_stays_held_across_a_start_that_keeps_the_binding_and_a_start_that_binds_ends_it() {
    let d = with_own(&[
        step("a", &["sh", "-c", "[ -e fixed ]"], "when = [\"startup\"]"),
        marks("b", "when = [\"resume\"]"),
    ]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(1));
    holds(d.path(), "after the failure", &["`a`"]);
    assert_eq!(at(d.path(), "resume").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(1));
    holds(d.path(), "after a start that keeps the binding", &["`a`"]);
    std::fs::write(d.path().join("fixed"), "").unwrap();
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    passes(d.path(), "after a start that binds");
}

#[test]
fn held_reads_the_record_the_binding_digest_the_locks_and_the_call_and_nothing_else() {
    let d = with_own(&[marks("a", "")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    // The rows and the surface are gone; the tree's record and the digest of the binding record,
    // which is still as the start left it, answer alone.
    std::fs::remove_dir_all(d.path().join("registry")).unwrap();
    passes(d.path(), "the record and the binding's digest");
    // Mutation: a verb that reads no digest passes here. The binding record gone is a change of the
    // bytes the start named the digest of.
    std::fs::remove_file(d.path().join(".git/homma/seat.toml")).unwrap();
    holds(d.path(), "the binding record changed", &["bound again"]);
    // The control: a record with steps waiting on a prompt, the rows and the binding gone too.
    let d = with_own(&[marks("b", "prompt = true")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(3));
    std::fs::remove_dir_all(d.path().join("registry")).unwrap();
    std::fs::remove_file(d.path().join(".git/homma/seat.toml")).unwrap();
    holds(d.path(), "a record that waits on a prompt", &[
        "homma start prompt --text",
    ]);
}

// Mutation: a verb that lets the calls pass where the binding record cannot be read, the state a
// read that failed is taken for none, passes here and fails the exit.
#[test]
fn a_binding_record_that_is_there_and_cannot_be_read_holds_the_calls() {
    let d = with_own(&[marks("a", "")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    passes(d.path(), "the binding as the start left it");
    // A directory where the file was: it is there, and it does not read as a file.
    let file = d.path().join(".git/homma/seat.toml");
    std::fs::remove_file(&file).unwrap();
    std::fs::create_dir(&file).unwrap();
    holds(d.path(), "an unreadable binding record", &[
        "binding record does not read",
        "homma start --dir",
        "no repair passes",
    ]);
}

// Mutation: a verb that takes a start record with no binding for one the clone was bound again
// since says the clone was bound again from another tree, which fails the second assertion.
#[test]
fn a_start_record_that_names_no_binding_is_told_from_a_clone_bound_again_elsewhere() {
    let d = with_own(&[marks("a", "")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    support::start::edit_record(d.path(), |table| {
        table.remove("binding");
    });
    holds(d.path(), "a record naming no binding", &[
        "does not name",
        "homma start --dir",
        "no repair passes",
    ]);
    assert!(
        !text(&held(d.path())).contains("bound again"),
        "no other tree bound the clone"
    );
}

/// A passed start of one step whose record is then rewritten by `change`, the record's text going
/// in and the text it is left holding coming out.
fn rewritten(change: impl FnOnce(String) -> String) -> tempfile::TempDir {
    let d = with_own(&[marks("a", "")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    passes(d.path(), "before the record is rewritten");
    let path = record_path(d.path());
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, change(text)).unwrap();
    d
}

#[test]
fn a_record_of_another_form_holds_the_calls_and_says_it_does_not_read() {
    let d = rewritten(|_| "an earlier = \"form\"\n".to_string());
    holds(d.path(), "a record of another form", &["does not read"]);
}

#[test]
fn an_empty_record_holds_the_calls_and_says_it_does_not_read() {
    let d = rewritten(|_| String::new());
    holds(d.path(), "an empty record", &["does not read"]);
}

#[test]
fn a_record_with_an_outcome_word_it_does_not_know_holds_the_calls() {
    let d = rewritten(|text| {
        assert!(text.contains("outcome = \"passed\""), "{text}");
        text.replace("outcome = \"passed\"", "outcome = \"done\"")
    });
    holds(d.path(), "an unknown outcome word", &["does not read"]);
}

#[test]
fn a_record_broken_by_a_hand_edit_holds_the_calls() {
    let d = rewritten(|text| format!("{}\nrunning = tru", &text[.. text.len() / 2]));
    holds(d.path(), "a hand edit", &["does not read"]);
}

#[test]
fn a_start_that_keeps_the_binding_over_a_record_that_does_not_read_leaves_a_stop_until_one_binds() {
    let d = rewritten(|text| format!("{}\nrunning = tru", &text[.. text.len() / 2]));
    holds(d.path(), "the record before", &["does not read"]);
    let kept = at(d.path(), "resume");
    assert_eq!(kept.status.code(), Some(2), "{}", said(&kept));
    holds(d.path(), "a start that keeps the binding", &[
        "did not read",
    ]);
    let waited = wait(d.path());
    assert_eq!(waited.status.code(), Some(2), "{}", said(&waited));
    // The stop stands across a second start that keeps the binding, and a start that binds ends it.
    at(d.path(), "resume");
    holds(d.path(), "a second start that keeps it", &["did not read"]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    passes(d.path(), "a start that binds");
}

#[test]
fn wait_and_show_say_a_record_that_does_not_read_and_exit_by_their_own_codes() {
    let d = rewritten(|_| "an earlier = \"form\"\n".to_string());
    let waited = wait(d.path());
    assert_eq!(waited.status.code(), Some(2), "{}", said(&waited));
    assert!(text(&waited).contains("does not read"), "{}", said(&waited));
    let shown = support::steps::show(d.path());
    assert_eq!(shown.status.code(), Some(1), "{}", said(&shown));
    assert!(text(&shown).contains("does not read"), "{}", said(&shown));
}

#[test]
fn a_start_over_a_place_that_does_not_parse_is_refused_at_the_surface_and_the_calls_held() {
    let d = with_own(&[marks("a", "")]);
    // The host's user settings are no JSON, so the surface cannot be written. Mutation: a start
    // that goes on past the write, or one that leaves no cause in the record, fails here.
    put(d.path(), "host-config/settings.json", "{ this is not json");
    let out = at(d.path(), "startup");
    assert_eq!(
        out.status.code(),
        Some(1),
        "the start is refused: {}",
        said(&out)
    );
    holds(d.path(), "a start refused at the surface", &[
        "refused at the surface",
        "does not parse",
    ]);
    let waited = wait(d.path());
    assert_eq!(waited.status.code(), Some(2), "{}", said(&waited));
    assert!(ran(d.path()).is_empty(), "no step ran");
}

#[test]
fn a_start_whose_catalogue_does_not_hold_leaves_a_stop_and_does_not_leave_the_last_record_passing()
{
    let d = with_own(&[marks("a", "")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    passes(d.path(), "the start before");
    // Two spellings of one participant that disagree: the catalogue check of the manifest refuses
    // it, and the config alone does not read it.
    let manifest = d.path().join("homma.toml");
    let mut body = std::fs::read_to_string(&manifest).unwrap();
    body.push_str("\n[org.x]\nhandle = \"y\"\nrole = \"hand\"\n");
    std::fs::write(&manifest, body).unwrap();
    let out = at(d.path(), "startup");
    assert_ne!(
        out.status.code(),
        Some(0),
        "the start fails: {}",
        said(&out)
    );
    assert!(
        text(&out).contains("handle"),
        "the catalogue is what failed: {}",
        said(&out)
    );
    holds(d.path(), "a start whose catalogue failed", &["stopped"]);
    let waited = wait(d.path());
    assert_eq!(waited.status.code(), Some(2), "{}", said(&waited));
}

// Mutation: a digest read from any string reads the record, and `held` then holds with the line of
// a clone bound again from another tree, which fails the words naming the record that does not
// read; a start that binds and does not begin the record afresh leaves it unread, which fails the
// pass at the end.
#[test]
fn a_start_record_whose_binding_is_no_digest_does_not_read_and_a_start_that_binds_begins_it_afresh()
{
    let d = with_own(&[step("a", &["true"], "")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    passes(d.path(), "the start before");
    let path = record_path(d.path());
    let held_text = std::fs::read_to_string(&path).unwrap();
    let spoilt: String = held_text
        .lines()
        .map(|l| {
            if l.starts_with("binding = ") {
                "binding = \"zz\"\n".to_string()
            } else {
                format!("{l}\n")
            }
        })
        .collect();
    assert_ne!(spoilt, held_text, "the record names its binding");
    std::fs::write(&path, spoilt).unwrap();
    holds(d.path(), "a binding that is no digest", &[
        "start record does not read",
        "is no digest",
    ]);
    let kept = at(d.path(), "resume");
    assert_eq!(kept.status.code(), Some(2), "{}", said(&kept));
    holds(d.path(), "a start that keeps the binding", &["stopped"]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    passes(d.path(), "a start that binds");
}

#[test]
fn the_start_that_is_given_a_table_with_no_steps_passes() {
    let d = support::start::content(TABLE, "");
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    passes(d.path(), "a seat that gives no step");
}

/// `held` of the sandbox printed one line holding every word of `words` and exited 2.
#[cfg(target_os = "linux")]
fn sandbox_holds(sandbox: &support::removals::Sandbox, what: &str, words: &[&str]) {
    let out = sandbox.held();
    assert_eq!(out.status.code(), Some(2), "{what}: {}", said(&out));
    let said = text(&out);
    assert_eq!(said.lines().count(), 1, "{what}: one line: {said}");
    for w in words {
        assert!(said.contains(w), "{what}: `{w}` in {said}");
    }
}

// Mutation: a record whose state does not count a failed removal passes the calls at both starts,
// and a `wait` that answers over the steps alone exits 0; a start that binds clearing the failure
// without running the removal again passes the second. The removal is refused by a working tree
// only the run knows, planted under a root of the sandbox.
#[cfg(target_os = "linux")]
#[test]
fn the_calls_are_held_for_a_failed_removal_at_this_start_and_the_next_that_binds() {
    use support::removals::{Sandbox, plant, removal};
    let sandbox = Sandbox::new();
    let roots = sandbox.base.join("roots");
    let clone = roots.join("clone");
    plant(&clone.join(".git/HEAD"), "ref: refs/heads/dev\n");
    let row = removal("clone", &[clone.to_str().unwrap()]);
    sandbox.given(&[&roots], "", &["clone"], &[row]);
    for start in ["the first start", "the next start that binds"] {
        let out = sandbox.bind_and_wait();
        assert_eq!(out.status.code(), Some(1), "{start}: {}", said(&out));
        assert!(text(&out).contains("the removal `clone` failed"), "{start}");
        sandbox_holds(&sandbox, start, &["the removal `clone` failed"]);
    }
    assert!(clone.join(".git/HEAD").exists(), "the clone is left");
}

// Mutation: a line of `held` that does not look for a removal that runs names the steps as running
// and no removal; one that names no seconds fails the second word. The record is written as a
// process of the steps leaves it while a removal's child runs, the tree's run lock held by the test.
#[cfg(target_os = "linux")]
#[test]
fn the_calls_are_held_while_a_removal_runs_naming_it_with_its_seconds_so_far() {
    use support::removals::{Sandbox, removal};
    let sandbox = Sandbox::new();
    let roots = sandbox.base.join("roots");
    std::fs::create_dir_all(&roots).unwrap();
    let row = removal("tidy", &[roots.join("absent.txt").to_str().unwrap()]);
    sandbox.given(&[&roots], "", &["tidy"], &[row]);
    let out = sandbox.bind_and_wait();
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    sandbox.removal_running("tidy");
    let lock = support::runs::hold(&sandbox.run_lock());
    sandbox_holds(&sandbox, "a removal that runs", &[
        "the removal `tidy` runs",
        " s so far",
        "homma start wait --dir",
    ]);
    drop(lock);
}
