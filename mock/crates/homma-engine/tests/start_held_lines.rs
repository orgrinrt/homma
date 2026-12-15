//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `held`'s lines read from the tree's locks and the clone's run lock's file: a start's own part
//! running, a step running with its seconds so far, and steps waiting on another tree's, named by
//! that tree and its step; and `held` takes no lock, a lock a test holds staying held across it.

mod support;

use support::runs::{bracketed, hold, lock_files, locked, passed, start_in, verb_in, worktree};
use support::seats::text;
use support::start::{TABLE, said, with_agent_classes};
use support::steps::{held, with_steps, within};

/// The fixture whose one step `a` waits for `go`.
fn fixture() -> tempfile::TempDir {
    let d = with_steps(TABLE, &[bracketed("a", true, "")], &[]);
    with_agent_classes(d.path());
    d
}

#[test]
fn held_names_a_start_s_own_part_while_the_start_lock_is_held() {
    // Mutation: a `held` that reads the record alone answers the passed start before it and exits 0.
    let d = fixture();
    let root = d.path();
    passed(&start_in(root, root, "startup"));
    std::fs::write(root.join("go"), "").unwrap();
    passed(&verb_in(root, root, &["wait"]));
    assert_eq!(held(root).status.code(), Some(0));
    let lock = hold(&lock_files(root)[2]);
    let out = held(root);
    assert_eq!(out.status.code(), Some(2), "{}", said(&out));
    assert!(text(&out).contains("own part runs"), "{}", said(&out));
    assert!(
        text(&out)
            .trim_end()
            .ends_with(&format!("`homma start wait --dir {}`", root.display())),
        "{}",
        said(&out)
    );
    drop(lock);
}

#[test]
fn held_names_the_step_that_runs_with_its_seconds_so_far() {
    // Mutation: the line of the steps in general names no step and no seconds.
    let d = fixture();
    let root = d.path();
    passed(&start_in(root, root, "startup"));
    assert!(within(30, || text(&held(root)).contains("`a` runs")));
    let out = held(root);
    std::fs::write(root.join("go"), "").unwrap();
    assert_eq!(out.status.code(), Some(2), "{}", said(&out));
    assert!(text(&out).contains("s so far"), "{}", said(&out));
    assert!(
        text(&out)
            .trim_end()
            .ends_with(&format!("`homma start wait --dir {}`", root.display())),
        "{}",
        said(&out)
    );
    passed(&verb_in(root, root, &["wait"]));
}

#[test]
fn held_in_a_tree_whose_steps_wait_names_the_tree_and_the_step_that_run() {
    // Mutation: a `held` that does not read the clone's run lock's file says only that steps run.
    let d = fixture();
    let root = d.path();
    let parent = tempfile::tempdir().unwrap();
    let other = worktree(root, parent.path(), "other");
    passed(&start_in(root, root, "startup"));
    assert!(within(30, || text(&held(root)).contains("`a` runs")));
    passed(&start_in(root, &other, "startup"));
    let out = verb_in(root, &other, &["held"]);
    std::fs::write(root.join("go"), "").unwrap();
    assert_eq!(out.status.code(), Some(2), "{}", said(&out));
    let line = text(&out);
    assert!(
        line.contains("wait on the steps of the tree") && line.contains("`a`"),
        "{line}"
    );
    // The repair is the other tree's wait, over the workspace directory as it lies in that tree.
    assert!(
        line.trim_end()
            .ends_with(&format!("`homma start wait --dir {}`", other.display())),
        "{line}"
    );
    passed(&verb_in(root, &other, &["wait"]));
}

#[test]
fn each_of_the_tree_s_three_locks_alone_keeps_owed_steps_from_reading_as_ended() {
    // Mutation: a probe that leaves any one of the three locks untried reads the steps held by it
    // alone as a run that ended.
    let d = fixture();
    let root = d.path();
    passed(&start_in(root, root, "startup"));
    std::fs::write(root.join("go"), "").unwrap();
    passed(&verb_in(root, root, &["wait"]));
    support::start::edit_record(root, |table| {
        let steps = table.get_mut("steps").unwrap().as_array_mut().unwrap();
        steps[0].as_table_mut().unwrap().insert(
            "outcome".to_string(),
            toml::Value::String("pending".to_string()),
        );
    });
    let out = held(root);
    assert!(
        text(&out).contains("ended before them"),
        "the control, no lock held: {}",
        said(&out)
    );
    let files = lock_files(root);
    for file in &files[.. 3] {
        let lock = hold(file);
        let out = held(root);
        drop(lock);
        assert_eq!(out.status.code(), Some(2), "{}", said(&out));
        assert!(
            !text(&out).contains("ended before them"),
            "{} alone: {}",
            file.display(),
            said(&out)
        );
    }
}

#[test]
fn held_takes_no_lock_and_each_lock_a_test_holds_stays_held_across_it() {
    // Mutation: a probe that waits for a lock rather than trying it once never returns while the
    // test holds it; one that breaks a lock it finds held leaves it free.
    let d = fixture();
    let root = d.path();
    passed(&start_in(root, root, "startup"));
    std::fs::write(root.join("go"), "").unwrap();
    passed(&verb_in(root, root, &["wait"]));
    let files = lock_files(root);
    let held_locks: Vec<std::fs::File> = files.iter().map(|f| hold(f)).collect();
    let out = held(root);
    assert_eq!(out.status.code(), Some(2), "{}", said(&out));
    for file in &files {
        assert!(locked(file), "{} stays held", file.display());
    }
    drop(held_locks);
    assert_eq!(held(root).status.code(), Some(0));
}
