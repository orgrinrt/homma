//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The two shapes a marker counts in, and the sessions kept apart.

use super::*;

impl Ws {
    fn shell_as(&self, session: &str, now: u64, command: &str) -> Option<Value> {
        let payload = json!({
            "session_id": session,
            "tool_name": "Bash",
            "tool_input": {"command": command},
        });
        self.ask_at(now, "PreToolUse", &payload.to_string())
    }
}

/// A workspace whose grep row has stopped `grep -r foo .`.
fn stopped() -> Ws {
    let ws = Ws::new(GREP);
    denied(&ws.shell(0, "grep -r foo ."));
    ws
}

#[test]
fn a_second_line_after_the_restated_call_is_no_answer() {
    let ws = stopped();
    denied(&ws.shell(10, "grep -r foo . # searched-first why\ngrep -r secret ."));
    assert!(ws.logged("answered").is_empty());
    // the stop stands, so the stopped call is still stopped
    denied(&ws.shell(20, "grep -r foo ."));
}

#[test]
fn a_command_after_the_marker_alone_is_no_answer() {
    let ws = stopped();
    denied(&ws.shell(10, ": searched-first why; grep -r secret ."));
    assert!(ws.logged("answered").is_empty());
    denied(&ws.shell(20, "grep -r foo ."));
}

#[test]
fn the_marker_alone_with_anything_that_runs_more_answers_nothing() {
    for joined in [
        ": searched-first why && grep -r secret .",
        ": searched-first why || grep -r secret .",
        ": searched-first why | grep -r secret .",
        ": searched-first why & grep -r secret .",
        ": searched-first why\ngrep -r secret .",
        ": searched-first $(grep -r secret .)",
        ": searched-first `grep -r secret .`",
        ": searched-first why > out",
        ": searched-first why < in",
    ] {
        let ws = stopped();
        let _ = ws.shell(10, joined);
        assert!(ws.logged("answered").is_empty(), "{joined:?}");
        denied(&ws.shell(20, "grep -r foo ."));
    }
    // the marker alone is the answer, which is the control
    let ws = stopped();
    swapped(&ws.shell(10, ": searched-first why"));
    assert_eq!(ws.shell(20, "grep -r foo ."), None);
}

#[test]
fn a_different_command_before_the_marker_is_no_answer() {
    let ws = stopped();
    denied(&ws.shell(10, "grep -r secret . # searched-first why"));
    assert!(ws.logged("answered").is_empty());
    denied(&ws.shell(20, "grep -r foo ."));
}

#[test]
fn the_marker_counts_only_on_the_last_line() {
    let ws = Ws::new(GREP);
    denied(&ws.shell(0, "grep -r foo .\necho done"));
    denied(&ws.shell(10, "grep -r foo . # searched-first why\necho done"));
    assert!(ws.logged("answered").is_empty());
    // the stopped lines with the comment on the last one pass, which is the control
    let ws = Ws::new(GREP);
    denied(&ws.shell(0, "grep -r foo .\necho done"));
    assert_eq!(
        ws.shell(20, "grep -r foo .\necho done # searched-first why"),
        None
    );
    assert_eq!(ws.logged("answered")[0]["reason"], "why");
}

#[test]
fn a_comment_on_a_line_of_its_own_after_the_stopped_lines_is_the_answer() {
    let stopped = "for d in a b; do\n  grep -r foo .\ndone";
    let ws = Ws::new(GREP);
    denied(&ws.shell(0, stopped));
    assert_eq!(
        ws.shell(10, &format!("{stopped}\n# searched-first why")),
        None
    );
    assert_eq!(ws.logged("answered")[0]["reason"], "why");
    // the colon after the marker and a trailing newline are taken as in the other shape
    let ws = Ws::new(GREP);
    denied(&ws.shell(0, stopped));
    assert_eq!(
        ws.shell(10, &format!("{stopped}\n# searched-first: why\n")),
        None
    );
    assert_eq!(ws.logged("answered")[0]["reason"], "why");

    // a comment line with a line after it is not the last line
    let ws = Ws::new(GREP);
    denied(&ws.shell(0, stopped));
    denied(&ws.shell(10, &format!("{stopped}\n# searched-first why\necho done")));
    assert!(ws.logged("answered").is_empty());
    // a different command above it is no answer
    denied(&ws.shell(20, "grep -r secret .\n# searched-first why"));
    assert!(ws.logged("answered").is_empty());
    // a word joined to the marker is no marker
    denied(&ws.shell(30, &format!("{stopped}\n# searched-firstly why")));
    assert!(ws.logged("answered").is_empty());
    // a text that is only the comment line has no call above it, so it answers nothing
    assert_eq!(ws.shell(40, "# searched-first why"), None);
    assert!(ws.logged("answered").is_empty());
    // and the stop stands after all of them
    denied(&ws.shell(50, stopped));
}

#[test]
fn a_marker_joined_to_a_call_no_row_takes_passes_as_any_call_and_answers_nothing() {
    for joined in [
        ": searched-first why; ls",
        ": searched-first why & ls",
        ": searched-first why | cat",
        ": searched-first why > out",
        ": searched-first why `ls`",
        ": searched-first why\nls",
    ] {
        let ws = stopped();
        // no row takes it, so the verb says nothing of it, as of any other call
        assert_eq!(ws.shell(10, joined), None, "{joined:?}");
        assert!(ws.logged("answered").is_empty(), "{joined:?}");
        assert!(ws.logged("swapped").is_empty(), "{joined:?}");
        assert!(!ws.root().join("out").exists(), "{joined:?}");
        // the stop it was joined after still stands for the stopped call
        denied(&ws.shell(20, "grep -r foo ."));
    }
    // the marker alone is the answer, which is the control
    let ws = stopped();
    swapped(&ws.shell(10, ": searched-first why"));
    assert_eq!(ws.logged("answered").len(), 1);
}

#[test]
fn a_session_answers_only_its_own_stop() {
    let ws = Ws::new(GREP);
    denied(&ws.shell_as("one", 0, "grep -r foo ."));
    // another session has nothing stopped, so its marker answers nothing
    assert_eq!(ws.shell_as("two", 10, ": searched-first why"), None);
    assert!(ws.logged("answered").is_empty());
    denied(&ws.shell_as("one", 20, "grep -r foo ."));

    // an answer taken in one session lets only that session's call through
    swapped(&ws.shell_as("one", 30, ": searched-first why"));
    assert_eq!(ws.shell_as("one", 40, "grep -r foo ."), None);
    denied(&ws.shell_as("two", 50, "grep -r foo ."));
}

impl Ws {
    fn shell_by(&self, agent: Option<&str>, now: u64, command: &str) -> Option<Value> {
        let mut payload = json!({
            "session_id": "s1",
            "tool_name": "Bash",
            "tool_input": {"command": command},
        });
        if let Some(a) = agent {
            payload["agent_id"] = json!(a);
        }
        self.ask_at(now, "PreToolUse", &payload.to_string())
    }
}

#[test]
fn the_trailing_marker_releases_an_agents_stop_when_another_agent_of_the_session_was_stopped_since()
{
    let ws = Ws::new(GREP);
    denied(&ws.shell_by(None, 0, "grep -r foo ."));
    denied(&ws.shell_by(Some("a1"), 5, "grep -r bar ."));
    assert_eq!(
        ws.shell_by(None, 10, "grep -r foo . # searched-first why"),
        None,
        "the main agent's restated call answers its own stop"
    );
    assert_eq!(
        ws.shell_by(Some("a1"), 15, "grep -r bar . # searched-first why"),
        None,
        "and the sub-agent's its own"
    );
    // an agent's answer releases no other agent's call, which is the control: under one shared
    // record the sub-agent's answer would let this through
    denied(&ws.shell_by(Some("a2"), 20, "grep -r bar ."));
}

#[test]
fn a_colon_after_the_marker_is_taken_in_both_shapes() {
    let ws = stopped();
    assert_eq!(ws.shell(10, "grep -r foo . # searched-first: why"), None);
    assert_eq!(ws.logged("answered")[0]["reason"], "why");
    let ws = Ws::new(GREP);
    denied(&ws.shell(0, "grep -r foo ."));
    let _ = ws.shell(10, ": searched-first: why");
    assert_eq!(ws.logged("answered")[0]["reason"], "why");
    // a word joined to the marker is still no marker, which is the control
    let ws = stopped();
    denied(&ws.shell(10, "grep -r foo . # searched-firstly why"));
}

#[test]
fn a_stopped_call_ending_in_a_newline_is_answered_by_the_restated_call() {
    let ws = Ws::new(GREP);
    denied(&ws.shell(0, "grep -r foo .\n"));
    assert_eq!(ws.shell(10, "grep -r foo . # searched-first why"), None);
    assert_eq!(ws.shell(20, "grep -r foo .\n"), None);
}

#[test]
fn a_record_kept_before_agents_were_told_apart_is_the_main_agents() {
    let ws = Ws::new(GREP);
    let stopped = json!({"rows": {"grep": {"stopped": {
        "at": 0,
        "tool": "Bash",
        "text": "grep -r foo .",
        "payload": {"session_id": "s1", "tool_name": "Bash", "tool_input": {"command": "grep -r foo ."}},
    }}}});
    std::fs::create_dir_all(ws.store_dir()).unwrap();
    std::fs::write(ws.store_dir().join("s1.json"), stopped.to_string()).unwrap();
    // a sub-agent has a record of its own, so the stop is not its to answer, which is the control
    denied(&ws.shell_by(Some("a1"), 5, "grep -r foo . # searched-first why"));
    assert_eq!(
        ws.shell_by(None, 10, "grep -r foo . # searched-first why"),
        None
    );
}

/// Each character the shell's marker call cannot hold in its reason, written out here and not read
/// from the list the source keeps.
const KEPT_OUT: [&str; 7] = [";", "&", "|", "<", ">", "`", "$("];

// Mutation: the clause left out, or a character taken out of the list it is made from.
#[test]
fn a_stop_of_a_shell_call_names_each_character_its_marker_call_cannot_hold() {
    let said = denied(&Ws::new(GREP).shell(0, "grep -r foo ."));
    assert!(
        said.ends_with(
            "The reason is one line in both, and in the first it holds none of `;`, `&`, `|`, \
             `<`, `>`, a backtick or `$(`, any of which makes the call another command that \
             answers nothing."
        ),
        "{said}"
    );
}

// Mutation: a character taken out of the list the reading uses takes the reason that holds it as
// the answer. A second line is a case of its own, since the message says it as one line.
#[test]
fn each_character_the_stop_names_in_a_reason_makes_the_marker_call_answer_nothing() {
    let mut taken = Vec::new();
    for held in KEPT_OUT.into_iter().chain(["\n"]) {
        let ws = stopped();
        let _ = ws.shell(10, &format!(": searched-first one{held}two"));
        if !ws.logged("answered").is_empty() || ws.shell(20, "grep -r foo .").is_none() {
            taken.push(held);
        }
    }
    assert!(taken.is_empty(), "taken as a reason: {taken:?}");
    // the same reason restated after the command is taken, which is the control
    for held in KEPT_OUT {
        let ws = stopped();
        let restated = format!("grep -r foo . # searched-first one{held}two");
        assert_eq!(ws.shell(10, &restated), None, "{held}");
        assert_eq!(
            ws.logged("answered")[0]["reason"],
            format!("one{held}two"),
            "{held}"
        );
    }
}

// Mutation: the shell's sentence said of every tool, the one line left out of it, or a text of two
// lines read as the marker line.
#[test]
fn a_stop_of_another_tool_says_one_line_and_names_no_character() {
    let ws = Ws::new(GREP);
    let input = json!({"pattern": "grep", "path": "src"});
    let said = denied(&ws.ask(0, "Grep", input.clone()));
    assert!(
        said.ends_with(
            "make a `Grep` call with `: searched-first <why>` as one of its texts, on one line, \
             which makes the stopped call in its place."
        ),
        "{said}"
    );
    // a text of that tool runs nothing, so its reason holds each of the characters
    let every = format!(": searched-first {}", KEPT_OUT.concat());
    assert_eq!(
        swapped(&ws.ask(1, "Grep", json!({"pattern": every}))),
        input
    );
    // and a second line in it answers nothing, as the stop says
    let ws = Ws::new(GREP);
    denied(&ws.ask(0, "Grep", input.clone()));
    let _ = ws.ask(1, "Grep", json!({"pattern": ": searched-first one\ntwo"}));
    assert!(ws.logged("answered").is_empty());
    denied(&ws.ask(2, "Grep", input));
}
