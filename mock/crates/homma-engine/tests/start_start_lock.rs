//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A start waiting on the tree's start lock: its first write left its source in the record, killed
//! there it leaves that and nothing owed, the next start runs as any, and a start or a prompt that
//! binds after it keeps that source.

mod support;

use std::process::Child;

use support::runs::{hold, lock_files, passed};
use support::seats::text;
use support::start::{PROMPT_TABLE, TABLE, at, prompt, said, sources, spawned, without_a_role};
use support::steps::{held, marks, ran, wait, with_steps, within};

/// A start of `source` over `root` begun, its payload written and its input closed: it writes its
/// source into the record and waits on the tree's start lock where the test holds it.
fn waits(root: &std::path::Path, source: &str) -> Child {
    let mut child = spawned(root, &[]);
    {
        use std::io::Write;
        let mut input = child.stdin.take().unwrap();
        write!(input, "{{\"source\":\"{source}\"}}").unwrap();
    }
    child
}

/// Each start that waits on the start lock, ended there and waited on, as the host ends one.
fn ended(children: Vec<Child>) {
    for mut child in children {
        let _ = child.kill();
        let _ = child.wait();
    }
}

#[test]
fn a_prompt_that_binds_begins_the_record_afresh_keeping_the_sources_of_the_starts_that_wait() {
    // Mutation: a prompt's bind that keeps every source of the record keeps `resume` of the start
    // before it; one that begins the record with its own source alone drops both `clear`.
    let d = with_steps(PROMPT_TABLE, &[marks("a", "")], &[]);
    let root = d.path();
    without_a_role(root);
    passed(&at(root, "startup"));
    passed(&at(root, "resume"));
    assert_eq!(sources(root), ["startup", "resume"]);
    // Two starts wait on the tree's start lock while the prompt is made; each wrote its source and
    // its entry, which an end of it while it waits leaves as they are.
    let start_lock = hold(&lock_files(root)[2]);
    let children = vec![waits(root, "clear"), waits(root, "clear")];
    let wrote = within(30, || sources(root).len() == 4);
    ended(children);
    assert!(wrote, "the waiting starts' sources: {:?}", sources(root));
    drop(start_lock);
    let out = prompt(root, "role: builder");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    passed(&wait(root));
    assert_eq!(
        sources(root),
        ["startup", "clear", "clear"],
        "the source the record began with first, then the waiting starts'"
    );
}

#[test]
fn a_start_killed_while_it_waits_on_the_start_lock_leaves_its_source_and_nothing_owed() {
    // Mutation: a start that writes its source only once it holds the start lock leaves no
    // `resume` in the record; a bind that begins the record afresh with its own source alone drops
    // it after.
    let d = with_steps(TABLE, &[marks("a", "")], &[]);
    let root = d.path();
    passed(&support::start::at(root, "startup"));
    passed(&wait(root));
    let start_lock = hold(&lock_files(root)[2]);
    let mut child = waits(root, "resume");
    let wrote = within(30, || sources(root) == ["startup", "resume"]);
    // While it waits, `held` answers from the record as the start before it left it, with the
    // waiting start's source added, the start lock held holding the calls.
    let while_waiting = held(root);
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(wrote, "the waiting start's source: {:?}", sources(root));
    assert_eq!(
        while_waiting.status.code(),
        Some(2),
        "{}",
        said(&while_waiting)
    );
    assert!(
        text(&while_waiting).contains("own part"),
        "{}",
        said(&while_waiting)
    );
    drop(start_lock);
    let after = held(root);
    assert_eq!(
        after.status.code(),
        Some(0),
        "nothing owed: {}",
        said(&after)
    );
    passed(&support::start::at(root, "startup"));
    passed(&wait(root));
    assert_eq!(ran(root), ["a", "a"], "the next start runs as any");
    assert_eq!(
        sources(root),
        ["startup", "resume"],
        "the start that binds keeps the killed start's source"
    );
    // That source is the run's now: a start that binds after it keeps it no more.
    passed(&support::start::at(root, "startup"));
    passed(&wait(root));
    assert_eq!(sources(root), ["startup"]);
}
