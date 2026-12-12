//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The file of the clone's run lock, its group half: while a step runs it names the step's group,
//! its leader's start time and the boot; once a step ends, whole or failed, it names no group; a
//! file cut short is read as naming no group, and the process of the steps says so in its line.

#![cfg(target_os = "linux")]

mod support;

use std::path::Path;

use support::runs::{lock_files, passed};
use support::seats::text;
use support::start::{TABLE, at, said};
use support::steps::{show, step, wait, with_steps, within};

/// The file of the clone's run lock, parsed, none where it does not read.
fn file(root: &Path) -> Option<toml::Value> {
    toml::from_str(&std::fs::read_to_string(&lock_files(root)[3]).ok()?).ok()
}

/// The fixture: `a` writes its own number and its start time, field 22 of its own stat, then waits
/// for `go` and ends whole; `b` fails.
fn fixture() -> tempfile::TempDir {
    with_steps(
        TABLE,
        &[
            step(
                "a",
                &[
                    "sh",
                    "-c",
                    "echo $$ $(cut -d' ' -f22 /proc/$$/stat) > own.new; mv own.new own; until [ \
                     -e go ] || [ ! -e .git/HEAD ]; do sleep 0.05; done",
                ],
                "",
            ),
            step("b", &["sh", "-c", "exit 1"], ""),
        ],
        &[],
    )
}

#[test]
fn while_a_step_runs_the_file_names_its_group_and_once_it_ends_none() {
    // Mutations: a file written only with the tree names no group while `a` runs; a group not
    // cleared as a step ends is still named after the failed `b`.
    let d = fixture();
    let root = d.path();
    passed(&at(root, "startup"));
    assert!(within(30, || root.join("own").exists()));
    let own = std::fs::read_to_string(root.join("own")).unwrap();
    let mut own = own.split_whitespace();
    let number: i64 = own.next().unwrap().parse().unwrap();
    let started: i64 = own.next().unwrap().parse().unwrap();
    let value = file(root).expect("the file reads while a step runs");
    let group = value.get("group").expect("the file names a group");
    assert_eq!(group["step"].as_str(), Some("a"), "{value}");
    assert_eq!(group["number"].as_integer(), Some(number), "{value}");
    assert_eq!(group["started"].as_integer(), Some(started), "{value}");
    let boot = std::fs::read_to_string("/proc/sys/kernel/random/boot_id").unwrap();
    assert_eq!(group["boot"].as_str(), Some(boot.trim()), "{value}");
    std::fs::write(root.join("go"), "").unwrap();
    let waited = wait(root);
    assert_eq!(
        waited.status.code(),
        Some(1),
        "`b` failed: {}",
        said(&waited)
    );
    let value = file(root).expect("the file reads after the steps");
    assert!(value.get("tree").is_some(), "{value}");
    assert!(
        value.get("group").is_none(),
        "no group once each step ended: {value}"
    );
}

#[test]
fn a_file_cut_short_names_no_group_and_the_process_says_so() {
    // Mutation: a reader that takes a file it cannot read for one naming nothing says nothing in the
    // record.
    let d = with_steps(TABLE, &[step("a", &["true"], "")], &[]);
    let root = d.path();
    passed(&at(root, "startup"));
    passed(&wait(root));
    let path = &lock_files(root)[3];
    let whole = std::fs::read_to_string(path).unwrap();
    std::fs::write(path, &whole[.. whole.len() / 2]).unwrap();
    passed(&at(root, "startup"));
    passed(&wait(root));
    let printed = text(&show(root));
    assert!(
        printed.contains("did not read, so it names no group"),
        "{printed}"
    );
    // Read once, the file is written whole again by the process that took the lock.
    assert!(file(root).is_some());
}
