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

/// The lock of the record held, as another writer of the record holds it.
fn hold(root: &Path) -> std::fs::File {
    let file = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(root.join(".git/homma/start.toml.lock"))
        .unwrap();
    file.lock().unwrap();
    file
}

/// How long a writer is given to show that it waits for the lock.
const WAITS: std::time::Duration = std::time::Duration::from_millis(600);

#[test]
fn a_start_waits_for_the_lock_of_the_record_and_keeps_what_another_writer_wrote() {
    let d = content(TABLE, "");
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    let lock = hold(d.path());
    let root = d.path().to_path_buf();
    let later = std::thread::spawn(move || at(&root, "resume"));
    std::thread::sleep(WAITS);
    assert!(
        !later.is_finished(),
        "a start that keeps the binding waits for the lock of the record"
    );
    // Another writer changes the record while it holds the lock.
    edit_record(d.path(), |table| {
        table.insert(
            "closing".to_string(),
            toml::Value::Array(vec![toml::Value::String(
                "a line another writer wrote".to_string(),
            )]),
        );
    });
    drop(lock);
    let out = later.join().unwrap();
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let r = record(d.path()).unwrap();
    assert_eq!(
        r.get("closing").and_then(|c| c.as_array()).map(Vec::len),
        Some(1),
        "the other writer's change is kept: {r}"
    );
    assert_eq!(sources(d.path()), ["startup", "resume"]);
}

#[test]
fn the_bind_of_a_prompt_waits_for_the_lock_of_the_record_and_keeps_the_sources_it_holds() {
    let d = content(support::start::PROMPT_TABLE, "");
    without_a_role(d.path());
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert!(!bound(d.path()));
    let lock = hold(d.path());
    let root = d.path().to_path_buf();
    let later = std::thread::spawn(move || prompt(&root, "role: builder"));
    std::thread::sleep(WAITS);
    assert!(
        !later.is_finished(),
        "a prompt that binds waits for the lock of the record"
    );
    // Another writer adds a source of a start to the record while it holds the lock.
    edit_record(d.path(), |table| {
        table.insert(
            "sources".to_string(),
            toml::Value::Array(vec![
                toml::Value::String("startup".to_string()),
                toml::Value::String("resume".to_string()),
            ]),
        );
    });
    drop(lock);
    let out = later.join().unwrap();
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(sources(d.path()), ["startup", "resume"]);
}

#[test]
fn a_second_start_while_the_first_runs_runs_the_step_in_a_process_of_its_own_and_wait_may_return_first()
 {
    // The design owes two starts on one clone one at a time, and the tree does not give it: the
    // second start starts a process of its own, so the step runs in both. While a step is pending
    // or running the record says the steps run, but the first process to end can settle the step
    // and clear the mark while the other still has the step to run, so `wait` returns and the calls
    // pass before the second process has run it. This test holds that: it polls for the second
    // run after `wait` has returned. It pins what the tree does, not what the design owes.
    let d = support::steps::with_own(&[support::steps::waits_for_go("a", "")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    let held = support::steps::held(d.path());
    assert_eq!(held.status.code(), Some(2), "{}", said(&held));
    assert!(text(&held).contains("run"), "{}", said(&held));
    assert_eq!(
        record(d.path())
            .unwrap()
            .get("running")
            .and_then(|v| v.as_bool()),
        Some(true)
    );
    std::fs::write(d.path().join("go"), "").unwrap();
    assert_eq!(support::steps::wait(d.path()).status.code(), Some(0));
    // The step ran in each of the two processes, one after the other's start.
    let owed = std::time::Instant::now();
    while support::steps::ran(d.path()).len() < 2 {
        assert!(
            owed.elapsed() < std::time::Duration::from_secs(30),
            "the second process ran the step: {:?}",
            support::steps::ran(d.path())
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert_eq!(support::steps::held(d.path()).status.code(), Some(0));
}

/// A key under a guarded entry committed to the surface's rows, which the surface refuses.
fn guarded_key(root: &Path) {
    let overlay = root.join("registry/overlay.toml");
    let mut rows = std::fs::read_to_string(&overlay).unwrap();
    rows.push_str(
        "\n[[surface_key]]\nid = \"guarded\"\nkey = [\"permissions\", \"allow\"]\nform = \"setting\"\ntext = \
         \"x\"\n",
    );
    std::fs::write(&overlay, rows).unwrap();
    support::seats::run_git(root, &["commit", "-qam", "a key under a guarded entry"]);
}

#[test]
fn a_start_of_a_session_with_no_binding_is_refused_where_the_rows_do_not_read() {
    let d = content(TABLE, "");
    // A row the surface does not read, committed.
    let overlay = d.path().join("registry/overlay.toml");
    let mut rows = std::fs::read_to_string(&overlay).unwrap();
    rows.push_str("\n[[surface_key]]\nid = \"broken\"\nbogus = 1\n");
    std::fs::write(&overlay, rows).unwrap();
    support::seats::run_git(d.path(), &["commit", "-qam", "a row that does not read"]);
    without_a_role(d.path());
    let out = by_hand(d.path());
    // The agent files are generated for every start, bound or not, from the rows, so rows that do
    // not read refuse the start at the surface with the registry's lines. Mutation: a start that
    // goes on past the generation's refusal exits 0 and leaves the calls passing.
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    assert!(
        text(&out).contains("bogus"),
        "the surface says why: {}",
        said(&out)
    );
    let r = record(d.path()).unwrap();
    assert!(r.get("stopped").is_none(), "no stop in the record: {r}");
    assert_eq!(r.get("refused").and_then(|v| v.as_str()), Some("surface"));
    assert_eq!(r.get("running").and_then(|v| v.as_bool()), Some(false));
    assert_eq!(support::steps::held(d.path()).status.code(), Some(2));
}

#[test]
fn a_start_of_a_bound_seat_is_refused_at_the_surface_where_a_row_is_guarded() {
    // A bound seat's surface write that exits 1 refuses the start at the surface, no step runs and
    // the record names the cause. Mutation: a start that goes on runs its step, which fails the
    // last assertion.
    let d = support::steps::with_own(&[support::steps::marks("a", "")]);
    guarded_key(d.path());
    let out = at(d.path(), "startup");
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    assert!(
        text(&out).contains("refused permissions.allow"),
        "the surface says why: {}",
        said(&out)
    );
    let r = record(d.path()).unwrap();
    assert_eq!(r.get("refused").and_then(|v| v.as_str()), Some("surface"));
    assert!(
        r.get("causes").is_some(),
        "the causes are in the record: {r}"
    );
    assert!(support::steps::ran(d.path()).is_empty(), "no step ran");
}
