//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A call whose hook gives no answer, the whole way through the binary: a row of the user place,
//! the settings file homma writes from it, and what the verb that runs a session's hooks as the host
//! does makes of the call. A program stands in for the hook that reads a shell call, and ends in the
//! two ways a reading ends with no answer.
#![cfg(unix)]

mod support;

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use support::bin;
use support::seats::{put, run_git, seat, text};
use support::surface::{config, edit, over, present, user};

/// A stop whose marker has the stopped call swapped in past the session's hooks.
const NUDGE: &str = "\n[[agent.nudges]]\nname = \"asked\"\ntools = \"Bash\"\nmatches = \
                     '^make\\s'\nsays = \"ask first\"\nstrength = \"once\"\nanswer = \
                     \"asked-first\"\nttl = \"10m\"\n";

/// The hook's program: it takes the call it is handed and says nothing of it.
const OUTLASTS: &str = "#!/bin/sh\ncat > /dev/null\nexec sleep 30\n";
const ENDS_ON_A_SIGNAL: &str = "#!/bin/sh\ncat > /dev/null\nkill -ABRT $$\n";

/// What the verb said of the shell call `command`: the fields of its answer.
fn said(root: &Path, command: &str) -> serde_json::Value {
    let payload = serde_json::json!({
        "session_id": "s",
        "tool_name": "Bash",
        "tool_input": { "command": command },
    });
    let out = bin()
        .arg("--dir")
        .arg(root)
        .args(["agent", "nudge", "PreToolUse"])
        .env("CLAUDE_CONFIG_DIR", config(root))
        .env_remove("CLAUDE_PROJECT_DIR")
        .write_stdin(payload.to_string())
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", text(&out));
    let answer: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    answer["hookSpecificOutput"].clone()
}

/// What becomes of a call whose hook is `program`, its row's handler being `handler`.
fn made_of_a_call(program: &str, handler: &str) -> serde_json::Value {
    let d = present();
    let root = d.path();
    edit(
        root,
        "homma.toml",
        "run = \"scripts/watch\"",
        &format!("run = \"scripts/watch\"\nhandler = {{ {handler} }}\n{NUDGE}"),
    );
    // The verb runs no hook where a plugin that is on may hold others, and the fixture has one.
    edit(
        root,
        "lists/building.json",
        "\"fixture-tools@fixture-market\": true",
        "\"fixture-tools@fixture-market\": false",
    );
    put(root, "scripts/watch", program);
    let script = root.join("scripts/watch");
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    run_git(root, &["add", "homma.toml", "lists", "scripts/watch"]);
    run_git(root, &[
        "commit",
        "-q",
        "-m",
        "a guard that gives no answer",
    ]);
    let bound = seat(root, None, &["bind"]);
    assert!(bound.status.success(), "{}", text(&bound));
    let written = over(root, &["write"]);
    assert!(written.status.success(), "{}", text(&written));
    let hooks = user(root)["hooks"]["PreToolUse"][0]["hooks"].clone();
    assert!(
        hooks[0]["command"]
            .as_str()
            .is_some_and(|c| c.starts_with(&script.display().to_string())),
        "{hooks}"
    );
    assert_eq!(said(root, "make all")["permissionDecision"], "deny");
    said(root, ": asked-first the answer was no")
}

/// Whether the guard's failure is what refused the call `answer` is of.
fn refused_by_the_failure(answer: &serde_json::Value) -> bool {
    answer["permissionDecision"] == "deny"
        && answer["permissionDecisionReason"]
            .as_str()
            .is_some_and(|why| why.contains("scripts/watch") && why.contains("onFailure"))
}

/// Whether the call `answer` is of goes on as the call that was stopped.
fn goes_on(answer: &serde_json::Value) -> bool {
    answer["permissionDecision"] != "deny" && answer["updatedInput"]["command"] == "make all"
}

// Mutation that fails it: the rule not carried onto the registration, or a hook past its time read
// as one with no objection.
#[test]
fn a_call_whose_hook_outlasts_its_time_is_refused_where_the_row_says_so() {
    let held = made_of_a_call(OUTLASTS, "timeout = 1, onFailure = \"block\"");
    assert!(refused_by_the_failure(&held), "{held}");
    // The control: the same hook with no rule lets the call go on.
    let loose = made_of_a_call(OUTLASTS, "timeout = 1");
    assert!(goes_on(&loose), "{loose}");
}

// Mutation that fails it: the rule not carried onto the registration, or a hook a signal ended read
// as one with no objection.
#[test]
fn a_call_whose_hook_ends_on_a_signal_is_refused_where_the_row_says_so() {
    let held = made_of_a_call(ENDS_ON_A_SIGNAL, "onFailure = \"block\"");
    assert!(refused_by_the_failure(&held), "{held}");
    // The control: the same hook with no rule lets the call go on.
    let loose = made_of_a_call(ENDS_ON_A_SIGNAL, "timeout = 5");
    assert!(goes_on(&loose), "{loose}");
}
