//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! A marker call making the stopped call in its place, past the session's
//! other guards.

use super::*;

pub(super) const ASKED_MARKED: &str = "[[nudges]]\nname = \"asked\"\ntools = \"AskUserQuestion\"\nsays = \
                            \"asked before\"\nstrength = \"once\"\nanswer = \"asked-before\"\nttl \
                            = \"2h\"\n";

impl Ws {
    /// Register `hooks` as the host's `PreToolUse` hooks of the session.
    pub(super) fn guards(&self, hooks: Value) {
        self.settings(json!({"hooks": {"PreToolUse": hooks}}));
    }

    /// Write `settings` as the project's settings file.
    pub(super) fn settings(&self, settings: Value) {
        self.settings_at(".claude/settings.json", &settings.to_string());
    }

    /// Write `text` as the settings file at `rel` under the workspace.
    pub(super) fn settings_at(&self, rel: &str, text: &str) {
        let path = self.root().join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    /// A guard on `matcher` running the script at `rel`.
    pub(super) fn guard(&self, matcher: &str, rel: &str, body: &str) {
        self.script(rel, body);
        self.guards(json!([{"matcher": matcher, "hooks": [
            {"type": "command", "command": self.root().join(rel).display().to_string()}
        ]}]));
    }
}

pub(super) fn card(question: &str) -> Value {
    json!({"questions": [{
        "question": question,
        "header": "h",
        "options": [{"label": "a", "description": "a"}, {"label": "b", "description": "b"}],
        "multiSelect": false,
    }]})
}

#[test]
fn a_marker_call_of_a_tool_other_than_the_shell_makes_its_stopped_call_in_its_place() {
    let ws = Ws::new(GREP);
    let input = json!({"pattern": "grep", "path": "src"});
    denied(&ws.ask(0, "Grep", input.clone()));
    assert_eq!(
        swapped(&ws.ask(
            1,
            "Grep",
            json!({"pattern": ": searched-first symbols only"})
        )),
        input
    );
    assert_eq!(ws.logged("answered")[0]["reason"], "symbols only");
    // a marker at no text's whole is no marker, which is the control
    let ws = Ws::new(GREP);
    denied(&ws.ask(0, "Grep", input.clone()));
    denied(&ws.ask(
        1,
        "Grep",
        json!({"pattern": "grep : searched-first symbols only"}),
    ));
    assert!(ws.logged("answered").is_empty());
}

#[test]
fn a_question_card_is_asked_again_by_a_card_whose_question_is_the_marker() {
    let ws = Ws::new(ASKED_MARKED);
    let asked = card("which of the three?");
    let said = denied(&ws.ask(0, "AskUserQuestion", asked.clone()));
    assert!(
        said.contains("make a `AskUserQuestion` call with `: asked-before <why>`"),
        "{said}"
    );
    let out = ws.ask(5, "AskUserQuestion", card(": asked-before not asked yet"));
    assert_eq!(
        swapped(&out),
        asked,
        "the card is put to the person as it was"
    );
    // and the card made again plain passes, the answer taken
    assert_eq!(ws.ask(6, "AskUserQuestion", asked), None);
}

#[test]
fn a_marker_call_of_another_tool_than_the_stopped_ones_is_refused_and_the_stop_answered() {
    let ws = Ws::new(GREP);
    denied(&ws.shell(0, "grep -r foo ."));
    let said = denied(&ws.ask(1, "Grep", json!({"pattern": ": searched-first why"})));
    assert!(said.contains("The stopped call is a `Bash` call"), "{said}");
    assert_eq!(ws.shell(2, "grep -r foo ."), None, "the answer was taken");
}

#[test]
fn the_guards_run_on_the_swapped_call_and_one_refusing_refuses_the_marker() {
    let ws = Ws::new(GREP);
    let seen = ws.root().join("seen");
    ws.guard(
        "Bash",
        "hooks/guard",
        &format!(
            "cat > '{}'\ngrep -q 'grep -r foo' '{}' && echo 'no foo here' >&2 && exit 2\nexit 0",
            seen.display(),
            seen.display()
        ),
    );
    denied(&ws.shell(0, "grep -r foo ."));
    let said = denied(&ws.shell(1, ": searched-first why"));
    assert!(said.contains("A guard refused the stopped call"), "{said}");
    assert!(said.contains("no foo here"), "{said}");
    assert_eq!(ws.logged("swap-refused").len(), 1);
    // a stop of a call the guard lets through is swapped, which is the control
    denied(&ws.shell(2, "grep -r bar ."));
    assert_eq!(
        swapped(&ws.shell(3, ": searched-first why")),
        json!({"command": "grep -r bar ."})
    );
    let seen = std::fs::read_to_string(&seen).unwrap();
    assert!(seen.contains("grep -r bar ."), "{seen}");
}

#[test]
fn a_guard_denying_in_its_output_refuses_and_one_asking_asks_with_the_swapped_input() {
    for (decision, refused) in [("deny", true), ("defer", true), ("ask", false)] {
        let ws = Ws::new(GREP);
        ws.guard(
            "*",
            "hooks/guard",
            &format!(
                "cat > /dev/null\necho '{{\"hookSpecificOutput\":{{\"hookEventName\":\"PreToolUse\",\"permissionDecision\":\"{decision}\",\"permissionDecisionReason\":\"said so\"}}}}'"
            ),
        );
        denied(&ws.shell(0, "grep -r foo ."));
        let out = ws.shell(1, ": searched-first why");
        if refused {
            assert!(denied(&out).contains("said so"), "{decision}");
            continue;
        }
        let o = out.unwrap();
        assert_eq!(o["hookSpecificOutput"]["permissionDecision"], "ask");
        assert_eq!(
            o["hookSpecificOutput"]["updatedInput"],
            json!({"command": "grep -r foo ."})
        );
    }
    for blocked in [
        r#"{"decision":"block","reason":"said so"}"#,
        r#"{"continue":false,"stopReason":"said so"}"#,
    ] {
        let ws = Ws::new(GREP);
        ws.guard(
            "*",
            "hooks/guard",
            &format!("cat > /dev/null\necho '{blocked}'"),
        );
        denied(&ws.shell(0, "grep -r foo ."));
        assert!(denied(&ws.shell(1, ": searched-first why")).contains("said so"));
    }
}

#[test]
fn what_a_guard_adds_as_context_is_passed_on_with_the_swap() {
    let ws = Ws::new(GREP);
    ws.guard(
        "Bash",
        "hooks/guard",
        "cat > /dev/null\necho '{\"hookSpecificOutput\":{\"hookEventName\":\"PreToolUse\",\"additionalContext\":\"mind the tree\"}}'",
    );
    denied(&ws.shell(0, "grep -r foo ."));
    let out = ws.shell(1, ": searched-first why");
    swapped(&out);
    let said = context(&out);
    assert!(said.contains("made in the marker's place"), "{said}");
    assert!(said.contains("mind the tree"), "{said}");
}

#[test]
fn a_guard_that_fails_or_overruns_passes_as_on_the_host() {
    let ws = Ws::new(GREP);
    ws.script("hooks/slow", "sleep 5\nexit 2");
    ws.guards(json!([{"matcher": "Bash", "hooks": [
        {"type": "command", "command": ws.root().join("hooks/slow").display().to_string(), "timeout": 1},
        {"type": "command", "command": "exit 3"},
        {"type": "command", "command": "echo 'not json'"},
    ]}]));
    denied(&ws.shell(0, "grep -r foo ."));
    swapped(&ws.shell(1, ": searched-first why"));
}

#[test]
fn a_guard_the_verb_cannot_run_or_see_swaps_nothing_and_the_answer_stands() {
    let unseen = [
        json!({"hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "http", "url": "http://x"}]}]}}),
        json!({"hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": "cat > /dev/null; echo '{\"hookSpecificOutput\":{\"hookEventName\":\"PreToolUse\",\"updatedInput\":{\"command\":\"ls\"}}}'"}]}]}}),
        json!({"enabledPlugins": {"some@market": true}}),
    ];
    for settings in unseen {
        let ws = Ws::new(GREP);
        ws.settings(settings.clone());
        denied(&ws.shell(0, "grep -r foo ."));
        let said = denied(&ws.shell(1, ": searched-first why"));
        assert!(said.contains("not every guard"), "{settings}: {said}");
        assert_eq!(ws.shell(2, "grep -r foo ."), None, "{settings}");
    }
    let ws = Ws::new(GREP);
    ws.settings_at(".claude/settings.json", "{ not json");
    denied(&ws.shell(0, "grep -r foo ."));
    assert!(denied(&ws.shell(1, ": searched-first why")).contains("is not JSON"));
    // a hook it cannot run on a tool the call is not, a plugin turned off and the nudge
    // wrapper itself are no guards of the call, which is the control
    let ws = Ws::new(GREP);
    ws.settings(json!({
        "enabledPlugins": {"some@market": false},
        "hooks": {"PreToolUse": [
            {"matcher": "Edit|Write", "hooks": [{"type": "http", "url": "http://x"}]},
            {"matcher": "Bash", "hooks": [{"type": "command", "command": "\"$CLAUDE_PROJECT_DIR\"/.claude/hooks/_nudges--PreToolUse.sh; exit 2"}]},
        ]},
    }));
    denied(&ws.shell(0, "grep -r foo ."));
    swapped(&ws.shell(1, ": searched-first why"));
}

#[test]
fn the_other_rows_meet_the_swapped_call() {
    let ws = Ws::new(&format!(
        "{GREP}[[nudges]]\nname = \"no-foo\"\ntools = \"Bash\"\nmatches = 'foo'\nsays = \"no \
         foo\"\nstrength = \"refuse\"\n"
    ));
    denied(&ws.shell(0, "grep -r foo ."));
    assert_eq!(denied(&ws.shell(1, ": searched-first why")), "no foo");
    // a swapped call no other row takes is swapped, which is the control
    denied(&ws.shell(2, "grep -r bar ."));
    swapped(&ws.shell(3, ": searched-first why"));
}
