//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A run ended while a step's program runs on: the next process of the steps of the same tree, after
//! a start that binds, or of another tree of the clone, ends that step's group before its first
//! step, its line in its own tree's record and printed by `homma start show`; a group whose leader is
//! gone, one whose leader's start time differs and one recorded under another boot are each left
//! running and said.

#![cfg(target_os = "linux")]

mod support;

use std::path::Path;

use support::ended::{Groups, answers, ended_within, kill, pids, reaper, runs_on};
use support::runs::{lock_files, passed, start_in, verb_in, worktree};
use support::seats::text;
use support::start::{TABLE, at, said, with_agent_classes};
use support::steps::{show, wait, with_steps};

/// The fixture whose one step `a` runs on at its first run, having started `extra`, and ends at
/// once at a later one.
fn fixture(extra: &str) -> tempfile::TempDir {
    let d = with_steps(TABLE, &[runs_on("a", extra, "")], &[]);
    with_agent_classes(d.path());
    d
}

/// The first run of `a` begun and its process of the steps killed, the program running on in its
/// group, which the guard keeps: the number of the group.
fn ended_while_a_runs(root: &Path, groups: &mut Groups) -> i32 {
    let out = at(root, "startup");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let (leader, runner) = pids(root, "a");
    groups.keep(leader);
    kill(runner);
    assert!(answers(leader), "the program runs on in its group");
    leader
}

/// What `homma start show` prints for the tree `tree` of the clone at `root`.
fn shown(root: &Path, tree: &Path) -> String {
    text(&verb_in(root, tree, &["show"]))
}

/// The file of the clone's run lock with `change` made to its group, written back.
fn edit_group(root: &Path, change: impl FnOnce(&mut toml::value::Table)) {
    let file = &lock_files(root)[3];
    let mut value: toml::Value = toml::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
    change(value.get_mut("group").unwrap().as_table_mut().unwrap());
    std::fs::write(file, toml::to_string(&value).unwrap()).unwrap();
}

/// The step's program ended by the kill sent to its group, waited for at most ten seconds and out of
/// the guard once waited on.
fn ended_by_the_kill(leader: i32, groups: &mut Groups) {
    let status = groups
        .waited(leader, 10)
        .expect("the left program was ended");
    assert_eq!(status.terminating_signal(), Some(9), "{status:?}");
}

#[test]
fn the_first_process_after_a_start_that_binds_ends_the_group_its_run_left() {
    // Mutation: a process of the steps that does not read the file, or reads it after writing its own
    // tree into it, leaves the program running, and `ended_within` sees it end by no kill.
    reaper();
    let d = fixture("");
    let root = d.path();
    let mut groups = Groups::default();
    let leader = ended_while_a_runs(root, &mut groups);
    passed(&at(root, "startup"));
    passed(&wait(root));
    ended_by_the_kill(leader, &mut groups);
    let printed = text(&show(root));
    assert!(
        printed.contains("step `a` ran, and the step's group") && printed.contains("was ended"),
        "{printed}"
    );
}

#[test]
fn a_process_of_another_tree_ends_the_group_and_says_so_in_its_own_record() {
    // Mutation: a line written into the record of the tree the file names, or into none, leaves the
    // other tree's `show` without it.
    reaper();
    let d = fixture("");
    let root = d.path();
    let parent = tempfile::tempdir().unwrap();
    let other = worktree(root, parent.path(), "other");
    let mut groups = Groups::default();
    let leader = ended_while_a_runs(root, &mut groups);
    let out = start_in(root, &other, "startup");
    passed(&out);
    passed(&verb_in(root, &other, &["wait"]));
    ended_by_the_kill(leader, &mut groups);
    let there = shown(root, &other);
    assert!(there.contains("was ended"), "{there}");
    let main = git_dir_named(root);
    assert!(there.contains(&main), "the line names the tree: {there}");
    assert!(
        !shown(root, root).contains("was ended"),
        "nowhere else: {}",
        shown(root, root)
    );
}

/// The git directory of the clone at `root`, as the line names it.
fn git_dir_named(root: &Path) -> String {
    support::runs::git_dir(root).display().to_string()
}

#[test]
fn a_group_whose_leader_is_gone_is_left_running_and_said() {
    // Mutation: a group ended where a process of its number is not required ends the member, and the
    // group no longer answers.
    reaper();
    let d = fixture("sleep 300 > /dev/null 2>&1 & echo $! > member;");
    let root = d.path();
    let mut groups = Groups::default();
    let leader = ended_while_a_runs(root, &mut groups);
    let member: i32 = std::fs::read_to_string(root.join("member"))
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    // The leader ends and is waited on here; the member keeps the group.
    std::fs::write(root.join("go.a"), "").unwrap();
    let status = ended_within(leader, 10).expect("the leader ended");
    assert_eq!(status.exit_status(), Some(0), "{status:?}");
    passed(&at(root, "startup"));
    passed(&wait(root));
    let printed = text(&show(root));
    assert!(
        printed.contains("was left: no process has its number"),
        "{printed}"
    );
    assert!(answers(leader), "the group still answers");
    groups.end(leader);
    kill(member);
}

#[test]
fn a_group_whose_leader_s_start_time_differs_is_left_running_and_said() {
    // Mutation: a group ended by its number alone, its leader's start time not compared, no longer
    // answers.
    reaper();
    let d = fixture("");
    let root = d.path();
    let mut groups = Groups::default();
    let leader = ended_while_a_runs(root, &mut groups);
    edit_group(root, |group| {
        let started = group["started"].as_integer().unwrap();
        group.insert("started".into(), toml::Value::Integer(started + 1));
    });
    passed(&at(root, "startup"));
    passed(&wait(root));
    let printed = text(&show(root));
    assert!(
        printed.contains("was left: the process of its number has another start time"),
        "{printed}"
    );
    assert!(answers(leader), "the group still answers");
    groups.end(leader);
}

#[test]
fn a_group_recorded_under_another_boot_is_left_running_and_said() {
    // Mutation: a group ended with the boot not compared no longer answers.
    reaper();
    let d = fixture("");
    let root = d.path();
    let mut groups = Groups::default();
    let leader = ended_while_a_runs(root, &mut groups);
    edit_group(root, |group| {
        assert!(group.contains_key("boot"), "the system reports a boot id");
        group.insert(
            "boot".into(),
            toml::Value::String("00000000-0000-0000-0000-000000000000".into()),
        );
    });
    passed(&at(root, "startup"));
    passed(&wait(root));
    let printed = text(&show(root));
    assert!(
        printed.contains("was left: it was recorded under another boot"),
        "{printed}"
    );
    assert!(answers(leader), "the group still answers");
    groups.end(leader);
}
