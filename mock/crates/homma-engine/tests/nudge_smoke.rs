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
    nudge_with(root, command, |_| {})
}

/// A workspace in no git repository: git is told to look no higher than the
/// directory the workspace sits in, wherever the temporary directory is.
fn outside_git(manifest: &str) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("homma.toml"), manifest).unwrap();
    d
}

/// homma's two roots outside any repository, each its own directory, so a test
/// can tell which one a record went to.
struct Roots {
    state: tempfile::TempDir,
    cache: tempfile::TempDir,
}

impl Roots {
    fn new() -> Roots {
        Roots {
            state: tempfile::tempdir().unwrap(),
            cache: tempfile::tempdir().unwrap(),
        }
    }
}

/// The environment of a call in `ws`, outside git, with homma's state and cache
/// roots at `roots` or, where it is none, with no variable that names either.
fn no_git<'a>(ws: &Path, roots: Option<&'a Roots>) -> impl FnOnce(&mut assert_cmd::Command) + 'a {
    let ceiling = ws.parent().unwrap().to_path_buf();
    move |c| {
        c.env("GIT_CEILING_DIRECTORIES", ceiling);
        match roots {
            Some(r) => {
                c.env("HOMMA_STATE", r.state.path())
                    .env("HOMMA_CACHE", r.cache.path())
            },
            None => {
                c.env_remove("HOMMA_STATE")
                    .env_remove("XDG_STATE_HOME")
                    .env_remove("HOMMA_CACHE")
                    .env_remove("XDG_CACHE_HOME")
                    .env_remove("HOME")
            },
        };
    }
}

fn nudge_with(root: &Path, command: &str, env: impl FnOnce(&mut assert_cmd::Command)) -> String {
    let payload = serde_json::json!({
        "session_id": "s",
        "tool_name": "Bash",
        "tool_input": {"command": command},
    });
    let mut cmd = bin();
    env(&mut cmd);
    let out = cmd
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

// Mutation: the verb returning where the workspace has no git directory prints
// nothing for the matching call; the record kept in the cache root, a root a
// cleanup sweeps, leaves the state root without `nudges` and the cache with it.
#[test]
fn outside_git_the_record_is_kept_in_the_state_root_and_the_rows_run() {
    let ws = outside_git(ROW);
    let roots = Roots::new();
    let call = |command: &str| nudge_with(ws.path(), command, no_git(ws.path(), Some(&roots)));
    assert_eq!(
        decision(&call("grep -r foo ."))["permissionDecision"],
        "deny"
    );
    // the answer is taken only where the stop was kept, so a pass here says the record was
    assert_eq!(call("grep -r foo . # searched-first no hit"), "");
    assert!(!roots.cache.path().join("nudges").exists());
    let nudges = roots.state.path().join("nudges");
    let keys: Vec<_> = std::fs::read_dir(&nudges)
        .unwrap_or_else(|e| panic!("{}: {e}", nudges.display()))
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    let dir = keys
        .iter()
        .find(|k| !k.ends_with(".log"))
        .expect("a record directory");
    assert!(nudges.join(dir).join("s.json").is_file(), "{keys:?}");
    assert!(keys.contains(&format!("{dir}.log")), "{keys:?}");
}

// Mutation: two workspaces sharing one key, say a fixed name in place of the
// digest of the root, puts both records in one directory and the count is one.
#[test]
fn two_workspaces_outside_git_keep_two_records() {
    let roots = Roots::new();
    for _ in 0 .. 2 {
        let ws = outside_git(ROW);
        nudge_with(ws.path(), "grep x f", no_git(ws.path(), Some(&roots)));
    }
    let dirs = std::fs::read_dir(roots.state.path().join("nudges"))
        .unwrap()
        .filter(|e| e.as_ref().unwrap().path().is_dir())
        .count();
    assert_eq!(dirs, 2);
}

// Mutation: the verb returning in silence where no directory can be had, as it
// did, prints nothing and the added context is missing.
#[test]
fn with_no_directory_to_keep_a_record_in_the_verb_says_so() {
    let ws = outside_git(ROW);
    let said = decision(&nudge_with(ws.path(), "ls", no_git(ws.path(), None)));
    assert_eq!(said["hookEventName"], "PreToolUse");
    let text = said["additionalContext"].as_str().unwrap();
    assert!(
        text.starts_with("The nudges keep no record here, so none of them ran"),
        "{text}"
    );
    assert!(said.get("permissionDecision").is_none(), "{said}");
}

// Mutation: the fallback taken on any failure of git keeps the record in the
// state root for a repository git refuses, and the call is denied, not told.
#[test]
fn a_repository_git_refuses_is_said_and_not_kept_outside_git() {
    let ws = outside_git(ROW);
    // a `.git` git cannot read: the root is in a repository, and git refuses it
    std::fs::write(ws.path().join(".git"), "not a gitdir line\n").unwrap();
    let roots = Roots::new();
    let said = decision(&nudge_with(
        ws.path(),
        "grep -r foo .",
        no_git(ws.path(), Some(&roots)),
    ));
    let text = said["additionalContext"].as_str().unwrap_or_default();
    assert!(
        text.starts_with("The nudges keep no record here, so none of them ran"),
        "{said}"
    );
    assert!(text.contains("gitfile"), "git's own words: {text}");
    assert!(!roots.state.path().join("nudges").exists());
}

// Mutation: the fallback taken on any refusal holding `not a git repository`
// keeps the record outside git for a checkout whose git directory is gone, and
// the call is denied, not told.
#[test]
fn a_gitfile_pointing_at_a_missing_directory_is_said_and_not_kept_outside_git() {
    let ws = outside_git(ROW);
    let gone = ws.path().join("gone-worktree");
    std::fs::write(
        ws.path().join(".git"),
        format!("gitdir: {}\n", gone.display()),
    )
    .unwrap();
    let roots = Roots::new();
    let said = decision(&nudge_with(
        ws.path(),
        "grep -r foo .",
        no_git(ws.path(), Some(&roots)),
    ));
    let text = said["additionalContext"].as_str().unwrap_or_default();
    assert!(
        text.starts_with("The nudges keep no record here, so none of them ran"),
        "{said}"
    );
    assert!(!roots.state.path().join("nudges").exists());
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
