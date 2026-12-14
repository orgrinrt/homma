//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The reported lines a prompt prints: each reported line the record holds that no earlier prompt
//! printed, once, at the first prompt the verb exits 0 on, marked printed in the record; a refused
//! prompt prints and marks none; a start that keeps the binding prints the same.

#![cfg(target_os = "linux")]

mod support;

use support::seats::text;
use support::start::{PROMPT_TABLE, asks, at, prompt, record, said};
use support::steps::{step, wait, with_steps};

/// A start at `startup` over a seat that asks for a `ticket`, with a step of `report` that fails
/// and has run by the time the start has been waited for.
fn started() -> tempfile::TempDir {
    let d = with_steps(
        PROMPT_TABLE,
        &[step("r", &["sh", "-c", "echo why; exit 1"], "miss = \"report\"")],
        &[],
    );
    asks(d.path(), &["ticket"]);
    let start = at(d.path(), "startup");
    assert_eq!(start.status.code(), Some(0), "{}", said(&start));
    let waited = wait(d.path());
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    d
}

/// Whether the record holds the reported line of the step `r` as printed.
fn printed(root: &std::path::Path) -> bool {
    record(root)
        .and_then(|r| r.get("steps").and_then(|s| s.as_array().cloned()))
        .and_then(|steps| {
            steps
                .into_iter()
                .find(|s| s.get("id").and_then(|i| i.as_str()) == Some("r"))
        })
        .and_then(|s| s.get("printed").and_then(toml::Value::as_bool))
        .unwrap_or(false)
}

/// How many lines of `out` are the reported line of the step `r`.
fn said_times(out: &std::process::Output) -> usize {
    text(out)
        .lines()
        .filter(|l| l.contains("`r`") && l.contains("`report`"))
        .count()
}

#[test]
fn reported_line_said_by_the_next_prompt_once_and_by_none_after() {
    // Mutation: a prompt that prints nothing fails the first count; one that prints and does not
    // mark prints it again at the next prompt and leaves `printed` unset; one that prints and
    // marks at every prompt prints it twice over the three.
    let d = started();
    assert!(!printed(d.path()));
    let first = prompt(d.path(), "ticket: t-1");
    assert_eq!(first.status.code(), Some(0), "{}", said(&first));
    assert_eq!(said_times(&first), 1, "{}", said(&first));
    assert!(text(&first).contains("why"), "{}", said(&first));
    assert!(printed(d.path()), "marked printed in the record");
    for later in ["more work", "ticket: t-2"] {
        let out = prompt(d.path(), later);
        assert_eq!(out.status.code(), Some(0), "{}", said(&out));
        assert_eq!(said_times(&out), 0, "{later}: {}", said(&out));
    }
}

#[test]
fn reported_line_said_a_refused_prompt_prints_and_marks_none() {
    // Mutation: a prompt that prints before it checks its fields prints the line at the refused
    // prompt and marks it, and the accepted one then prints none.
    let d = started();
    let refused = prompt(d.path(), "no ticket here");
    assert_eq!(refused.status.code(), Some(2), "{}", said(&refused));
    assert_eq!(said_times(&refused), 0, "{}", said(&refused));
    assert!(!printed(d.path()), "a refused prompt marks none");
    let accepted = prompt(d.path(), "ticket: t-1");
    assert_eq!(accepted.status.code(), Some(0), "{}", said(&accepted));
    assert_eq!(said_times(&accepted), 1, "{}", said(&accepted));
}

#[test]
fn reported_line_said_a_start_that_keeps_the_binding_prints_the_ones_no_prompt_printed() {
    // Mutation: a start that keeps the binding and prints nothing fails the first count; one that
    // prints and does not mark prints at the second start and at the prompt.
    let d = started();
    let kept = at(d.path(), "resume");
    assert_eq!(kept.status.code(), Some(0), "{}", said(&kept));
    assert_eq!(said_times(&kept), 1, "{}", said(&kept));
    assert!(printed(d.path()), "marked printed in the record");
    let again = at(d.path(), "resume");
    assert_eq!(said_times(&again), 0, "{}", said(&again));
    let accepted = prompt(d.path(), "ticket: t-1");
    assert_eq!(said_times(&accepted), 0, "{}", said(&accepted));
}
