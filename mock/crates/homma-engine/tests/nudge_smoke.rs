//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! `homma agent nudge <event>` through the binary: the manifest read from the
//! workspace, the payload on stdin and the answer on stdout, as the wrapper the
//! regen writes runs it.

use std::path::Path;

mod support;
use support::{bin, git};

const ROW: &str = "[workspace]\nname = \"w\"\npath = \".\"\n\n[[agent.nudges]]\nname = \
                   \"search-first\"\ntools = \"Bash\"\nmatches = '\\bgrep\\s'\nsays = \"search \
                   first\"\nstrength = \"once\"\nanswer = \"searched-first\"\nttl = \"10m\"\n";

/// A workspace in a git repository, since the record and the log sit in its git directory.
fn workspace(manifest: &str) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    assert!(
        git()
            .args(["init", "-q", "-b", "main"])
            .current_dir(d.path())
            .status()
            .unwrap()
            .success()
    );
    std::fs::write(d.path().join("homma.toml"), manifest).unwrap();
    d
}

/// What the verb printed for one shell call of session `s`.
fn nudge(root: &Path, command: &str) -> String {
    let payload = serde_json::json!({
        "session_id": "s",
        "tool_name": "Bash",
        "tool_input": {"command": command},
    });
    let out = bin()
        .arg("--dir")
        .arg(root)
        .args(["agent", "nudge", "PreToolUse"])
        .write_stdin(payload.to_string())
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    String::from_utf8(out).unwrap().trim().to_string()
}

fn decision(out: &str) -> serde_json::Value {
    let v: serde_json::Value = serde_json::from_str(out).unwrap_or_else(|e| panic!("{e}: {out}"));
    v["hookSpecificOutput"].clone()
}

#[test]
fn a_matching_call_is_stopped_and_the_call_carrying_the_marker_passes() {
    let ws = workspace(ROW);
    let stop = decision(&nudge(ws.path(), "grep -r foo ."));
    assert_eq!(stop["permissionDecision"], "deny");
    let why = stop["permissionDecisionReason"].as_str().unwrap();
    assert!(why.starts_with("search first"), "{why}");
    assert!(why.contains("# searched-first <why>"), "{why}");
    // the stopped command with the marker after it is the answer, and passes in silence
    assert_eq!(
        nudge(ws.path(), "grep -r foo . # searched-first no hit"),
        ""
    );
    // another grep is stopped again, which is the control
    assert_eq!(
        decision(&nudge(ws.path(), "grep -r bar ."))["permissionDecision"],
        "deny"
    );
}

#[test]
fn a_call_no_row_takes_prints_nothing() {
    let ws = workspace(ROW);
    assert_eq!(nudge(ws.path(), "ls -la"), "");
    // the control: the same workspace stops a call the row takes
    assert_eq!(
        decision(&nudge(ws.path(), "grep x f"))["permissionDecision"],
        "deny"
    );
}

#[test]
fn a_manifest_that_does_not_load_is_said_as_added_context() {
    let bad = ROW.replace("strength = \"once\"", "strength = \"sometimes\"");
    let ws = workspace(&bad);
    let said = decision(&nudge(ws.path(), "grep -r foo ."));
    assert_eq!(said["hookEventName"], "PreToolUse");
    let text = said["additionalContext"].as_str().unwrap();
    assert!(
        text.starts_with("The nudges were not read, so none of them ran"),
        "{text}"
    );
    assert!(said.get("permissionDecision").is_none(), "{said}");
}
