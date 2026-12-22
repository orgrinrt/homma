//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the start record holds of a run: the run count, raised by a start that binds and kept by
//! one that keeps the binding, per step the time it began, and a record written before either was
//! kept still read.

mod support;

use support::start::{at, record, record_path, said};
use support::steps::{held, marks, show, wait, with_own};

/// The run count the record holds, none where it holds none.
fn run_count(root: &std::path::Path) -> Option<i64> {
    record(root)?.get("run")?.as_integer()
}

#[test]
fn a_start_that_binds_raises_the_run_count_and_one_that_keeps_the_binding_keeps_it() {
    // Mutation: a count not raised at a bind, or raised at every start, fails one of the three.
    let d = with_own(&[marks("a", ""), marks("b", "when = [\"resume\"]")]);
    for (source, count) in [("startup", 1), ("resume", 1), ("startup", 2)] {
        let out = at(d.path(), source);
        assert_eq!(out.status.code(), Some(0), "{source}: {}", said(&out));
        assert_eq!(wait(d.path()).status.code(), Some(0), "{source}");
        assert_eq!(run_count(d.path()), Some(count), "{source}");
    }
}

#[test]
fn each_step_holds_the_time_it_began() {
    // Mutation: a step written with no time, or a time that is not when it began, fails here.
    let d = with_own(&[marks("a", ""), marks("b", "")]);
    let before = jiff::Timestamp::now();
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    let after = jiff::Timestamp::now();
    let r = record(d.path()).unwrap();
    let steps = r.get("steps").and_then(|s| s.as_array()).unwrap();
    assert_eq!(steps.len(), 2, "{r}");
    for s in steps {
        let began: jiff::Timestamp = s
            .get("began")
            .and_then(|b| b.as_str())
            .unwrap_or_else(|| panic!("a time it began: {s}"))
            .parse()
            .unwrap();
        assert!(
            before <= began && began <= after,
            "{began} in {before}..{after}"
        );
    }
}

#[test]
fn a_record_written_before_the_run_count_and_the_times_still_reads() {
    // Mutation: a record that requires the new keys refuses the old one, and `held` and `show`
    // answer that it does not read.
    let d = with_own(&[marks("a", "")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    let binding = record(d.path())
        .unwrap()
        .get("binding")
        .and_then(|b| b.as_str())
        .unwrap()
        .to_string();
    std::fs::write(
        record_path(d.path()),
        format!(
            "running = false\nbinding = \"{binding}\"\nsources = [\"startup\"]\n\n[[steps]]\nid = \
             \"a\"\noutcome = \"passed\"\nseconds = 0.5\n"
        ),
    )
    .unwrap();
    let out = held(d.path());
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let out = show(d.path());
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    // A start that binds over it counts from none.
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    assert_eq!(run_count(d.path()), Some(1));
}
