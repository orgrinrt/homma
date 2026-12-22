//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The guards a swap runs: which the host's settings register, how their
//! matchers are read, and how they are run.

use std::time::{Duration, Instant};

use super::replay::{ASKED_MARKED, card};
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

/// What a marker card gets where the card it answers was stopped and the settings hold `hooks` on
/// the tool: the card swapped in, or the refusal.
pub(super) fn marked_card_past(hooks: &[Value]) -> Result<Value, String> {
    let ws = Ws::new(ASKED_MARKED);
    ws.guards(json!([{"matcher": "AskUserQuestion", "hooks": hooks}]));
    denied(&ws.ask(0, "AskUserQuestion", card("which of the three?")));
    let out = ws.ask(1, "AskUserQuestion", card(": asked-before not asked yet"));
    let specific = &out.as_ref().unwrap()["hookSpecificOutput"];
    if specific["permissionDecision"] == "deny" {
        return Err(denied(&out));
    }
    Ok(swapped(&out))
}

/// A hook that calls a tool of a server with `input`, or with none written.
fn server_tool(input: Option<Value>) -> Value {
    let mut hook = json!({"type": "mcp_tool", "server": "tasks", "tool": "pause"});
    if let Some(input) = input {
        hook["input"] = input;
    }
    hook
}

// Mutation: every hook that is no command read as one the verb cannot run refuses the card.
#[test]
fn a_card_is_swapped_in_past_a_server_tool_asked_with_nothing_of_the_call() {
    let fixed = json!({"id": "task_1", "enabled": false, "cost": "$5 {or so}", "days": [1, "two"]});
    for input in [Some(fixed), Some(json!({})), None] {
        assert_eq!(
            marked_card_past(&[server_tool(input.clone())]),
            Ok(card("which of the three?")),
            "{input:?}"
        );
    }
}

// Mutation: a server's tool passed over whatever it is asked lets the card past a guard that judged
// the marker; one whose strings are read at the top alone does so for the list and the table, and
// one whose condition is not read does so where the host never asked it.
#[test]
fn a_server_tool_asked_with_a_part_of_the_call_or_with_what_does_not_read_keeps_the_swap() {
    for input in [
        json!({"text": "${tool_input.questions}"}),
        json!({"text": "of ${session_id}"}),
        json!({"texts": ["a", "${tool_input}"]}),
        json!({"in": {"deep": [{"er": "x${tool_input}"}]}}),
        json!("a text"),
        json!(["a", "list"]),
        json!(null),
    ] {
        let refused = marked_card_past(&[server_tool(Some(input.clone()))]);
        assert!(
            refused
                .as_ref()
                .is_err_and(|why| why.contains("`mcp_tool`")),
            "{input}: {refused:?}"
        );
    }
    // one with a condition is asked only where the host reads the condition to hold of the marker
    for when in [json!("AskUserQuestion"), json!("Bash(git push *)"), json!(""), json!(null)] {
        let mut hook = server_tool(Some(json!({"id": "task_1"})));
        hook["if"] = when.clone();
        let refused = marked_card_past(&[hook]);
        assert!(
            refused
                .as_ref()
                .is_err_and(|why| why.contains("`mcp_tool`")),
            "{when}: {refused:?}"
        );
    }
    // a hook of another type is handed the call, whatever it writes, and a mark that only a command
    // takes makes neither it nor a server's tool one the host does not wait for
    for hook in [
        json!({"type": "http", "input": {}}),
        json!({"type": "prompt", "input": {}}),
        json!({"type": "agent", "input": {}}),
        json!({"type": "http", "async": true}),
        json!({"type": "mcp_tool", "input": {"text": "${tool_input}"}, "async": true}),
    ] {
        let refused = marked_card_past(&[hook.clone()]);
        assert!(refused.is_err(), "{hook}: {refused:?}");
    }
}

// Mutation: a hook the host does not wait for run as a guard writes its file and refuses the card.
#[test]
fn a_hook_the_host_does_not_wait_for_is_not_run_and_refuses_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let ran = dir.path().join("ran");
    let hook = |marks: &[(&str, bool)]| {
        let command = format!("cat > /dev/null; echo ran > '{}'; exit 2", ran.display());
        let mut hook = json!({"type": "command", "command": command});
        for (mark, on) in marks {
            hook[*mark] = json!(on);
        }
        hook
    };
    for mark in ["async", "asyncRewake"] {
        let got = marked_card_past(&[hook(&[(mark, true)])]);
        assert_eq!(got, Ok(card("which of the three?")), "{mark}");
        assert!(!ran.exists(), "{mark}: it was run");
    }
    // the control: the same hook the host waits for, unmarked and marked as waited for
    for marks in [&[][..], &[("async", false), ("asyncRewake", false)]] {
        let got = marked_card_past(&[hook(marks)]);
        assert!(got.is_err() && ran.exists(), "{marks:?}: {got:?}");
        std::fs::remove_file(&ran).unwrap();
    }
    // one command written both ways is waited for in the one, whichever is written first
    for pair in [[true, false], [false, true]] {
        let got = marked_card_past(&pair.map(|on| hook(&[("async", on)])));
        assert!(got.is_err() && ran.exists(), "{pair:?}: {got:?}");
        std::fs::remove_file(&ran).unwrap();
    }
}
