//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `held`, `wait` and `show` read whether a seat is stood up through one function, so none of the
//! three answers otherwise than the others: after a bind of the clone from another tree, which only
//! that function sees, `held` and `wait` give the same line and exit, and `show` says it.

mod support;

use support::runs::{passed, start_in, verb_in, worktree};
use support::seats::text;
use support::start::{run_in, said};
use support::steps::{ROLE, held, marks, show, wait, with_own};

// Mutation: `wait` deciding its exit from the record's state alone, which exits 0 after the bind
// from the other tree; or `show` not asking the one function, which leaves the line out of it.
#[test]
fn one_answer_after_a_bind_from_another_tree_held_wait_and_show_agree() {
    let d = with_own(&[marks("a", "")]);
    passed(&start_in(d.path(), d.path(), "startup"));
    passed(&verb_in(d.path(), d.path(), &["wait"]));
    let shown = text(&show(d.path()));
    assert!(shown.contains("# the calls pass"), "{shown}");
    // The clone bound again from a linked tree of it, with another role.
    let parent = tempfile::tempdir().unwrap();
    let linked = worktree(d.path(), parent.path(), "linked");
    let out = run_in(d.path(), &linked, None, &[], "{\"source\":\"startup\"}", &[
        (ROLE, "reviewer"),
    ]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let held = held(d.path());
    assert_eq!(held.status.code(), Some(2), "{}", said(&held));
    let line = text(&held).trim_end().to_string();
    assert!(line.contains("bound again"), "{line}");
    let waited = wait(d.path());
    assert_eq!(waited.status.code(), Some(2), "{}", said(&waited));
    assert!(
        text(&waited).lines().any(|l| l == line),
        "wait says the line of held: {}",
        said(&waited)
    );
    let shown = text(&show(d.path()));
    assert!(
        shown.lines().any(|l| l == format!("# {line}")),
        "show says the line of held: {shown}"
    );
    assert!(!shown.contains("# the calls pass"), "{shown}");
}
