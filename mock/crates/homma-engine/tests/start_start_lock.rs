//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A start waiting on the tree's start lock: its first write left its source in the record, killed
//! there it leaves that and nothing owed, the next start runs as any, and a start that binds after
//! it keeps that source.

mod support;

use support::runs::{hold, lock_files, passed};
use support::seats::text;
use support::start::{TABLE, environment, said, sources};
use support::steps::{held, marks, ran, wait, with_steps, within};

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
    let mut waiting = std::process::Command::new(assert_cmd::cargo::cargo_bin("homma-engine"));
    waiting
        .arg("--config")
        .arg(root.join("homma.toml"))
        .arg("start")
        .current_dir(root)
        .env_remove("CLAUDE_PROJECT_DIR")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    for (name, value) in environment(root, &[]) {
        match value {
            Some(value) => waiting.env(name, value),
            None => waiting.env_remove(name),
        };
    }
    let mut child = waiting.spawn().unwrap();
    {
        use std::io::Write;
        let mut input = child.stdin.take().unwrap();
        input.write_all(b"{\"source\":\"resume\"}").unwrap();
    }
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
