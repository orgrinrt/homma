//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A caller that stops homma while the model runs leaves no process of the call.
#![cfg(target_os = "linux")]

mod support;

use std::fs;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use rustix::process::{Pid, Signal, kill_process};
use support::ended::{Groups, answers, reaper};
use support::reading::Space;

/// The engine asked a question whose model writes its number, starts a process of its own and then
/// runs `then`; and the number, which is its group's.
fn asked(space: &Space, groups: &mut Groups, then: &str) -> (Child, i32) {
    homma_fixture::script(
        &space.aside("model"),
        &format!(
            "#!/bin/sh\ncat > /dev/null\nsleep 300 > /dev/null 2>&1 &\necho $$ > {pid}.new\nmv \
             {pid}.new {pid}\n{then}\n",
            pid = space.aside("pid").display()
        ),
        0o755,
    );
    space.write("one.md", "alpha is first\n");
    let mut engine = Command::new(assert_cmd::cargo::cargo_bin("homma-engine"))
        .current_dir(&space.root)
        .env("HOME", space.aside(""))
        .args(["ask", "--of=one.md", "which"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let until = Instant::now() + Duration::from_secs(20);
    while Instant::now() < until {
        if let Ok(text) = fs::read_to_string(space.aside("pid")) {
            let group = text.trim().parse().unwrap();
            groups.keep(group);
            return (engine, group);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let _ = engine.kill();
    let _ = engine.wait();
    panic!("the model wrote its number");
}

/// The processes of the group `number` that still run, by their command.
fn running(number: i32) -> Vec<String> {
    fs::read_dir("/proc")
        .unwrap()
        .flatten()
        .filter_map(|entry| fs::read_to_string(entry.path().join("stat")).ok())
        .filter_map(|stat| {
            let (before, after) = stat.rsplit_once(") ")?;
            let fields: Vec<&str> = after.split_whitespace().collect();
            // The state, the parent and the group follow the name; one ended and not yet reaped is Z.
            (fields[0] != "Z" && fields[2] == number.to_string()).then(|| before.to_string())
        })
        .collect()
}

fn gone_within(number: i32, secs: u64) -> Vec<String> {
    let until = Instant::now() + Duration::from_secs(secs);
    loop {
        let left = running(number);
        if left.is_empty() || Instant::now() > until {
            return left;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

// Mutation that fails it: no guard in the call's group, or one that heeds a signal homma could handle.
#[test]
fn a_stopped_ask_leaves_no_process_of_its_call() {
    reaper();
    for signal in [Signal::KILL, Signal::TERM, Signal::INT] {
        let space = Space::new();
        let mut groups = Groups::default();
        let (mut engine, group) = asked(&space, &mut groups, "sleep 300");
        // The guard joins the group after its leader; the test stops a call that is under way.
        let until = Instant::now() + Duration::from_secs(10);
        while running(group).len() < 4 && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(answers(group));
        kill_process(
            Pid::from_raw(i32::try_from(engine.id()).unwrap()).unwrap(),
            signal,
        )
        .unwrap();
        engine.wait().unwrap();
        assert_eq!(gone_within(group, 10), Vec::<String>::new(), "{signal:?}");
    }
}

// Mutation that fails it: a guard that is never told, which ends what a call left on purpose, or one
// never waited on.
#[test]
fn a_call_that_ends_as_it_should_leaves_no_guard_and_ends_nothing_it_left() {
    reaper();
    let space = Space::new();
    let mut groups = Groups::default();
    let (mut engine, group) = asked(
        &space,
        &mut groups,
        "printf '%s\\n' '{\"is_error\":false,\"result\":\"Answer: not in the files.\"}'",
    );
    assert!(engine.wait().unwrap().success());
    let left = running(group);
    assert!(left.len() == 1 && left[0].contains("sleep"), "{left:?}");
}

// Mutation that fails it: a guard told and waited on, which one a signal stopped never hears.
#[test]
fn a_guard_a_signal_stopped_does_not_hold_homma() {
    reaper();
    let space = Space::new();
    let mut groups = Groups::default();
    let (mut engine, group) = asked(
        &space,
        &mut groups,
        "trap '' TSTP\nsleep 0.3\nkill -TSTP 0\nprintf '%s\\n' '{\"is_error\":false,\"result\":\"Answer: \
         not in the files.\"}'",
    );
    let until = Instant::now() + Duration::from_secs(20);
    let ended = loop {
        let ended = engine.try_wait().unwrap();
        if ended.is_some() || Instant::now() > until {
            break ended;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let _ = engine.kill();
    let _ = engine.wait();
    assert!(ended.is_some_and(|status| status.success()), "{ended:?}");
    assert!(running(group).iter().all(|name| name.contains("sleep")));
}
