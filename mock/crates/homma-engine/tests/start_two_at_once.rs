//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The steps of two or three starts at once on one clone run one at a time, whichever trees the
//! starts ran in: no step begins while another runs, every step a start selects runs, `wait`
//! returns only after the last, `held` holds until then, and a start whose steps cannot run at once
//! names the tree and the step that run and `homma start wait`.

mod support;

use std::path::Path;

use support::runs::{
    begun,
    bracketed,
    git_dir,
    one_at_a_time,
    passed,
    sequence,
    start_in,
    verb_in,
    worktree,
};
use support::seats::text;
use support::start::{TABLE, said, with_agent_classes};
use support::steps::{with_steps, within};

/// The fixture: `a`, at every start that binds, waits for `go` between its marks; `b`, at
/// `startup` and `resume`, writes `go` between its own, so a `b` that ran beside a running `a` would
/// end it and leave the marks crossed.
fn fixture() -> tempfile::TempDir {
    let a = bracketed("a", true, "");
    let b = support::steps::step(
        "b",
        &["sh", "-c", "echo begin:b >> marks; touch go; echo end:b >> marks"],
        "when = [\"startup\", \"resume\"]",
    );
    let d = with_steps(TABLE, &[a, b], &[]);
    with_agent_classes(d.path());
    d
}

/// Whether `line` names the directory `dir`, as given or resolved.
fn names(line: &str, dir: &Path) -> bool {
    let resolved = dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf());
    line.contains(&dir.display().to_string()) || line.contains(&resolved.display().to_string())
}

/// Polls until the marks say `a` began, so the second start meets it running.
fn a_runs(root: &Path) {
    assert!(
        within(30, || begun(&sequence(root)).contains(&"a".to_string())),
        "the first start's `a` began: {:?}",
        sequence(root)
    );
}

#[test]
fn two_starts_at_once_run_their_steps_one_at_a_time_and_wait_returns_after_the_last() {
    // Replaces `a_second_start_while_the_first_runs_runs_the_step_in_a_process_of_its_own_and_wait_may_return_first`
    // of `start_record.rs`, which pinned the second start running its steps in a process of its
    // own beside the first's. Mutation: a second start that starts a process of its own runs `b`
    // beside the running `a`, which writes `go` and crosses the marks, failing `one_at_a_time`;
    // a `wait` that reads a mark the first process cleared returns before the second's steps ran,
    // failing the count after it.
    for (source, other_tree) in
        [("startup", false), ("resume", false), ("startup", true), ("resume", true)]
    {
        let case = format!("{source}, another tree: {other_tree}");
        let d = fixture();
        let root = d.path();
        let parent = tempfile::tempdir().unwrap();
        let second_tree = if other_tree {
            worktree(root, parent.path(), "second")
        } else {
            root.to_path_buf()
        };
        passed(&start_in(root, root, "startup"));
        a_runs(root);
        let second = start_in(root, &second_tree, source);
        assert_eq!(second.status.code(), Some(0), "{case}: {}", said(&second));
        let line = text(&second);
        assert!(
            names(&line, &git_dir(root))
                && line.contains("`a`")
                && line.contains("homma start wait"),
            "{case}: the second start names the tree, the step and the wait: {line}"
        );
        let held = verb_in(root, &second_tree, &["held"]);
        assert_eq!(held.status.code(), Some(2), "{case}: {}", said(&held));
        // Only a timed wait shows that nothing runs beside `a`: a `b` started beside it would
        // begin at once, so three seconds of nothing new is the bound.
        within(3, || begun(&sequence(root)).len() > 1);
        std::fs::write(root.join("go"), "").unwrap();
        let waited = verb_in(root, &second_tree, &["wait"]);
        let marks = sequence(root);
        assert_eq!(waited.status.code(), Some(0), "{case}: {}", said(&waited));
        assert!(one_at_a_time(&marks), "{case}: {marks:?}");
        let expected: &[&str] = match (source, other_tree) {
            // The bind began the first tree's record afresh while `a` ran, so it runs `a` again.
            ("startup", false) => &["a", "a", "b"],
            ("resume", false) => &["a", "b"],
            // The second tree's start that binds runs its own `a` and `b` after the first's.
            ("startup", true) => &["a", "b", "a", "b"],
            _ => &["a", "b", "b"],
        };
        assert_eq!(begun(&marks), expected, "{case}: every step selected ran");
        assert_eq!(
            marks.len(),
            expected.len() * 2,
            "{case}: each ended before wait returned: {marks:?}"
        );
        for tree in [root, second_tree.as_path()] {
            let held = verb_in(root, tree, &["held"]);
            assert_eq!(held.status.code(), Some(0), "{case}: {}", said(&held));
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn three_starts_at_once_hold_at_most_one_process_of_a_tree_s_steps_running_and_one_waiting() {
    // Mutation: a start that starts a process whatever the queue holds leaves three processes of
    // the tree's steps alive behind `a`, failing the count.
    let d = fixture();
    let root = d.path();
    passed(&start_in(root, root, "startup"));
    a_runs(root);
    for source in ["resume", "resume"] {
        passed(&start_in(root, root, source));
    }
    let alive = support::runs::processes_of_steps(root);
    assert!(
        (1 ..= 2).contains(&alive),
        "one runs and at most one waits: {alive}"
    );
    std::fs::write(root.join("go"), "").unwrap();
    passed(&verb_in(root, root, &["wait"]));
    let marks = sequence(root);
    assert!(one_at_a_time(&marks), "{marks:?}");
    assert_eq!(
        begun(&marks),
        ["a", "b"],
        "the two `b` owed run once after `a`"
    );
    assert!(
        within(30, || support::runs::processes_of_steps(root) == 0),
        "the processes end once nothing is owed"
    );
}
