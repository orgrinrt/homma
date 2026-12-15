//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The guards a swap runs: which the host's settings register, how their
//! matchers are read, and how they are run.

use std::time::{Duration, Instant};

use super::*;
use crate::cmd::util::bounded::GRACE;

/// A refusing guard on `matcher`, and whether the stopped grep was swapped in
/// for its marker or refused.
fn refused_on(matcher: &str) -> bool {
    let ws = Ws::new(GREP);
    ws.guard(matcher, "hooks/no", "cat > /dev/null\necho no >&2\nexit 2");
    denied(&ws.shell(0, "grep -r foo ."));
    let out = ws.shell(1, ": searched-first why");
    let o = out.as_ref().unwrap();
    o["hookSpecificOutput"]["permissionDecision"] == "deny"
}

#[test]
fn a_matcher_of_names_is_a_list_split_on_bars_and_commas_with_spaces_trimmed() {
    assert!(refused_on("Edit, Bash"), "a comma list");
    assert!(refused_on("Edit | Bash"), "a spaced bar list");
    assert!(refused_on("Bash"), "one name");
    // a list naming no tool of the call takes nothing, which is the control
    assert!(!refused_on("Edit, Write"));
    // and a name that is part of the tool's is not the tool's
    assert!(!refused_on("Bas"));
}

#[test]
fn any_other_matcher_is_an_expression_matching_anywhere_in_the_name() {
    assert!(refused_on("as.?"), "a partial match takes the tool");
    assert!(refused_on("^Ba"));
    // an expression matching nowhere in the name takes nothing, which is the control
    assert!(!refused_on("^as"));
}

#[test]
fn a_matcher_that_does_not_compile_swaps_nothing() {
    let ws = Ws::new(GREP);
    ws.guard("(Bash", "hooks/no", "cat > /dev/null\nexit 0");
    denied(&ws.shell(0, "grep -r foo ."));
    let said = denied(&ws.shell(1, ": searched-first why"));
    assert!(said.contains("does not compile"), "{said}");
    assert_eq!(ws.shell(2, "grep -r foo ."), None, "the answer stands");
}

#[test]
fn a_guard_leaving_a_process_running_returns_within_its_limit_and_grace() {
    let ws = Ws::new(GREP);
    ws.guard("Bash", "hooks/bg", "cat > /dev/null\nsleep 30 &\nexit 0");
    denied(&ws.shell(0, "grep -r foo ."));
    let start = Instant::now();
    swapped(&ws.shell(1, ": searched-first why"));
    let took = start.elapsed();
    assert!(
        took < GRACE + Duration::from_secs(3),
        "the swap waited {took:?}"
    );
}

#[test]
fn the_managed_policy_and_its_drop_ins_register_guards() {
    let no = json!({"hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [
        {"type": "command", "command": "cat > /dev/null; echo managed >&2; exit 2"}
    ]}]}})
    .to_string();
    for rel in ["managed/managed-settings.json", "managed/managed-settings.d/10-team.json"] {
        let ws = Ws::new(GREP);
        ws.settings_at(rel, &no);
        denied(&ws.shell(0, "grep -r foo ."));
        assert!(
            denied(&ws.shell(1, ": searched-first why")).contains("managed"),
            "{rel}"
        );
    }
    // a plugin the policy turns on hides its hooks
    let ws = Ws::new(GREP);
    ws.settings_at(
        "managed/managed-settings.json",
        r#"{"enabledPlugins": {"guard@market": true}}"#,
    );
    denied(&ws.shell(0, "grep -r foo ."));
    assert!(denied(&ws.shell(1, ": searched-first why")).contains("guard@market"));
    // a drop-in that is not json is no guard, which is the control
    let ws = Ws::new(GREP);
    ws.settings_at("managed/managed-settings.d/notes.txt", "exit 2");
    denied(&ws.shell(0, "grep -r foo ."));
    swapped(&ws.shell(1, ": searched-first why"));
}

#[test]
fn a_command_written_in_two_files_runs_once() {
    let ws = Ws::new(GREP);
    let runs = ws.root().join("runs");
    ws.script(
        "hooks/count",
        &format!("cat > /dev/null\necho run >> '{}'", runs.display()),
    );
    let hooks = json!({"hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [
        {"type": "command", "command": ws.root().join("hooks/count").display().to_string()}
    ]}]}})
    .to_string();
    ws.settings_at(".claude/settings.json", &hooks);
    ws.settings_at("user/settings.json", &hooks);
    denied(&ws.shell(0, "grep -r foo ."));
    swapped(&ws.shell(1, ": searched-first why"));
    assert_eq!(std::fs::read_to_string(&runs).unwrap(), "run\n");
}

#[test]
fn the_guards_run_at_once() {
    let ws = Ws::new(GREP);
    // each waits up to five seconds for the other's mark, so one after the other takes five
    let wait = |me: &str, other: &str| {
        format!(
            "cat > /dev/null\ntouch '{me}'\nfor _ in $(seq 50); do [ -e '{other}' ] && exit 0; sleep \
             0.1; done\nexit 0",
            me = ws.root().join(me).display(),
            other = ws.root().join(other).display()
        )
    };
    ws.script("hooks/a", &wait("a", "b"));
    ws.script("hooks/b", &wait("b", "a"));
    ws.guards(json!([{"matcher": "Bash", "hooks": [
        {"type": "command", "command": ws.root().join("hooks/a").display().to_string()},
        {"type": "command", "command": ws.root().join("hooks/b").display().to_string()},
    ]}]));
    denied(&ws.shell(0, "grep -r foo ."));
    let start = Instant::now();
    swapped(&ws.shell(1, ": searched-first why"));
    assert!(
        start.elapsed() < Duration::from_secs(4),
        "{:?}",
        start.elapsed()
    );
}

#[test]
fn a_guard_runs_in_the_calls_cwd_with_the_project_as_its_project_dir() {
    let ws = Ws::new(GREP);
    let seen = ws.root().join("seen");
    ws.guard(
        "Bash",
        "hooks/where",
        &format!(
            "cat > /dev/null\n{{ pwd -P; printf '%s\\n' \"$CLAUDE_PROJECT_DIR\"; }} > '{}'",
            seen.display()
        ),
    );
    let sub = ws.root().join("sub");
    std::fs::create_dir_all(&sub).unwrap();
    let call = |now: u64, command: &str, cwd: &Path| {
        let payload = json!({
            "session_id": "s1",
            "tool_name": "Bash",
            "cwd": cwd.display().to_string(),
            "tool_input": {"command": command},
        });
        ws.ask_at(now, "PreToolUse", &payload.to_string())
    };
    let real = |p: &Path| p.canonicalize().unwrap().display().to_string();
    denied(&call(0, "grep -r foo .", &sub));
    swapped(&call(1, ": searched-first why", &sub));
    assert_eq!(
        std::fs::read_to_string(&seen).unwrap(),
        format!("{}\n{}\n", real(&sub), ws.root().display())
    );
    // a cwd that is not there runs it in the project, which is the control
    denied(&call(2, "grep -r bar .", &ws.root().join("gone")));
    swapped(&call(3, ": searched-first why", &ws.root().join("gone")));
    assert!(
        std::fs::read_to_string(&seen)
            .unwrap()
            .starts_with(&format!("{}\n", real(ws.root()))),
    );
}
