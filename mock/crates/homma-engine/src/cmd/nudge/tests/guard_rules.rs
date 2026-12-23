//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! How a guard of a swap is started, and what is made of one that fails, held to what the host does.

use serde_json::{Value, json};

use super::guards::marked_card_past;

/// A guard's line that prints `object` and ends with 0.
fn prints(object: &str) -> String {
    format!("cat > /dev/null; printf '%s\\n' '{object}'")
}

/// The marked card past one command hook of `fields`, which `command` is put in: swapped in, or the
/// refusal.
fn past_command(command: &str, fields: &Value) -> Result<Value, String> {
    let mut hook = fields.clone();
    hook["type"] = json!("command");
    hook["command"] = json!(command);
    marked_card_past(&[hook])
}

#[test]
fn a_guard_whose_failure_blocks_refuses_the_swap_in_each_way_it_fails() {
    // Mutation: the field unread, or any one way of failing read as no objection.
    let ways = [
        ("exits 1", "cat > /dev/null; exit 1", json!({})),
        ("is not there", "/nonexistent/guard", json!({})),
        ("cannot start", "/nonexistent/guard", json!({"args": []})),
        (
            "exits 1 and allows",
            "cat > /dev/null; echo '{\"hookSpecificOutput\": {\"hookEventName\": \"PreToolUse\", \
             \"permissionDecision\": \"allow\"}}'; exit 1",
            json!({}),
        ),
        (
            "ends on a signal",
            "cat > /dev/null; kill -ABRT $$",
            json!({}),
        ),
        (
            "runs over",
            "cat > /dev/null; sleep 20",
            json!({"timeout": 1}),
        ),
        (
            "runs over a part of a second",
            "cat > /dev/null; sleep 5",
            json!({"timeout": 0.5}),
        ),
        (
            "prints a decision the host has no word for",
            "cat > /dev/null; echo '{\"hookSpecificOutput\": {\"permissionDecision\": \"maybe\"}}'",
            json!({}),
        ),
        (
            "prints a reason that is no text",
            "cat > /dev/null; echo '{\"hookSpecificOutput\": {\"permissionDecisionReason\": 1}}'",
            json!({}),
        ),
        (
            "prints a field of another kind",
            "cat > /dev/null; echo '{\"continue\": \"no\"}'",
            json!({}),
        ),
    ];
    for (way, command, fields) in ways {
        let with = |rule: &str| {
            let mut fields = fields.clone();
            fields["onFailure"] = json!(rule);
            past_command(command, &fields)
        };
        let blocked = with("block");
        assert!(
            blocked.as_ref().is_err_and(|w| w.contains("onFailure")),
            "{way}: {blocked:?}"
        );
        // The controls: the same guard with the field unset, and set to go on, lets it through.
        assert!(past_command(command, &fields).is_ok(), "{way}, unset");
        assert!(with("continue").is_ok(), "{way}, set to go on");
    }
}

#[test]
fn a_guard_whose_failure_blocks_and_that_does_not_fail_lets_the_swap_through() {
    // Mutation: every answer of such a guard read as a failure, plain text among them.
    let block = json!({"onFailure": "block"});
    for command in [
        "cat > /dev/null",
        "cat > /dev/null; echo looked at it",
        "cat > /dev/null; echo '[1, 2]'",
        "cat > /dev/null; echo '{\"systemMessage\": \"seen\"}'",
    ] {
        let got = past_command(command, &block);
        assert!(got.is_ok(), "{command}: {got:?}");
    }
    // And its own refusal is said as the guard's, not as a failure.
    let refused = past_command("cat > /dev/null; echo mine >&2; exit 2", &block).unwrap_err();
    assert!(
        refused.contains("mine") && !refused.contains("onFailure"),
        "{refused}"
    );
}

#[test]
fn a_guard_that_prints_a_decision_is_read_by_it_whatever_its_exit() {
    // Mutation: the output of a guard that exits other than 0 left unread.
    let says = |decision: &str| {
        format!(
            "cat > /dev/null; echo '{{\"hookSpecificOutput\": {{\"hookEventName\": \"PreToolUse\", \
             \"permissionDecision\": \"{decision}\", \"permissionDecisionReason\": \"mine\"}}}}'; \
             exit 1"
        )
    };
    let refused = past_command(&says("deny"), &json!({}));
    assert!(
        refused.as_ref().is_err_and(|w| w.contains("mine")),
        "{refused:?}"
    );
    assert!(past_command(&says("allow"), &json!({})).is_ok());
}

#[test]
fn a_guard_with_an_argument_list_is_started_with_it_and_with_no_shell() {
    // Mutation: the list dropped, joined into a shell's line, or the project's name left in it.
    let dir = tempfile::tempdir().unwrap();
    let (seen, guard) = (dir.path().join("seen"), dir.path().join("guard"));
    homma_fixture::script(
        &guard,
        &format!(
            "#!/bin/sh\ncat > /dev/null\nprintf '%s\\n' \"$@\" > '{}'\n[ \"$1\" != refuse ] || exit 2\n",
            seen.display()
        ),
        0o755,
    );
    let guard = guard.display().to_string();
    let args = json!({"args": ["one two", "$HOME; exit 2", "it's", "${CLAUDE_PROJECT_DIR}/x"]});
    assert!(past_command(&guard, &args).is_ok());
    let read = std::fs::read_to_string(&seen).unwrap();
    let lines: Vec<&str> = read.lines().collect();
    assert_eq!(lines[.. 3], ["one two", "$HOME; exit 2", "it's"]);
    assert!(
        lines[3].starts_with('/') && lines[3].ends_with("/x"),
        "{read}"
    );
    // A guard that refuses by what its list says does so.
    assert!(past_command(&guard, &json!({"args": ["refuse"]})).is_err());
    // An empty list is a list: the command is a program's name and no shell line.
    let line = "cat > /dev/null; exit 2";
    assert!(past_command(line, &json!({})).is_err());
    assert!(past_command(line, &json!({"args": []})).is_ok());
}

#[test]
fn a_guard_the_verb_cannot_start_as_the_host_does_keeps_the_swap() {
    // Mutation: a list that is no list of text, or another shell, passed over and the guard run as
    // a plain line of `sh`.
    let quiet = "cat > /dev/null";
    for fields in [
        json!({"args": "one"}),
        json!({"args": ["one", 2]}),
        json!({"shell": "powershell"}),
    ] {
        let got = past_command(quiet, &fields);
        assert!(got.is_err(), "{fields}: {got:?}");
    }
    // The controls: the shell the verb runs, named; and another named beside a list, which the host
    // then does not read.
    assert!(past_command(quiet, &json!({"shell": "bash"})).is_ok());
    assert!(past_command("true", &json!({"shell": "powershell", "args": []})).is_ok());
}

#[test]
fn guards_of_one_command_that_differ_in_anything_else_each_run() {
    // Mutation: the command alone read as the hook, so the one written first stands for both.
    let fails = "cat > /dev/null; exit 1";
    let plain = json!({"type": "command", "command": fails});
    let blocks = json!({"type": "command", "command": fails, "onFailure": "block"});
    let passes = json!({"type": "command", "command": "test", "args": ["a"]});
    let refuses = json!({"type": "command", "command": "sh", "args": ["-c", "exit 2"]});
    let other = json!({"type": "command", "command": "sh", "args": ["-c", "exit 0"]});
    for pair in [[&plain, &blocks], [&other, &refuses]] {
        for order in [[0, 1], [1, 0]] {
            let got = marked_card_past(&order.map(|i| pair[i].clone()));
            assert!(got.is_err(), "{order:?} of {pair:?}: {got:?}");
        }
    }
    assert!(marked_card_past(&[plain, passes, other]).is_ok());
}

#[test]
fn guards_that_differ_in_their_limit_alone_each_run_and_one_written_twice_runs_once() {
    // Mutation: the limit left out of what is compared, or nothing compared.
    let dir = tempfile::tempdir().unwrap();
    let ran = dir.path().join("ran");
    let hook = |timeout: u64| {
        json!({
            "type": "command",
            "command": format!("cat > /dev/null; echo ran >> '{}'", ran.display()),
            "timeout": timeout,
        })
    };
    for (pair, runs) in [([5, 6], 2), ([5, 5], 1)] {
        assert!(marked_card_past(&pair.map(hook)).is_ok());
        let read = std::fs::read_to_string(&ran).unwrap();
        assert_eq!(read.lines().count(), runs, "{pair:?}");
        std::fs::remove_file(&ran).unwrap();
    }
}

#[test]
fn an_object_the_verb_cannot_parse_keeps_the_swap_under_every_rule() {
    // Mutation: one read as a failure that decides nothing, which passes over the refusal the host
    // reads in it.
    let cut = r#"{"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "deny", "permissionDecisionReason": "no \ud83d"}}"#;
    assert!(
        serde_json::from_str::<Value>(cut).is_err(),
        "the reader takes it now, so this holds nothing"
    );
    for object in [cut, r#"{"suppressOutput": 1e999}"#, r#"{"decision": }"#, "{}\n{}"] {
        for fields in [json!({}), json!({"onFailure": "continue"}), json!({"onFailure": "block"})] {
            let got = past_command(&prints(object), &fields);
            assert!(got.is_err(), "{object} under {fields}: {got:?}");
        }
    }
}

#[test]
fn an_object_of_a_shape_the_host_refuses_is_a_failure_and_a_refusal_in_one_is_still_read() {
    // Mutation: any one of the shapes let through under the rule, or a refusal passed over without it.
    let block = json!({"onFailure": "block"});
    for object in [
        r#"{"hookSpecificOutput": {"permissionDecision": "allow"}}"#,
        r#"{"hookSpecificOutput": {"hookEventName": "Stop", "permissionDecision": "allow"}}"#,
        r#"{"decision": "refuse"}"#,
        r#"{"systemMessage": 1}"#,
        r#"{"suppressOutput": "yes"}"#,
        r#"{"terminalSequence": []}"#,
    ] {
        let got = past_command(&prints(object), &block);
        assert!(
            got.as_ref().is_err_and(|w| w.contains("onFailure")),
            "{object}: {got:?}"
        );
        assert!(
            past_command(&prints(object), &json!({})).is_ok(),
            "{object}"
        );
    }
    // The controls: each of the documented shapes, whole, is taken under the rule.
    for object in [
        r#"{"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "allow"}}"#,
        r#"{"decision": "approve", "reason": "seen"}"#,
        r#"{"systemMessage": "a", "suppressOutput": true, "terminalSequence": "", "continue": true}"#,
    ] {
        let got = past_command(&prints(object), &block);
        assert!(got.is_ok(), "{object}: {got:?}");
    }
    // A refusal that names no event is one here whatever the rule.
    let refuses = r#"{"systemMessage": 1, "hookSpecificOutput": {"permissionDecision": "deny"}}"#;
    assert!(past_command(&prints(refuses), &json!({})).is_err());
}

#[test]
fn an_object_of_a_guard_that_leaves_a_process_on_its_output_refuses() {
    // Mutation: the process ended and the object read as any other.
    let allows =
        r#"{"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "allow"}}"#;
    let left = past_command(&format!("{}; sleep 30 &", prints(allows)), &json!({}));
    assert!(
        left.as_ref()
            .is_err_and(|w| w.contains("holding its output")),
        "{left:?}"
    );
    // The controls: the same with the process's output elsewhere, and one that printed no object.
    let quiet = format!("{}; sleep 30 > /dev/null 2>&1 &", prints(allows));
    assert!(past_command(&quiet, &json!({})).is_ok());
    assert!(past_command("cat > /dev/null; sleep 30 &", &json!({})).is_ok());
}

#[test]
fn a_guard_that_names_bash_is_run_by_it() {
    // Mutation: the line handed to `sh`, where it is another shell and ends the test with 0.
    let line = "cat > /dev/null; [ -n \"$BASH_VERSION\" ] && ! shopt -qo posix && exit 2; exit 0";
    assert!(past_command(line, &json!({"shell": "bash"})).is_err());
    // The control: with none named it is `sh`, which is no bash or one that keeps to the standard.
    assert!(past_command(line, &json!({})).is_ok());
}
