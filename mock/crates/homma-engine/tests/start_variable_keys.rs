//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Each variable of the host is one key of `[start]`: `homma capture` with no `--session` reads the
//! variable `session_variable` names, and the tree law and the nudge's guards read the one
//! `project_variable` names, each over a key set to another name than the host's. Every run sets or
//! unsets the variables for its child process alone.

mod support;

use std::path::{Path, PathBuf};

use support::seats::{run_git, text};
use support::start::{TABLE, run_in};
use support::steps::{marks, with_steps};
use support::{bin, git};

const SAID: &str = r#"{"type":"user","uuid":"a","timestamp":"2026-09-24T14:00:00Z","origin":{"kind":"human"},"message":{"content":"hello there"}}"#;
const MORE: &str = r#"{"type":"user","uuid":"b","timestamp":"2026-09-24T15:00:00Z","origin":{"kind":"human"},"message":{"content":"and more"}}"#;

/// The name the tests give the host's variable of the session's id, in place of the host's own.
const SESSION: &str = "GLADE_SESSION";
/// The name the tests give the host's variable of the project directory.
const PROJECT: &str = "GLADE_PROJECT";

// Mutation: a capture that reads the host's literal variable and not the key's reads `headless`,
// the session of the decoy variable, and writes the later capture, which fails the first assertion
// by finding no file of the earlier one.
#[test]
fn capture_reads_the_session_the_key_names_and_not_the_hosts_own_variable() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("ws");
    let home = dir.path().join("home");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::create_dir_all(&home).unwrap();
    std::fs::write(
        root.join("homma.toml"),
        format!(
            "[workspace]\nname = \"ws\"\n\n[paths]\ncaptures = \"notes/said\"\n\n[start]\n\
             session_variable = \"{SESSION}\"\n"
        ),
    )
    .unwrap();
    let real = root.canonicalize().unwrap();
    let name: String = real
        .to_string_lossy()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let own = home.join(".claude/projects").join(name);
    std::fs::create_dir_all(&own).unwrap();
    std::fs::write(own.join("running.jsonl"), format!("{SAID}\n")).unwrap();
    std::fs::write(own.join("headless.jsonl"), format!("{MORE}\n")).unwrap();
    bin()
        .env("HOME", &home)
        .env("TZ", "UTC")
        .env("CLAUDE_CODE_SESSION_ID", "headless")
        .env(SESSION, "running")
        .current_dir(&root)
        .args(["-c", root.join("homma.toml").to_str().unwrap(), "capture"])
        .args(["--title", "Inside"])
        .assert()
        .success();
    let body = std::fs::read_to_string(root.join("notes/said/202609241400_inside.md"))
        .expect("the session the key's variable names is the one read");
    assert!(body.contains("source: running\n"), "{body}");
    assert!(!root.join("notes/said/202609241500_inside.md").exists());
}

/// The fixture over the key `project_variable` set to [`PROJECT`], started in its main tree, and a
/// linked worktree made inside the main tree's directory, which holds no record.
fn keyed() -> (tempfile::TempDir, PathBuf) {
    let table = format!("{TABLE}project_variable = \"{PROJECT}\"\n");
    let d = with_steps(&table, &[marks("a", "")], &[]);
    let started = run_in(
        d.path(),
        d.path(),
        None,
        &[],
        "{\"source\":\"startup\"}",
        &[],
    );
    assert_eq!(started.status.code(), Some(0), "{}", text(&started));
    let waited = run_in(d.path(), d.path(), None, &["wait"], "", &[]);
    assert_eq!(waited.status.code(), Some(0), "{}", text(&waited));
    let inner = d.path().join("inner");
    run_git(d.path(), &[
        "worktree",
        "add",
        "-q",
        "-b",
        "inner",
        inner.to_str().unwrap(),
    ]);
    (d, inner)
}

// Mutation: a verb that reads the host's literal variable and not the key's judges the main tree
// there, which passes, and fails the first assertion; one that reads the key's variable and falls
// back on the literal one where the key's is unset judges the worktree there, held, and fails the
// second.
#[test]
fn the_tree_judged_is_the_one_the_variable_the_key_names_gives() {
    let (d, inner) = keyed();
    // The host's own variable names the main tree, which has a start; the key's names the worktree,
    // which has none, so the calls are held there.
    let out = run_in(d.path(), d.path(), Some(d.path()), &["held"], "", &[(
        PROJECT,
        inner.to_str().unwrap(),
    )]);
    assert_eq!(out.status.code(), Some(2), "{}", text(&out));
    assert!(text(&out).contains("no start ran"), "{}", text(&out));
    // The control: the host's literal variable alone names no tree once the key names another
    // variable, so the working directory is judged, which is the main tree, passing.
    let out = run_in(d.path(), d.path(), Some(&inner), &["held"], "", &[]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
}

const ROW: &str = "[workspace]\nname = \"w\"\npath = \".\"\n\n[[agent.nudges]]\nname = \
                   \"search-first\"\ntools = \"Bash\"\nmatches = '\\bgrep\\s'\nsays = \"search \
                   first\"\nstrength = \"once\"\nanswer = \"searched-first\"\nttl = \"10m\"\n\n\
                   [start]\nproject_variable = \"GLADE_PROJECT\"\n";

/// What the verb printed for one shell call, `GLADE_PROJECT` naming `project` and the host's own
/// variable of the project absent.
fn nudge(root: &Path, project: &Path, config: &Path, command: &str) -> String {
    let payload = serde_json::json!({
        "session_id": "s",
        "tool_name": "Bash",
        "tool_input": {"command": command},
    });
    let out = bin()
        .env_remove("CLAUDE_PROJECT_DIR")
        .env(PROJECT, project)
        .env("CLAUDE_CONFIG_DIR", config)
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

// Mutation: guards read from the directory of the host's literal variable, which is unset, find the
// workspace's own settings, which hold none, and run no guard, which fails the first assertion; a
// guard given the project under the literal name and not the key's fails the second.
#[test]
fn the_guards_read_and_are_given_the_project_under_the_variable_the_key_names() {
    let ws = tempfile::tempdir().unwrap();
    assert!(
        git()
            .args(["init", "-q", "-b", "main"])
            .current_dir(ws.path())
            .status()
            .unwrap()
            .success()
    );
    std::fs::write(ws.path().join("homma.toml"), ROW).unwrap();
    let project = tempfile::tempdir().unwrap();
    let config = tempfile::tempdir().unwrap();
    let seen = project.path().join("seen");
    let script = project.path().join("guard.sh");
    std::fs::write(
        &script,
        format!(
            "#!/bin/sh\ncat > /dev/null\nprintf '%s\\n%s\\n' \"$GLADE_PROJECT\" \
             \"${{CLAUDE_PROJECT_DIR:-unset}}\" > '{}'\n",
            seen.display()
        ),
    )
    .unwrap();
    let mut mode = std::fs::metadata(&script).unwrap().permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut mode, 0o755);
    std::fs::set_permissions(&script, mode).unwrap();
    std::fs::create_dir_all(project.path().join(".claude")).unwrap();
    std::fs::write(
        project.path().join(".claude/settings.json"),
        serde_json::json!({"hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [
            {"type": "command", "command": script.display().to_string()}
        ]}]}})
        .to_string(),
    )
    .unwrap();
    let stop = nudge(ws.path(), project.path(), config.path(), "grep -r foo .");
    assert!(stop.contains("deny"), "{stop}");
    nudge(
        ws.path(),
        project.path(),
        config.path(),
        ": searched-first no hit",
    );
    let said = std::fs::read_to_string(&seen)
        .expect("the guard of the project the key's variable names ran");
    assert_eq!(
        said,
        format!("{}\nunset\n", project.path().display()),
        "the guard is given the project under the key's name alone"
    );
}
