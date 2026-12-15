//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! A row stopping the end of a turn, written as the host's block.

use super::*;

impl Ws {
    fn end(&self, event: &str, now: u64) -> Option<Value> {
        self.end_held(event, now, false)
    }

    /// The end of a turn, `held` saying the turn goes on from a hook's block, as
    /// the host says on the `Stop` that follows one.
    fn end_held(&self, event: &str, now: u64, held: bool) -> Option<Value> {
        let payload = json!({
            "session_id": "s1",
            "hook_event_name": event,
            "stop_hook_active": held,
        });
        self.ask_at(now, event, &payload.to_string())
    }
}

/// The text of a block, failing where the output is anything else.
fn blocked(v: &Option<Value>) -> String {
    let out = v.as_ref().expect("the turn was held");
    assert_eq!(out["decision"], "block", "{out}");
    assert!(out.get("hookSpecificOutput").is_none(), "{out}");
    out["reason"].as_str().unwrap().to_string()
}

const HOLD: &str = "[[nudges]]\nname = \"hold\"\nevent = \"Stop\"\nwhen = \"scripts/off\"\nsays = \
                    \"turn the task on\"\nstrength = \"refuse\"\n";

#[test]
fn a_refusing_row_on_stop_holds_the_turn_while_its_predicate_applies() {
    let ws = Ws::new(HOLD);
    ws.script(
        "scripts/off",
        "cat > /dev/null\necho 'trig_1 is off'\nexit 0",
    );
    // the host says the turn goes on from a block on every `Stop` after the first
    for t in [0, 1] {
        assert_eq!(
            blocked(&ws.end_held("Stop", t, t > 0)),
            "turn the task on\ntrig_1 is off"
        );
    }
    assert_eq!(ws.logged("refused").len(), 2);
    ws.script("scripts/off", "cat > /dev/null\nexit 1");
    assert_eq!(
        ws.end_held("Stop", 2, true),
        None,
        "nothing is off, so the turn ends"
    );
}

#[test]
fn a_subagent_s_end_is_held_the_same_way() {
    let ws = Ws::new(
        "[[nudges]]\nname = \"report\"\nevent = \"SubagentStop\"\nsays = \"hand back \
         first\"\nstrength = \"refuse\"\n",
    );
    assert_eq!(blocked(&ws.end("SubagentStop", 0)), "hand back first");
    assert_eq!(ws.end("Stop", 0), None, "a row is on its own event only");
}

#[test]
fn a_once_row_on_stop_lets_the_turn_end_when_it_is_ended_again() {
    let ws = Ws::new(
        "[[nudges]]\nname = \"look\"\nevent = \"Stop\"\nsays = \"look back first\"\nstrength = \
         \"once\"\nttl = \"10m\"\n",
    );
    let said = blocked(&ws.end("Stop", 0));
    assert!(said.starts_with("look back first\n"), "{said}");
    assert!(said.contains("end it again"), "{said}");
    assert!(!said.contains("call again"), "{said}");
    assert_eq!(ws.end_held("Stop", 1, true), None);
    assert_eq!(ws.logged("answered").len(), 1);
}

#[test]
fn a_stop_of_a_call_is_still_the_deny() {
    let ws = Ws::new(HOLD);
    // the same rows answer a call's stop in the deny, which no block is
    let ws_call = Ws::new(
        "[[nudges]]\nname = \"no\"\ntools = \"Bash\"\nsays = \"no\"\nstrength = \"refuse\"\n",
    );
    let out = ws_call.shell(0, "ls").unwrap();
    assert!(out.get("decision").is_none(), "{out}");
    assert_eq!(out["hookSpecificOutput"]["hookEventName"], "PreToolUse");
    assert_eq!(denied(&Some(out)), "no");
    assert_eq!(ws.shell(0, "ls"), None, "a row on `Stop` takes no call");
}

const LOOK: &str = "[[nudges]]\nname = \"look\"\nevent = \"Stop\"\nsays = \"look back first\"\nstrength \
                    = \"once\"\nttl = \"10m\"\n";

// Mutation: a taken answer kept past its `ttl`, or the flag the host sets read
// as an answer, lets every later turn end unstopped.
#[test]
fn a_once_row_on_stop_stops_the_turn_again_once_its_answer_has_lapsed() {
    let ws = Ws::new(LOOK);
    blocked(&ws.end("Stop", 0));
    assert_eq!(ws.end_held("Stop", 1, true), None, "ended again");
    // the answer taken at 1 lets the turn end until 601
    assert_eq!(ws.end("Stop", 600), None);
    let said = blocked(&ws.end("Stop", 601));
    assert!(said.starts_with("look back first\n"), "{said}");
    assert_eq!(ws.logged("stopped").len(), 2);
}

// Mutation: a stop kept past its `ttl` takes a late end as its answer.
#[test]
fn a_turn_ended_again_after_the_stop_has_lapsed_is_stopped_again() {
    let ws = Ws::new(LOOK);
    blocked(&ws.end("Stop", 0));
    // the host's flag says a hook held the turn, which is not this row's answer
    blocked(&ws.end_held("Stop", 600, true));
    assert_eq!(ws.logged("answered").len(), 0);
    assert_eq!(ws.end_held("Stop", 601, true), None, "ended again in time");
}

// Mutation: a reminder on a turn's end written as added context, which the
// host reads as a reason to keep the turn going.
#[test]
fn a_reminder_on_a_turn_s_end_is_said_to_the_person_and_holds_nothing() {
    for event in ["Stop", "SubagentStop"] {
        let ws = Ws::new(&format!(
            "[[nudges]]\nname = \"say\"\nevent = \"{event}\"\nsays = \"the task is \
             off\"\nstrength = \"inform\"\n"
        ));
        let out = ws.end(event, 0).expect("the reminder is said");
        assert_eq!(out, json!({"systemMessage": "the task is off"}), "{event}");
        assert_eq!(ws.end(event, 1), None, "{event}: said once within its ttl");
    }
    // a call's reminder is still added context
    let ws = Ws::new("[[nudges]]\nname = \"say\"\nsays = \"look\"\nstrength = \"inform\"\n");
    let out = ws.shell(0, "ls").unwrap();
    assert_eq!(out["hookSpecificOutput"]["additionalContext"], "look");
    assert!(out.get("systemMessage").is_none(), "{out}");
}
