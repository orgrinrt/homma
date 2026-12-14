//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The repair a line of `held` names passes: the call of the shell tool whose command is, byte for
//! byte, the repair the line names exits 0 and prints nothing, and every other call, input or key left
//! unset is answered as with no input. A passed start passes every call and reads none. Every run
//! sets or unsets the variable of the project directory for its child process alone.

mod support;

use std::path::Path;
use std::time::{Duration, Instant};

use support::runs::{hold, lock_files, passed, start_in, verb_in};
use support::seats::{put, text};
use support::start::{TABLE, at, run, said};
use support::steps::{held, marks, step, wait, waits_for_go, with_steps};

/// The `[start]` table the passes are read with, `extra` after it.
fn table(extra: &str) -> String {
    format!(
        "{TABLE}call_tool_field = [\"tool_name\"]\ncall_command_field = [\"tool_input\", \
         \"command\"]\nshell_tool = \"Bash\"\n{extra}"
    )
}

/// The fixture whose seat runs `own`, over `table`.
fn fixture(table: &str, own: &[(String, String)]) -> tempfile::TempDir {
    with_steps(table, own, &[])
}

/// A call of `tool` with `command`, as the host hands it to a hook, with fields beside the command
/// that a pass does not read.
fn call(tool: &str, command: &str) -> String {
    serde_json::json!({
        "session_id": "s",
        "tool_name": tool,
        "tool_input": {"command": command, "timeout": 5, "run_in_background": false},
    })
    .to_string()
}

/// `homma start held` over `root` with `input` on its input.
fn held_on(root: &Path, input: &str) -> std::process::Output {
    run(root, &["held"], input, &[])
}

/// The repair a line ends on: the last text between backticks.
fn repair_of(line: &str) -> String {
    let body = line
        .trim_end()
        .strip_suffix('`')
        .expect("ends on a command");
    body[body.rfind('`').unwrap() + 1 ..].to_string()
}

/// Every state `held` holds in that has a repair, each a fixture with the line it says.
fn states(table: &str) -> Vec<(&'static str, tempfile::TempDir)> {
    let mut all = Vec::new();
    // No start ran.
    all.push(("no start ran", fixture(table, &[marks("a", "")])));
    // A start refused at the config.
    let d = fixture(table, &[marks("a", "")]);
    put(d.path(), "homma.local.toml", "[session\n");
    assert_eq!(at(d.path(), "startup").status.code(), Some(1));
    all.push(("refused", d));
    // A step that failed.
    let d = fixture(table, &[step("a_broken", &["sh", "-c", "exit 1"], "")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(1));
    all.push(("failed", d));
    // A start that stopped.
    let d = fixture(table, &[step(
        "a",
        &["sh", "-c", "echo halt here; exit 2"],
        "",
    )]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(2));
    all.push(("stopped", d));
    // A step that runs; its `go` file is written by the test that is done with it.
    let d = fixture(table, &[waits_for_go("a", "")]);
    passed(&start_in(d.path(), d.path(), "startup"));
    all.push(("runs", d));
    all
}

// Mutation: a pass that compares the call with a repair kept apart from the line, or one that
// reads the command of another field, fails the first assertion of a state; one that passes a call
// by its start of the command, its end, or a part of it, fails the held cases; one that lets a call
// of another tool through fails the tool case; an input that is no object, or a call lacking a
// field, that passes fails the last cases.
#[test]
fn the_pass_is_the_repair_a_line_names_and_nothing_near_it() {
    for (state, d) in states(&table("")) {
        let root = d.path();
        let line = text(&held_on(root, ""));
        let repair = repair_of(&line);
        assert!(repair.starts_with("homma start"), "{state}: {line}");
        // The repair itself, with fields beside the command that are neither read nor kept.
        let out = held_on(root, &call("Bash", &repair));
        assert_eq!(out.status.code(), Some(0), "{state}: {}", said(&out));
        assert_eq!(text(&out), "", "{state}: nothing is printed");
        // Everything near it is held, the line the same words as with no input.
        let near = [
            call("Bash", &format!(" {repair}")),
            call("Bash", &format!("{repair} ")),
            call("Bash", &format!("{repair} x")),
            call("Bash", &format!("x {repair}")),
            call("Bash", &format!("{repair}; true")),
            call("Bash", &format!("cd /tmp && {repair}")),
            call("Bash", &format!("{repair} /tmp")),
            call("Bash", &repair[.. repair.len() - 1]),
            call("Bash", &repair.to_uppercase()),
            call("Read", &repair),
            call("bash", &repair),
            "not json".to_string(),
            "[1]".to_string(),
            String::new(),
            serde_json::json!({"tool_name": "Bash"}).to_string(),
            serde_json::json!({"tool_input": {"command": repair}}).to_string(),
            serde_json::json!({"tool_name": "Bash", "tool_input": {"command": 3}}).to_string(),
        ];
        for input in near {
            let out = held_on(root, &input);
            assert_eq!(
                out.status.code(),
                Some(2),
                "{state}: {input}: {}",
                said(&out)
            );
            assert!(
                text(&out).starts_with("the calls are held:") && !text(&out).contains("not read"),
                "{state}: {input}: {}",
                said(&out)
            );
        }
        if state == "runs" {
            std::fs::write(root.join("go"), "").unwrap();
            passed(&verb_in(root, root, &["wait"]));
        }
    }
}

// Mutation: a pass that goes on where a key is unset, with no tool or no command field to compare,
// passes the repair here, which fails each assertion.
#[test]
fn the_pass_answers_a_key_left_unset_as_with_no_input() {
    for left_out in ["call_tool_field", "call_command_field", "shell_tool"] {
        let kept: Vec<&str> = [
            "call_tool_field = [\"tool_name\"]",
            "call_command_field = [\"tool_input\", \"command\"]",
            "shell_tool = \"Bash\"",
        ]
        .into_iter()
        .filter(|l| !l.starts_with(left_out))
        .collect();
        let table = format!("{TABLE}{}\n", kept.join("\n"));
        let d = fixture(&table, &[marks("a", "")]);
        let repair = repair_of(&text(&held_on(d.path(), "")));
        let out = held_on(d.path(), &call("Bash", &repair));
        assert_eq!(out.status.code(), Some(2), "{left_out}: {}", said(&out));
        assert!(
            !text(&out).contains("not read"),
            "{left_out}: {}",
            said(&out)
        );
    }
}

/// `homma start held` over `root` begun with its input open and written nothing, the test's own
/// child, which it ends where it does not end itself.
fn spawned_open(root: &Path) -> std::process::Child {
    let mut cmd = std::process::Command::new(support::bin().get_program());
    cmd.arg("--config")
        .arg(root.join("homma.toml"))
        .args(["start", "held"])
        .current_dir(root)
        .env_remove("CLAUDE_PROJECT_DIR")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null());
    for (name, value) in support::start::environment(root, &[]) {
        match value {
            Some(value) => cmd.env(name, value),
            None => cmd.env_remove(name),
        };
    }
    cmd.spawn().unwrap()
}

/// Waits for `child` to end within `within`, killing it where it does not, and returns what it
/// printed and its code, none where it had to be killed.
fn ended(mut child: std::process::Child, within: Duration) -> (String, Option<i32>, bool) {
    let began = Instant::now();
    let mut on_time = true;
    while child.try_wait().unwrap().is_none() {
        if began.elapsed() > within {
            on_time = false;
            child.kill().unwrap();
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let out = child.wait_with_output().unwrap();
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        out.status.code(),
        on_time,
    )
}

// A timed wait is what shows the bound: the input is left open and silent, so the read ends only at
// `[start] call_seconds`, one second. The bound on this test is a minute, which load does not
// reach; the assertion is on the line the end of the read adds and on the exit, never on a clock.
// Mutation: a read with no bound waits for ever and the child is killed at the minute, which fails
// the first assertion; one that treats the cut read as a whole one holds with no word of it and
// fails the second; one that passes a call it did not read whole fails the third.
#[test]
fn the_pass_reads_a_call_left_open_to_its_bound_and_says_it_was_not_read_whole() {
    let d = fixture(&table(""), &[marks("a", "")]);
    let child = spawned_open(d.path());
    let (printed, code, on_time) = ended(child, Duration::from_secs(60));
    assert!(on_time, "the read of the call ended at its bound");
    assert_eq!(code, Some(2), "{printed}");
    assert!(
        printed.contains("the call was not read whole") && printed.contains("no repair could pass"),
        "{printed}"
    );
    assert!(printed.starts_with("the calls are held:"), "{printed}");
}

// A timed wait again: the bound of the table is an hour, so a read of this input would not end in
// the minute given, and the verb must not read it. Mutation: a `held` that reads its input before it
// knows whether the calls are held waits the hour, and fails the assertion that it ended in time.
#[test]
fn the_pass_of_a_passed_start_reads_no_input_and_passes_every_call() {
    let d = fixture(&table("call_seconds = 3600\n"), &[marks("a", "")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    assert_eq!(held(d.path()).status.code(), Some(0));
    // Any call passes, and an input that is no JSON passes too.
    for input in [call("Bash", "ls"), call("Read", "x"), "not json".to_string()] {
        let out = held_on(d.path(), &input);
        assert_eq!(out.status.code(), Some(0), "{input}: {}", said(&out));
        assert_eq!(text(&out), "", "{input}");
    }
    // An input left open and never written: the verb answers without reading it.
    let child = spawned_open(d.path());
    let (printed, code, on_time) = ended(child, Duration::from_secs(60));
    assert!(on_time, "a passed start reads no input");
    assert_eq!(code, Some(0), "{printed}");
    assert_eq!(printed, "");
}

// Mutation: a state whose line says no repair passes, answered by a pass of the command it names,
// passes the call here and fails the exit.
#[test]
fn the_pass_holds_the_call_where_no_repair_passes_and_where_the_act_differs() {
    let d = fixture(&table(""), &[marks("a", ""), marks("b", "prompt = true")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(3));
    let out = held_on(d.path(), &call("Bash", "homma start prompt --text"));
    assert_eq!(out.status.code(), Some(2), "{}", said(&out));
    // A start's own part, held by a test: the repair is a wait, which passes, and a start does not.
    let d = fixture(&table(""), &[marks("a", "")]);
    passed(&start_in(d.path(), d.path(), "startup"));
    passed(&verb_in(d.path(), d.path(), &["wait"]));
    let lock = hold(&lock_files(d.path())[2]);
    let line = text(&held_on(d.path(), ""));
    let wait_repair = repair_of(&line);
    assert!(wait_repair.starts_with("homma start wait"), "{line}");
    let out = held_on(d.path(), &call("Bash", &wait_repair));
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let start_repair = wait_repair.replace("start wait", "start");
    let out = held_on(d.path(), &call("Bash", &start_repair));
    assert_eq!(out.status.code(), Some(2), "{}", said(&out));
    drop(lock);
}
