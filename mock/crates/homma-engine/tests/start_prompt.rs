//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma start prompt` and `homma start field`: how a prompt is read, what makes it accepted or
//! refused, and what an accepted one leaves in the record.

mod support;

use support::seats::text;
use support::start::{
    PROMPT_TABLE,
    TABLE,
    asks,
    at,
    field,
    flag,
    held_field,
    prompt,
    prompted,
    run,
    said,
};
use support::steps::{held, marks, named, plan, planned, ran, wait, waits_for_go, with_steps};

/// A start at `startup` over a seat that asks for `fields`, with a step before the prompt and one
/// after it.
fn started(fields: &[&str]) -> tempfile::TempDir {
    let d = with_steps(
        PROMPT_TABLE,
        &[marks("a", ""), marks("b", "prompt = true")],
        &[],
    );
    if !fields.is_empty() {
        asks(d.path(), fields);
    }
    let out = at(d.path(), "startup");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    d
}

#[test]
fn a_prompt_is_read_at_the_payload_s_field() {
    let d = started(&["ticket"]);
    let out = prompted(d.path(), "ticket: t-9");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(held_field(d.path(), "ticket").as_deref(), Some("t-9"));
    assert_eq!(text(&field(d.path(), "ticket")), "t-9\n");
}

#[test]
fn a_prompt_is_read_as_the_text_itself_with_text() {
    let d = started(&["ticket"]);
    let out = prompt(d.path(), "ticket: t-8");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(held_field(d.path(), "ticket").as_deref(), Some("t-8"));
}

#[test]
fn with_text_a_payload_is_text_and_is_not_read_as_one() {
    let d = started(&["ticket"]);
    let out = prompt(d.path(), "{\"prompt\":\"ticket: t-7\"}");
    assert_eq!(out.status.code(), Some(2), "{}", said(&out));
    assert!(text(&out).contains("ticket"), "{}", said(&out));
    assert!(!flag(d.path(), "accepted"));
}

#[test]
fn a_field_is_a_line_that_opens_with_its_name_and_holds_the_value_after_it_trimmed() {
    let d = started(&["ticket"]);
    let out = prompt(
        d.path(),
        "please do this\nticket:   t-1   \n  ticket: indented\nsee ticket: quoted\n",
    );
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(held_field(d.path(), "ticket").as_deref(), Some("t-1"));
}

#[test]
fn two_lines_of_one_field_are_refused_naming_it() {
    let d = started(&["ticket"]);
    let out = prompt(d.path(), "ticket: a\nticket: b");
    assert_eq!(out.status.code(), Some(2), "{}", said(&out));
    assert_eq!(text(&out).lines().count(), 1, "{}", said(&out));
    assert!(text(&out).contains("ticket"), "{}", said(&out));
    assert!(!flag(d.path(), "accepted"));
    assert_eq!(field(d.path(), "ticket").status.code(), Some(1));
    // The control: one line of the name is accepted.
    assert_eq!(prompt(d.path(), "ticket: a").status.code(), Some(0));
}

#[test]
fn a_payload_that_is_no_object_or_lacks_the_field_refuses_the_verb_naming_the_field() {
    for payload in ["[1]", "not json", "{\"other\":\"x\"}", "{\"prompt\":3}"] {
        let d = started(&[]);
        let out = run(d.path(), &["prompt"], payload, &[]);
        assert_eq!(out.status.code(), Some(1), "{payload}: {}", said(&out));
        assert_eq!(text(&out).lines().count(), 1, "{payload}: {}", said(&out));
        assert!(text(&out).contains("prompt"), "{payload}: {}", said(&out));
        assert!(!flag(d.path(), "accepted"), "{payload}");
    }
}

#[test]
fn a_prompt_field_the_table_leaves_unset_refuses_the_verb_naming_the_key() {
    let d = with_steps(TABLE, &[marks("a", "")], &[]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    let out = run(d.path(), &["prompt"], "{\"prompt\":\"x\"}", &[]);
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    assert!(text(&out).contains("prompt_field"), "{}", said(&out));
}

#[test]
fn every_field_the_seat_gives_is_required_and_each_missing_one_is_named() {
    let d = started(&["ticket", "branch"]);
    let out = prompt(d.path(), "ticket: t-1");
    assert_eq!(out.status.code(), Some(2), "{}", said(&out));
    let said = text(&out);
    assert_eq!(said.lines().count(), 1, "{said}");
    assert!(
        said.contains("branch") && !said.contains("ticket"),
        "{said}"
    );
    let out = prompt(d.path(), "nothing asked for");
    assert_eq!(out.status.code(), Some(2), "{}", support::start::said(&out));
    let said = text(&out);
    assert_eq!(said.lines().count(), 1, "{said}");
    assert!(said.contains("branch") && said.contains("ticket"), "{said}");
    // The control: both carried.
    let out = prompt(d.path(), "branch: x\nticket: y");
    assert_eq!(out.status.code(), Some(0), "{}", support::start::said(&out));
}

#[test]
fn a_refused_prompt_leaves_the_next_to_be_read_the_same_way() {
    let d = started(&["ticket"]);
    assert_eq!(prompt(d.path(), "no field").status.code(), Some(2));
    assert!(!flag(d.path(), "accepted"));
    assert_eq!(held(d.path()).status.code(), Some(2));
    assert!(
        ran(d.path()).iter().all(|r| r != "b"),
        "nothing waited on a refused prompt"
    );
    let out = prompt(d.path(), "ticket: t-2");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(flag(d.path(), "accepted"));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    assert_eq!(ran(d.path()), ["a", "b"]);
}

#[test]
fn a_prompt_after_an_accepted_one_exits_zero_at_once_printing_nothing() {
    let d = started(&["ticket"]);
    assert_eq!(prompt(d.path(), "ticket: first").status.code(), Some(0));
    for later in [
        prompt(d.path(), "no field now"),
        prompt(d.path(), "ticket: second"),
        run(d.path(), &["prompt"], "[1]", &[]),
    ] {
        assert_eq!(later.status.code(), Some(0), "{}", said(&later));
        assert_eq!(text(&later), "");
    }
    assert_eq!(held_field(d.path(), "ticket").as_deref(), Some("first"));
}

#[test]
fn field_prints_the_value_and_exits_one_for_a_field_the_prompt_did_not_carry() {
    let d = started(&["ticket"]);
    assert_eq!(
        field(d.path(), "ticket").status.code(),
        Some(1),
        "no prompt yet"
    );
    assert_eq!(prompt(d.path(), "ticket: t-5").status.code(), Some(0));
    let out = field(d.path(), "ticket");
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(text(&out), "t-5\n");
    let out = field(d.path(), "branch");
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(text(&out), "");
}

#[test]
fn a_prompt_accepted_for_a_bound_session_starts_the_steps_that_waited_on_it() {
    let d = started(&[]);
    assert_eq!(wait(d.path()).status.code(), Some(3));
    assert_eq!(ran(d.path()), ["a"]);
    assert_eq!(held(d.path()).status.code(), Some(2));
    let out = prompt(d.path(), "any prompt");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    assert_eq!(ran(d.path()), ["a", "b"]);
    assert_eq!(held(d.path()).status.code(), Some(0));
}

#[test]
fn the_record_names_the_steps_in_the_same_order_whether_the_prompt_comes_before_the_first_part_ends_or_after_it()
 {
    let fixture = || {
        with_steps(
            PROMPT_TABLE,
            &[
                waits_for_go("a", ""),
                marks("c", "after = [\"a\"]"),
                marks("b", "prompt = true"),
                marks("d", ""),
            ],
            &[],
        )
    };
    // The prompt comes while the first part still runs.
    let before = fixture();
    assert_eq!(at(before.path(), "startup").status.code(), Some(0));
    assert_eq!(prompt(before.path(), "any prompt").status.code(), Some(0));
    std::fs::write(before.path().join("go"), "").unwrap();
    assert_eq!(wait(before.path()).status.code(), Some(0));
    // The prompt comes after the first part has ended.
    let after = fixture();
    assert_eq!(at(after.path(), "startup").status.code(), Some(0));
    std::fs::write(after.path().join("go"), "").unwrap();
    assert_eq!(wait(after.path()).status.code(), Some(3));
    assert_eq!(prompt(after.path(), "any prompt").status.code(), Some(0));
    assert_eq!(wait(after.path()).status.code(), Some(0));
    let order = planned(&plan(after.path(), None));
    assert_eq!(order, ["a", "c", "d", "b"], "the plan's order");
    assert_eq!(named(before.path()), order, "the prompt came first");
    assert_eq!(named(after.path()), order, "the prompt came after");
    assert_eq!(named(before.path()), named(after.path()));
}

#[test]
fn a_prompt_accepted_while_the_first_part_runs_is_taken_up_by_that_process_after_it() {
    let d = with_steps(
        PROMPT_TABLE,
        &[waits_for_go("a", ""), marks("b", "prompt = true")],
        &[],
    );
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    let out = prompt(d.path(), "any prompt");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(
        ran(d.path()).is_empty(),
        "the second part waits for the first"
    );
    std::fs::write(d.path().join("go"), "").unwrap();
    assert_eq!(wait(d.path()).status.code(), Some(0));
    assert_eq!(
        ran(d.path()),
        ["go", "b"],
        "one process, one step at a time"
    );
}
