//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A prompt that binds an unbound session: its surface, the stopping miss that refuses it, the
//! steps it starts, and a bind at a prompt that is refused.

mod support;

use support::seats::{put, seat, text};
use support::start::{
    PROMPT_TABLE,
    UNSET,
    at,
    bound,
    bound_role,
    flag,
    local_role,
    own_file,
    prompt,
    prompt_with,
    record,
    said,
    without_a_role,
    word,
};
use support::steps::{held, marks, outcome, ran, wait, with_steps};
use support::surface::user;

/// The fixture with a step before the prompt, one marked for it and one after that, started at
/// `startup` with no role found, so no seat is bound.
fn unbound() -> tempfile::TempDir {
    let d = with_steps(
        PROMPT_TABLE,
        &[marks("a", ""), marks("b", "prompt = true"), marks("c", "after = [\"b\"]")],
        &[],
    );
    without_a_role(d.path());
    let out = at(d.path(), "startup");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(!bound(d.path()));
    d
}

#[test]
fn a_prompt_that_binds_an_unbound_session_writes_and_checks_the_surface() {
    let d = unbound();
    let out = prompt(d.path(), "role: builder");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(
        user(d.path())["effort"],
        "deep",
        "the seat's value is written"
    );
    let printed = text(&out);
    assert!(
        printed
            .lines()
            .any(|l| l.contains("FIXTURE_REGION") && l.contains("missing")),
        "the check ran and the miss was reported: {printed}"
    );
}

#[test]
fn a_prompt_that_binds_an_unbound_session_starts_both_parts_of_the_seat_s_plan() {
    let d = unbound();
    assert!(ran(d.path()).is_empty(), "no seat, no step");
    let out = prompt(d.path(), "role: builder");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    assert_eq!(ran(d.path()), ["a", "b", "c"]);
    assert!(flag(d.path(), "accepted"));
    assert_eq!(held(d.path()).status.code(), Some(0));
}

#[test]
fn a_prompt_that_binds_is_refused_on_a_stopping_miss_with_its_exit_two_and_its_line() {
    let d = unbound();
    let out = prompt_with(d.path(), "role: builder", &[("FIXTURE_TOKEN", UNSET)]);
    assert_eq!(out.status.code(), Some(2), "{}", said(&out));
    let printed = text(&out);
    assert!(
        printed
            .lines()
            .any(|l| l.starts_with("set ") && l.contains("FIXTURE_TOKEN")),
        "{printed}"
    );
    assert!(!flag(d.path(), "accepted"), "the prompt is refused");
    assert!(ran(d.path()).is_empty(), "no step starts");
    assert_eq!(outcome(d.path(), "a"), None);
    assert_eq!(held(d.path()).status.code(), Some(2));
    let stopped = record(d.path()).unwrap().get("stopped").cloned();
    assert!(stopped.is_some(), "the record says the start stopped");
}

#[test]
fn a_prompt_that_binds_takes_the_steps_of_the_source_of_the_start_that_began_the_record() {
    let d = with_steps(
        PROMPT_TABLE,
        &[
            marks("every", ""),
            marks("at_startup", "when = [\"startup\"]"),
            marks("at_resume", "when = [\"resume\"]"),
        ],
        &[],
    );
    without_a_role(d.path());
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(prompt(d.path(), "role: builder").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    let mut ran = ran(d.path());
    ran.sort();
    assert_eq!(ran, ["at_startup", "every"]);
}

#[test]
fn a_bind_refused_for_a_row_file_off_the_head_refuses_the_prompt_with_the_binds_lines() {
    let d = unbound();
    own_file(d.path());
    let file = d.path().join("registry/classes.toml");
    let mut rows = std::fs::read_to_string(&file).unwrap();
    rows.push_str("\n# an edit not committed\n");
    std::fs::write(&file, rows).unwrap();
    let out = prompt(d.path(), "role: builder");
    assert_eq!(out.status.code(), Some(2), "{}", said(&out));
    let bind = seat(d.path(), None, &["bind", "--role", "builder"]);
    assert_eq!(bind.status.code(), Some(1));
    let printed = text(&out);
    assert!(!text(&bind).is_empty());
    for line in text(&bind).lines() {
        assert!(printed.lines().any(|l| l == line), "`{line}` in {printed}");
    }
    assert_eq!(word(d.path(), "refused").as_deref(), Some("bind"));
    assert_eq!(local_role(d.path()), None, "no key is written");
    assert!(!bound(d.path()));
    assert!(!flag(d.path(), "accepted"));
    // The next prompt is read the same way: the file committed, it binds.
    support::seats::run_git(d.path(), &["commit", "-qam", "the edit"]);
    let out = prompt(d.path(), "role: builder");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(bound_role(d.path()).as_deref(), Some("builder"));
    assert_eq!(word(d.path(), "refused"), None, "the refusal is gone");
}

#[test]
fn a_bind_refused_for_a_layer_that_does_not_read_refuses_the_prompt_with_the_binds_lines() {
    let d = unbound();
    put(d.path(), "homma.local.toml", "[session\n");
    let out = prompt(d.path(), "role: builder");
    assert_eq!(out.status.code(), Some(2), "{}", said(&out));
    let bind = seat(d.path(), None, &["bind", "--role", "builder"]);
    assert_eq!(bind.status.code(), Some(1));
    let printed = text(&out);
    for line in text(&bind).lines() {
        assert!(printed.lines().any(|l| l == line), "`{line}` in {printed}");
    }
    assert_eq!(word(d.path(), "refused").as_deref(), Some("bind"));
    assert!(!bound(d.path()));
    // The layer repaired, the next prompt binds.
    own_file(d.path());
    let out = prompt(d.path(), "role: builder");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(bound_role(d.path()).as_deref(), Some("builder"));
    assert_eq!(local_role(d.path()).as_deref(), Some("builder"));
}

#[test]
fn a_refused_bind_leaves_held_at_two_and_a_later_prompt_that_binds_ends_it() {
    let d = unbound();
    put(d.path(), "homma.local.toml", "[session\n");
    assert_eq!(prompt(d.path(), "role: builder").status.code(), Some(2));
    assert_eq!(held(d.path()).status.code(), Some(2));
    own_file(d.path());
    assert_eq!(prompt(d.path(), "role: builder").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    assert_eq!(held(d.path()).status.code(), Some(0));
}
