//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
use super::*;
use crate::AgentTable;

fn parse(text: &str) -> Result<AgentTable, String> {
    toml::from_str::<AgentTable>(text).map_err(|e| e.to_string())
}

/// A row that loads, with `extra` lines added to it.
fn row(extra: &str) -> String {
    format!("[[nudges]]\nname = \"a\"\nsays = \"look first\"\nstrength = \"once\"\n{extra}\n")
}

#[test]
fn a_table_without_nudges_reads_as_none() {
    assert!(parse("").unwrap().nudges.is_empty());
}

#[test]
fn a_row_reads_with_its_defaults() {
    let t = parse(&row("")).unwrap();
    let n = t.nudges.iter().next().unwrap();
    assert_eq!(n.name(), "a");
    assert_eq!(n.event(), "PreToolUse");
    assert_eq!(n.matcher(), "*");
    assert_eq!(n.ttl(), Ttl::HOUR);
    assert_eq!(n.strength(), Strength::Once);
    assert!(n.takes_tool("Anything"));
    assert!(n.takes_text("anything at all"));
}

#[test]
fn tools_match_the_whole_tool_name_and_matches_any_part_of_the_text() {
    let t = parse(&row("tools = \"Bash|Grep\"\nmatches = '\\bgrep\\b'")).unwrap();
    let n = t.nudges.iter().next().unwrap();
    assert_eq!(n.matcher(), "Bash|Grep");
    assert!(n.takes_tool("Bash"));
    assert!(n.takes_tool("Grep"));
    assert!(!n.takes_tool("BashOutput"), "a tool name is matched whole");
    assert!(n.takes_text("ls | grep x"));
    assert!(!n.takes_text("ls | rgrep x"));
}

#[test]
fn a_key_the_row_does_not_know_refuses_the_table() {
    assert!(parse(&row("")).is_ok());
    let e = parse(&row("strenght = \"once\"")).unwrap_err();
    assert!(e.contains("strenght"), "{e}");
}

#[test]
fn a_key_agent_does_not_know_refuses_the_table() {
    assert!(parse("nudges = []").is_ok());
    let e = parse("reminders = []").unwrap_err();
    assert!(e.contains("reminders"), "{e}");
}

#[test]
fn an_expression_that_does_not_compile_is_refused_by_its_key() {
    assert!(parse(&row("matches = 'grep'")).is_ok());
    let e = parse(&row("matches = 'grep('")).unwrap_err();
    assert!(e.contains("`matches`") && e.contains("`a`"), "{e}");
    let e = parse(&row("tools = 'Bash('")).unwrap_err();
    assert!(e.contains("`tools`"), "{e}");
}

#[test]
fn a_stop_on_an_event_a_hook_cannot_stop_is_refused() {
    assert!(parse(&row("event = \"PreToolUse\"")).is_ok());
    let e = parse(&row("event = \"SessionStart\"")).unwrap_err();
    assert!(e.contains("SessionStart") && e.contains("inform"), "{e}");
    // the call has run by then, so a block there stops nothing
    let e = parse(&row("event = \"PostToolUse\"")).unwrap_err();
    assert!(
        e.contains("`PostToolUse`") && e.contains("`Stop`") && e.contains("`SubagentStop`"),
        "{e}"
    );
    let refuse = |event: &str| {
        format!(
            "[[nudges]]\nname = \"r\"\nsays = \"no\"\nstrength = \"refuse\"\nevent = \"{event}\"\n"
        )
    };
    assert!(parse(&refuse("PostToolUse")).is_err());
    assert!(parse(&refuse("UserPromptSubmit")).is_err());
    let inform =
        "[[nudges]]\nname = \"i\"\nsays = \"hi\"\nstrength = \"inform\"\nevent = \"PostToolUse\"\n";
    assert!(parse(inform).is_ok());
    let inform =
        "[[nudges]]\nname = \"i\"\nsays = \"hi\"\nstrength = \"inform\"\nevent = \"Stop\"\n";
    assert!(parse(inform).is_ok(), "a reminder loads on a turn's end");
}

// Mutation: a stopping event added to or dropped from the table, or the check
// reading the table wrong, loads a stop on an event the host cannot stop or
// refuses one it can.
#[test]
fn only_a_call_and_a_turn_s_end_can_be_stopped() {
    let can = ["PreToolUse", "Stop", "SubagentStop"];
    for event in AGENT_EVENTS {
        for strength in ["refuse", "once"] {
            let text = format!(
                "[[nudges]]\nname = \"r\"\nsays = \"no\"\nstrength = \"{strength}\"\nevent = \
                 \"{event}\"\n"
            );
            assert_eq!(
                parse(&text).is_ok(),
                can.contains(event),
                "{strength} on {event}: {:?}",
                parse(&text)
            );
        }
    }
}

// Mutation: `tools` or `matches` let through on a turn's end, where the call
// is empty, loads a row that never applies.
#[test]
fn a_turn_s_end_reads_no_tools_and_no_matches() {
    for event in ["Stop", "SubagentStop"] {
        for strength in ["inform", "refuse", "once"] {
            let base = format!(
                "[[nudges]]\nname = \"r\"\nsays = \"no\"\nstrength = \"{strength}\"\nevent = \
                 \"{event}\"\n"
            );
            assert!(parse(&base).is_ok(), "{strength} on {event}");
            for (key, extra) in [("tools", "tools = \"Bash\""), ("matches", "matches = 'x'")] {
                let e = parse(&format!("{base}{extra}\n")).unwrap_err();
                assert!(
                    e.contains(&format!("sets `{key}`")) && e.contains("carries a call"),
                    "{strength} on {event}: {e}"
                );
            }
        }
    }
    // a call carries both, and a prompt carries its text
    assert!(parse(&row("tools = \"Bash\"\nmatches = 'x'")).is_ok());
    let prompt = "[[nudges]]\nname = \"p\"\nsays = \"hi\"\nstrength = \"inform\"\nevent = \
                  \"UserPromptSubmit\"\nmatches = 'x'\n";
    assert!(parse(prompt).is_ok());
}

#[test]
fn a_turn_s_end_can_be_stopped_and_is_written_as_the_host_s_block() {
    for event in ["Stop", "SubagentStop"] {
        let refuse = format!(
            "[[nudges]]\nname = \"r\"\nsays = \"no\"\nstrength = \"refuse\"\nevent = \"{event}\"\n"
        );
        let table = parse(&refuse).unwrap();
        let r = table.nudges.iter().next().unwrap();
        assert_eq!(r.stop_shape(), Some(StopShape::Block), "{event}");
        assert!(
            parse(&row(&format!("event = \"{event}\""))).is_ok(),
            "{event}"
        );
    }
    let call = parse(&row("")).unwrap();
    assert_eq!(
        call.nudges.iter().next().unwrap().stop_shape(),
        Some(StopShape::Deny)
    );
    let inform = "[[nudges]]\nname = \"i\"\nsays = \"hi\"\nstrength = \"inform\"\n";
    assert_eq!(
        parse(inform)
            .unwrap()
            .nudges
            .iter()
            .next()
            .unwrap()
            .stop_shape(),
        None
    );
}

#[test]
fn an_answer_on_an_event_no_shell_call_reaches_is_refused() {
    assert!(parse(&row("answer = \"done\"")).is_ok());
    let e = parse(&row("event = \"Stop\"\nanswer = \"done\"")).unwrap_err();
    assert!(e.contains("`Stop`") && e.contains("`PreToolUse`"), "{e}");
}

#[test]
fn an_event_the_host_has_no_hook_for_is_refused() {
    let e = parse(&row("event = \"OnGrep\"")).unwrap_err();
    assert!(e.contains("OnGrep"), "{e}");
}

#[test]
fn a_program_outside_the_workspace_is_refused() {
    assert!(parse(&row("when = \"scripts/check\"")).is_ok());
    for bad in ["/usr/bin/check", "../check", "scripts/check --flag"] {
        let e = parse(&row(&format!("when = \"{bad}\""))).unwrap_err();
        assert!(e.contains("`when`"), "{bad}: {e}");
    }
    let e = parse(&row("answer = \"done\"\nevidence = \"../x\"")).unwrap_err();
    assert!(e.contains("`evidence`"), "{e}");
}

#[test]
fn a_key_its_strength_never_reads_is_refused() {
    assert!(parse(&row("answer = \"done\"\nevidence = \"scripts/x\"")).is_ok());
    let e = parse(&row("evidence = \"scripts/x\"")).unwrap_err();
    assert!(e.contains("`evidence`"), "{e}");
    let inform = "[[nudges]]\nname = \"i\"\nsays = \"hi\"\nstrength = \"inform\"\nanswer = \"x\"\n";
    let e = parse(inform).unwrap_err();
    assert!(e.contains("`answer`"), "{e}");
}

#[test]
fn a_marker_with_a_space_or_none_is_refused() {
    for bad in ["", "two words"] {
        assert!(
            parse(&row(&format!("answer = \"{bad}\""))).is_err(),
            "{bad:?}"
        );
    }
}

#[test]
fn a_row_that_says_nothing_is_refused() {
    let e = parse("[[nudges]]\nname = \"a\"\nsays = \"  \"\nstrength = \"once\"\n").unwrap_err();
    assert!(e.contains("says nothing"), "{e}");
}

#[test]
fn a_name_that_is_not_a_slug_is_refused() {
    for bad in ["", "Grep", "a b", "a.b"] {
        let text = format!("[[nudges]]\nname = \"{bad}\"\nsays = \"x\"\nstrength = \"once\"\n");
        assert!(parse(&text).is_err(), "{bad:?}");
    }
}

#[test]
fn two_rows_of_one_name_are_refused() {
    let one = row("");
    assert!(parse(&one).is_ok());
    let e = parse(&format!("{one}{one}")).unwrap_err();
    assert!(e.contains("two nudges are named `a`"), "{e}");
}

#[test]
fn a_ttl_is_read_in_seconds_minutes_or_hours() {
    assert_eq!(Ttl::parse("90s").unwrap().seconds(), 90);
    assert_eq!(Ttl::parse("30m").unwrap().seconds(), 1800);
    assert_eq!(Ttl::parse("2h").unwrap().seconds(), 7200);
    for bad in ["", "h", "0m", "2d", "1.5h", "-1s", "2 h", "+3m", "99999999999999999999h"] {
        assert!(Ttl::parse(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn appending_a_layer_adds_its_rows_after_and_refuses_a_name_already_read() {
    let base = parse(&row("")).unwrap().nudges;
    let other = parse(
        "[[nudges]]\nname = \"b\"\nsays = \"x\"\nstrength = \"refuse\"\n[[nudges]]\nname = \
         \"c\"\nsays = \"y\"\nstrength = \"inform\"\nevent = \"Stop\"\n",
    )
    .unwrap()
    .nudges;
    let mut merged = base.clone();
    merged.append(&other).unwrap();
    let names: Vec<&str> = merged.iter().map(Nudge::name).collect();
    assert_eq!(names, ["a", "b", "c"]);
    assert_eq!(merged.of_event("PreToolUse").count(), 2);
    assert_eq!(merged.events().into_iter().collect::<Vec<_>>(), [
        "PreToolUse",
        "Stop"
    ]);

    let mut again = merged.clone();
    let e = again.append(&base).unwrap_err();
    assert_eq!(e, InvalidNudge::Twice("a".into()));
    assert_eq!(again, merged, "a refused layer adds nothing");
}

#[test]
fn a_table_written_back_reads_the_same() {
    let t = parse(&row("tools = \"Bash\"\nanswer = \"done\"\nttl = \"5m\"")).unwrap();
    let text = toml::to_string(&t).unwrap();
    assert_eq!(parse(&text).unwrap(), t);
}

#[test]
fn a_brief_is_read_on_a_reminder_only() {
    let inform = "[[nudges]]\nname = \"b\"\nsays = \"bears on it:\"\nstrength = \"inform\"\nevent = \
                  \"UserPromptSubmit\"\nbrief = true\n";
    let t = parse(inform).unwrap();
    assert!(t.nudges.iter().next().unwrap().brief());
    assert!(
        !parse(&row(""))
            .unwrap()
            .nudges
            .iter()
            .next()
            .unwrap()
            .brief()
    );
    let e = parse(&row("brief = true")).unwrap_err();
    assert!(e.contains("`brief`"), "{e}");
    // false is what an absent key reads as, so it is read on any strength
    assert!(parse(&row("brief = false")).is_ok());
}

/// The screen words of the one row `extra` makes.
fn words_of(extra: &str) -> Option<Vec<String>> {
    let t = parse(&row(extra)).unwrap();
    let n = t.nudges.iter().next().unwrap();
    n.screen_words().map(|w| w.into_iter().collect())
}

// Mutation: the marker left out of a row's words, and the answer, which the
// pattern does not match, would be screened out.
#[test]
fn screen_words_are_the_patterns_literals_and_the_marker() {
    assert_eq!(
        words_of("matches = '\\bgrep\\b'\nanswer = \"searched-first\""),
        Some(vec!["grep".to_string(), "searched-first".to_string()])
    );
    assert_eq!(
        words_of("matches = 'zeta|gre'"),
        Some(vec!["gre".to_string(), "zeta".to_string()])
    );
}

// Mutation: an `inform` row given words, or a row with no `matches` given an
// empty set, lets the screen skip a call the row takes.
#[test]
fn a_reminder_a_row_with_no_pattern_and_a_pattern_with_no_word_have_none() {
    assert!(words_of("matches = 'grep'").is_some(), "the control");
    let inform =
        "[[nudges]]\nname = \"a\"\nsays = \"x\"\nstrength = \"inform\"\nmatches = 'grep'\n";
    let t = parse(inform).unwrap();
    assert_eq!(t.nudges.iter().next().unwrap().screen_words(), None);
    assert_eq!(words_of(""), None);
    // `\w+` spells out no literal at all, and `12345` gives only number characters
    assert_eq!(words_of("matches = '\\w+'"), None);
    assert_eq!(words_of("matches = '12345'"), None);
}

// Mutation: the parse configured apart from the compile, here ignoring
// whitespace, reads `a b` as `ab`, and the screen looks for a word no call the
// compiled row takes holds.
#[test]
fn the_words_come_from_the_pattern_as_it_is_compiled() {
    let t = parse(&row("matches = 'say hi'")).unwrap();
    let n = t.nudges.iter().next().unwrap();
    assert!(n.takes_text("say hi"));
    let words = n.screen_words().unwrap();
    assert!(
        words.iter().any(|w| "say hi".contains(w.as_str())),
        "{words:?}"
    );
    let t = parse(&row("matches = '(?i)grep'")).unwrap();
    let n = t.nudges.iter().next().unwrap();
    assert!(n.takes_text("GrEp"));
    assert!(n.screen_words().unwrap().contains("GrEp"));
}
