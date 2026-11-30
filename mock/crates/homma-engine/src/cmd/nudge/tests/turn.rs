//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! A row stopping the end of a turn, written as the host's block.

use super::*;

impl Ws {
    fn end(&self, event: &str, now: u64) -> Option<Value> {
        let payload = json!({
            "session_id": "s1",
            "hook_event_name": event,
            "stop_hook_active": false,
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
    for t in [0, 1] {
        assert_eq!(
            blocked(&ws.end("Stop", t)),
            "turn the task on\ntrig_1 is off"
        );
    }
    assert_eq!(ws.logged("refused").len(), 2);
    ws.script("scripts/off", "cat > /dev/null\nexit 1");
    assert_eq!(ws.end("Stop", 2), None, "nothing is off, so the turn ends");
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
    assert_eq!(ws.end("Stop", 1), None);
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
