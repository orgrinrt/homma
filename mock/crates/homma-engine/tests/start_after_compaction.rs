//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A start of the compaction's word, listed in `[start] sources`: it keeps the binding, runs every
//! row whose `when` names it and no row whose `when` lacks it, and a row of `stop` that fails there
//! holds the session's calls.

#![cfg(target_os = "linux")]

mod support;

use support::start::{TABLE, run, said, sources};
use support::steps::{check_row, held, marks, outcome, ran, wait, with_steps};

/// The table of the fixtures: the words of [`TABLE`] and the word of a compaction.
fn table() -> String {
    TABLE.replace("\"clear\"]", "\"clear\", \"compact\"]")
}

/// A start of `source` and the wait for its steps, which end with `code`.
fn started(root: &std::path::Path, source: &str, code: i32) {
    let start = run(root, &[], &format!("{{\"source\":\"{source}\"}}"), &[]);
    assert_eq!(start.status.code(), Some(0), "{}", said(&start));
    let waited = wait(root);
    assert_eq!(waited.status.code(), Some(code), "{}", said(&waited));
}

#[test]
fn compaction_start_runs_the_rows_naming_it_and_no_other_and_a_failing_stop_holds_the_calls() {
    // Mutation: a step with no `when` selected at every source, not at a binding start alone, runs
    // `bound` at the compaction; a step selected whatever its `when` runs `resumed` there; a row
    // whose `when` names the compaction left unselected leaves `a` pending and the calls open.
    let d = with_steps(
        &table(),
        &[
            marks("bound", ""),
            marks("resumed", "when = [\"resume\"]"),
            check_row("a", &["sh", "-c", "[ -e never ]"], "when = [\"compact\"]"),
        ],
        &[],
    );
    let root = d.path();
    started(root, "startup", 0);
    assert_eq!(ran(root), ["bound"]);
    assert_eq!(held(root).status.code(), Some(0), "{}", said(&held(root)));
    // The compaction: the binding is kept, the source is added, and only the row naming it runs.
    // Part 3 runs there too, which writes again the file of the clone's surface taken out first.
    let written = root.join(".claude/settings.local.json");
    assert!(written.is_file(), "the first start wrote the surface");
    std::fs::remove_file(&written).unwrap();
    started(root, "compact", 1);
    assert!(written.is_file(), "part 3 ran at the compaction");
    assert_eq!(ran(root), ["bound"], "no other row ran at the compaction");
    assert_eq!(sources(root), ["startup", "compact"]);
    assert_eq!(outcome(root, "a").unwrap().0, "failed");
    // A row of `stop` that failed there holds the calls, by its id.
    let held = held(root);
    assert_eq!(held.status.code(), Some(2), "{}", said(&held));
    assert!(said(&held).contains("`a`"), "{}", said(&held));
}
