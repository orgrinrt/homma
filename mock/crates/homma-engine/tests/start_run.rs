//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma start`: the steps run in a process of their own, in the plan's order, with what a pass,
//! a failure, a step waiting on a failed one and a stop leave in the record and print.

mod support;

use support::seats::text;
use support::start::{TABLE, at, by_hand, program, record, run, said};
use support::steps::{
    ROLE,
    marks,
    outcome,
    ran,
    show,
    step,
    verb,
    wait,
    waits_for_go,
    with_own,
    with_steps,
};

/// `table` with `kept_lines` added.
fn kept(n: usize) -> String {
    format!("{TABLE}kept_lines = {n}\n")
}

/// A start of `startup` run to its end: its exit and then `wait`'s.
fn started(root: &std::path::Path) -> (std::process::Output, std::process::Output) {
    let started = at(root, "startup");
    let waited = wait(root);
    (started, waited)
}

#[test]
fn wait_exits_two_and_not_zero_where_the_start_ended_with_a_step_still_pending() {
    let d = with_own(&[marks("a", ""), marks("b", "after = [\"a\"]")]);
    let (start, waited) = started(d.path());
    assert_eq!(start.status.code(), Some(0), "{}", said(&start));
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    // The record of a start whose process of the steps ended before its last step ran.
    support::start::edit_record(d.path(), |table| {
        let steps = table.get_mut("steps").unwrap().as_array_mut().unwrap();
        steps[1].as_table_mut().unwrap().insert(
            "outcome".to_string(),
            toml::Value::String("pending".to_string()),
        );
    });
    let waited = wait(d.path());
    assert_eq!(waited.status.code(), Some(2), "{}", said(&waited));
    let printed = text(&waited);
    assert_eq!(printed.lines().count(), 1, "one line: {printed}");
    assert!(printed.contains("pending or running"), "{printed}");
    // A running step reads the same where nothing runs it.
    support::start::edit_record(d.path(), |table| {
        let steps = table.get_mut("steps").unwrap().as_array_mut().unwrap();
        steps[1].as_table_mut().unwrap().insert(
            "outcome".to_string(),
            toml::Value::String("running".to_string()),
        );
    });
    assert_eq!(wait(d.path()).status.code(), Some(2));
}

#[test]
fn a_step_the_binding_record_does_not_plan_is_settled_as_not_run_so_wait_returns() {
    let d = with_own(&[marks("a", "")]);
    let (start, waited) = started(d.path());
    assert_eq!(start.status.code(), Some(0), "{}", said(&start));
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    // The record of a start whose steps named one that the binding record, bound again meanwhile,
    // no longer plans: it is pending and the start runs.
    support::start::edit_record(d.path(), |table| {
        table.insert("running".to_string(), toml::Value::Boolean(true));
        let mut ghost = toml::value::Table::new();
        ghost.insert("id".to_string(), toml::Value::String("ghost".to_string()));
        ghost.insert(
            "outcome".to_string(),
            toml::Value::String("pending".to_string()),
        );
        table
            .get_mut("steps")
            .unwrap()
            .as_array_mut()
            .unwrap()
            .push(toml::Value::Table(ghost));
    });
    let ran_it = verb(d.path(), &["run", "ghost"]);
    assert_eq!(ran_it.status.code(), Some(0), "{}", said(&ran_it));
    // Read from the record, so a step left pending cannot make this wait for ever.
    let (became, kept) = outcome(d.path(), "ghost").expect("the record names it");
    assert_eq!(became, "not-run", "{kept:?}");
    assert_eq!(kept.len(), 1, "one line: {kept:?}");
    assert!(
        kept[0].contains("ghost") && kept[0].contains("not in the plan"),
        "{kept:?}"
    );
    let record = record(d.path()).unwrap();
    assert_eq!(
        record.get("running").and_then(toml::Value::as_bool),
        Some(false),
        "the running mark is cleared"
    );
    let waited = wait(d.path());
    assert_eq!(waited.status.code(), Some(1), "{}", said(&waited));
    assert!(text(&waited).contains("ghost"), "{}", said(&waited));
}

#[test]
fn a_passing_step_prints_nothing_and_its_lines_go_to_the_record_alone() {
    let d = with_own(&[step("a", &["sh", "-c", "echo hello; echo err >&2"], "")]);
    let (start, wait) = started(d.path());
    assert_eq!(start.status.code(), Some(0), "{}", said(&start));
    assert_eq!(wait.status.code(), Some(0), "{}", said(&wait));
    assert!(
        !text(&start).contains("hello") && !text(&start).contains("err"),
        "{}",
        said(&start)
    );
    assert_eq!(text(&wait), "", "a pass prints nothing: {}", said(&wait));
    assert_eq!(
        outcome(d.path(), "a").map(|o| o.0).as_deref(),
        Some("passed")
    );
}

#[test]
fn a_failed_step_keeps_and_prints_its_last_kept_lines() {
    let program = ["sh", "-c", "for i in 1 2 3 4; do echo l$i; done; exit 1"];
    let d = support::steps::with_steps(&kept(2), &[step("a", &program, "")], &[]);
    let (_, wait) = started(d.path());
    assert_eq!(wait.status.code(), Some(1), "{}", said(&wait));
    let printed = text(&wait);
    assert!(
        printed.contains("l3") && printed.contains("l4"),
        "{printed}"
    );
    assert!(!printed.contains("l2"), "{printed}");
    assert_eq!(
        outcome(d.path(), "a"),
        Some(("failed".to_string(), vec![
            "l3".to_string(),
            "l4".to_string()
        ]))
    );
}

#[test]
fn with_kept_lines_unset_a_failed_step_keeps_every_line() {
    let program = ["sh", "-c", "for i in 1 2 3 4; do echo l$i; done; exit 1"];
    let d = with_own(&[step("a", &program, "")]);
    let (_, wait) = started(d.path());
    assert_eq!(wait.status.code(), Some(1), "{}", said(&wait));
    let printed = text(&wait);
    for line in ["l1", "l2", "l3", "l4"] {
        assert!(printed.contains(line), "{line}: {printed}");
    }
    assert_eq!(outcome(d.path(), "a").unwrap().1.len(), 4);
}

#[test]
fn a_step_that_waits_on_a_failed_one_is_named_once_and_not_run_directly_or_through_another() {
    let d = with_own(&[
        step("a", &["sh", "-c", "exit 1"], ""),
        marks("b", "after = [\"a\"]"),
        marks("c", ""),
        marks("d", "after = [\"b\"]"),
    ]);
    let (_, wait) = started(d.path());
    assert_eq!(wait.status.code(), Some(1), "{}", said(&wait));
    assert_eq!(
        ran(d.path()),
        ["c"],
        "the steps that do not wait on it still run"
    );
    let printed = text(&wait);
    for id in ["b", "d"] {
        let opening = format!("the step `{id}` ");
        let named = printed.lines().filter(|l| l.starts_with(&opening)).count();
        assert_eq!(named, 1, "{id} named once: {printed}");
        assert_eq!(
            outcome(d.path(), id).map(|o| o.0).as_deref(),
            Some("not-run")
        );
    }
    assert_eq!(
        outcome(d.path(), "c").map(|o| o.0).as_deref(),
        Some("passed")
    );
}

#[test]
fn a_step_that_exits_two_stops_every_step_not_yet_run() {
    let d = with_own(&[
        marks("a", ""),
        step("b", &["sh", "-c", "echo noise; echo stop here; exit 2"], ""),
        marks("c", ""),
    ]);
    let (_, wait) = started(d.path());
    assert_eq!(wait.status.code(), Some(2), "{}", said(&wait));
    assert_eq!(ran(d.path()), ["a"]);
    assert!(text(&wait).contains("stop here"), "{}", said(&wait));
    let stopped = record(d.path()).unwrap().get("stopped").cloned().unwrap();
    assert_eq!(stopped.get("step").and_then(|s| s.as_str()), Some("b"));
    assert_eq!(
        stopped.get("line").and_then(|s| s.as_str()),
        Some("stop here")
    );
    assert_eq!(
        outcome(d.path(), "b").map(|o| o.0).as_deref(),
        Some("stopped")
    );
    assert_eq!(
        outcome(d.path(), "c").map(|o| o.0).as_deref(),
        Some("not-run")
    );
}

#[test]
fn the_start_returns_while_a_step_still_runs_and_says_how_to_wait() {
    let d = with_own(&[waits_for_go("a", "")]);
    let start = at(d.path(), "startup");
    assert_eq!(start.status.code(), Some(0), "{}", said(&start));
    let lines = text(&start);
    assert!(
        lines.lines().any(|l| l.contains("homma start wait")),
        "{lines}"
    );
    let r = record(d.path()).unwrap();
    assert_eq!(
        r.get("running").and_then(|v| v.as_bool()),
        Some(true),
        "{r}"
    );
    assert!(ran(d.path()).is_empty(), "the step has not ended");
    std::fs::write(d.path().join("go"), "").unwrap();
    let waited = wait(d.path());
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    assert_eq!(ran(d.path()), ["go"]);
    assert_eq!(
        outcome(d.path(), "a").map(|o| o.0).as_deref(),
        Some("passed")
    );
}

#[test]
fn wait_exits_one_where_a_step_failed_and_two_where_the_bind_was_refused() {
    let d = with_own(&[step("a", &["sh", "-c", "exit 1"], "")]);
    let (_, failed) = started(d.path());
    assert_eq!(failed.status.code(), Some(1), "{}", said(&failed));
    let d = with_own(&[marks("a", "")]);
    let out = run(d.path(), &[], "[1]", &[]);
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    let refused = wait(d.path());
    assert_eq!(refused.status.code(), Some(2), "{}", said(&refused));
}

#[test]
fn wait_exits_three_where_steps_wait_on_a_prompt_and_names_the_verb_that_sends_one() {
    let d = with_own(&[marks("a", ""), marks("b", "prompt = true")]);
    let (_, wait) = started(d.path());
    assert_eq!(wait.status.code(), Some(3), "{}", said(&wait));
    assert!(
        text(&wait).contains("homma start prompt --text"),
        "{}",
        said(&wait)
    );
    assert_eq!(ran(d.path()), ["a"], "the second part is held");
    assert_eq!(
        outcome(d.path(), "b").map(|o| o.0).as_deref(),
        Some("waits")
    );
}

#[test]
fn show_prints_the_record_with_an_outcome_and_the_seconds_of_each_step() {
    let d = with_own(&[marks("a", ""), marks("b", "")]);
    let (_, wait) = started(d.path());
    assert_eq!(wait.status.code(), Some(0), "{}", said(&wait));
    let shown = verb(d.path(), &["show"]);
    assert_eq!(shown.status.code(), Some(0), "{}", said(&shown));
    let parsed: toml::Value = toml::from_str(&text(&shown)).unwrap();
    let steps = parsed.get("steps").and_then(|s| s.as_array()).unwrap();
    assert_eq!(steps.len(), 2, "{parsed}");
    for s in steps {
        assert_eq!(
            s.get("outcome").and_then(|o| o.as_str()),
            Some("passed"),
            "{s}"
        );
        assert!(s.get("seconds").is_some(), "{s}");
    }
    assert_eq!(show(d.path()).stdout, shown.stdout);
}

#[test]
fn show_without_a_record_says_so_in_one_line() {
    let d = with_own(&[marks("a", "")]);
    let shown = show(d.path());
    assert_eq!(shown.status.code(), Some(1), "{}", said(&shown));
    assert_eq!(text(&shown).lines().count(), 1, "{}", said(&shown));
}

#[test]
fn a_step_is_run_by_a_bare_name_a_relative_path_and_an_absolute_path_each_from_the_root() {
    let d = with_own(&[
        step("a_bare", &["sh", "-c", "pwd >> cwds"], ""),
        step("b_relative", &["scripts/relative"], ""),
        step("c_absolute", &["/bin/sh", "-c", "pwd >> cwds"], ""),
    ]);
    program(d.path(), "scripts/relative", "pwd >> cwds");
    let (_, wait) = started(d.path());
    assert_eq!(wait.status.code(), Some(0), "{}", said(&wait));
    let root = d.path().canonicalize().unwrap();
    let cwds = std::fs::read_to_string(d.path().join("cwds")).unwrap();
    let lines: Vec<&str> = cwds.lines().collect();
    assert_eq!(lines.len(), 3, "{cwds}");
    for line in lines {
        assert_eq!(
            std::path::Path::new(line).canonicalize().unwrap(),
            root,
            "{cwds}"
        );
    }
}

#[test]
fn a_step_runs_with_the_session_s_environment() {
    let d = with_own(&[step("a", &["sh", "-c", "echo \"$FIXTURE_REGION\" >> ran"], "")]);
    let out = run(d.path(), &[], "{\"source\":\"startup\"}", &[(
        "FIXTURE_REGION",
        "north",
    )]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    assert_eq!(ran(d.path()), ["north"]);
}

#[test]
fn a_step_runs_only_at_the_sources_its_when_names_and_one_with_none_at_every_start_that_binds() {
    let d = with_own(&[
        marks("x", ""),
        marks("y", "when = [\"resume\"]"),
        marks("z", "when = [\"startup\", \"resume\"]"),
    ]);
    assert_eq!(started(d.path()).1.status.code(), Some(0));
    assert_eq!(ran(d.path()), ["x", "z"]);
    assert_eq!(at(d.path(), "resume").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    assert_eq!(
        ran(d.path()),
        ["x", "z", "y", "z"],
        "a start that binds nothing runs no `when`-less step"
    );
}

#[test]
fn a_start_by_hand_runs_every_step_with_no_when() {
    let d = with_own(&[marks("x", ""), marks("y", "when = [\"resume\"]")]);
    assert_eq!(by_hand(d.path()).status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    assert_eq!(ran(d.path()), ["x"]);
}

#[test]
fn an_after_met_by_a_pass_held_in_the_record_of_the_binding_runs_its_step() {
    let d = with_own(&[
        marks("a", "when = [\"startup\"]"),
        marks("b", "after = [\"a\"]\nwhen = [\"resume\"]"),
    ]);
    assert_eq!(started(d.path()).1.status.code(), Some(0));
    assert_eq!(ran(d.path()), ["a"]);
    assert_eq!(at(d.path(), "resume").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    assert_eq!(
        ran(d.path()),
        ["a", "b"],
        "the pass of `a` is in the record"
    );
}

#[test]
fn an_after_with_no_pass_in_the_record_is_named_and_not_run() {
    let d = with_own(&[marks("a", "when = [\"resume\"]"), marks("b", "after = [\"a\"]")]);
    let (_, wait) = started(d.path());
    assert_eq!(wait.status.code(), Some(1), "{}", said(&wait));
    assert!(ran(d.path()).is_empty(), "`b` is not run");
    let (what, kept) = outcome(d.path(), "b").unwrap();
    assert_eq!(what, "not-run");
    assert!(kept.iter().any(|l| l.contains("`a`")), "{kept:?}");
    let printed = text(&wait);
    assert_eq!(
        printed.lines().filter(|l| l.contains("`b`")).count(),
        1,
        "{printed}"
    );
}

#[test]
fn two_roles_over_one_fixture_each_run_their_own_seat_s_steps_and_no_other() {
    for (role, expected) in [("builder", "a"), ("reviewer", "r")] {
        let d = with_steps(TABLE, &[marks("a", "")], &[marks("r", "")]);
        let out = run(d.path(), &[], "{\"source\":\"startup\"}", &[(ROLE, role)]);
        assert_eq!(out.status.code(), Some(0), "{role}: {}", said(&out));
        assert_eq!(wait(d.path()).status.code(), Some(0), "{role}");
        assert_eq!(ran(d.path()), [expected], "{role}");
    }
}

#[test]
fn a_refused_start_runs_no_step() {
    let d = with_own(&[marks("a", "")]);
    assert_eq!(run(d.path(), &[], "[1]", &[]).status.code(), Some(1));
    // Nothing is left running that a step could still come from.
    assert_eq!(wait(d.path()).status.code(), Some(2));
    assert!(ran(d.path()).is_empty());
}
