//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The wrapper regen writes per event the rows name.

use std::io::Write as _;

use super::*;
use crate::cmd::aggregate::tests::test_root;
use crate::cmd::declared::install_declared;

fn install(ws: &Path, rows: &str) -> crate::cmd::declared::Declared {
    let table: AgentTable = toml::from_str(rows).unwrap();
    install_declared(
        &test_root(ws),
        "CLAUDE_PROJECT_DIR",
        &table,
        &[],
        &homma_core::scope::Scope::everything(),
    )
    .unwrap()
}

// Mutation: the nudges' wrapper command written with the host's own variable name wherever the key
// names another, which fails the command's assertion.
#[test]
fn the_nudges_wrapper_command_names_the_variable_the_key_names() {
    let ws = tempfile::tempdir().unwrap();
    let table: AgentTable = toml::from_str(GREP).unwrap();
    let d = install_declared(
        &test_root(ws.path()),
        "GLADE_PROJECT",
        &table,
        &[],
        &homma_core::scope::Scope::everything(),
    )
    .unwrap();
    assert_eq!(d.entries.len(), 1, "{:?}", d.entries);
    assert_eq!(
        d.entries[0].command,
        "\"${GLADE_PROJECT}\"/.claude/hooks/_nudges--PreToolUse.sh"
    );
}

#[test]
fn one_wrapper_per_event_the_rows_name_with_their_tools_joined() {
    let ws = tempfile::tempdir().unwrap();
    let rows = format!(
        "{GREP}{ASKED}[[nudges]]\nname = \"r\"\nevent = \"Stop\"\nsays = \"x\"\nstrength = \
         \"inform\"\n"
    );
    let d = install(ws.path(), &rows);
    assert!(d.problems.is_empty(), "{:?}", d.problems);
    let got: Vec<(&str, &str)> = d
        .entries
        .iter()
        .map(|e| (e.event.as_str(), e.matcher.as_str()))
        .collect();
    assert_eq!(got, [
        ("PreToolUse", "Bash|Grep|AskUserQuestion"),
        ("Stop", "*")
    ]);
    let text =
        std::fs::read_to_string(ws.path().join(".claude/hooks/_nudges--PreToolUse.sh")).unwrap();
    assert!(
        text.contains("exec homma agent nudge 'PreToolUse'"),
        "{text}"
    );
    assert!(crate::cmd::aggregate::carries_the_mark(
        &ws.path().join(".claude/hooks/_nudges--Stop.sh")
    ));
}

#[test]
fn a_row_naming_no_tools_widens_the_matcher_to_every_tool() {
    let ws = tempfile::tempdir().unwrap();
    let d = install(
        ws.path(),
        &format!("{GREP}[[nudges]]\nname = \"any\"\nsays = \"x\"\nstrength = \"refuse\"\n"),
    );
    assert_eq!(d.entries[0].matcher, "*");
}

#[test]
fn no_rows_write_no_wrapper_and_sweep_the_ones_written_before() {
    let ws = tempfile::tempdir().unwrap();
    install(ws.path(), GREP);
    let w = ws.path().join(".claude/hooks/_nudges--PreToolUse.sh");
    assert!(w.is_file());
    let d = install(ws.path(), "");
    assert!(d.entries.is_empty());
    assert!(!w.exists());
}

#[test]
fn a_file_homma_did_not_write_is_not_written_over() {
    let ws = tempfile::tempdir().unwrap();
    let w = ws.path().join(".claude/hooks/_nudges--PreToolUse.sh");
    homma_fixture::script(&w, "#!/bin/sh\necho mine\n", 0o755);
    let d = install(ws.path(), GREP);
    assert_eq!(d.problems.len(), 1, "{:?}", d.problems);
    assert!(d.entries.is_empty());
    assert_eq!(
        std::fs::read_to_string(&w).unwrap(),
        "#!/bin/sh\necho mine\n"
    );
    let d = install(ws.path(), "");
    assert!(d.problems.is_empty());
    assert!(w.exists(), "the sweep keeps it too");
}

#[test]
fn the_wrapper_runs_the_verb_from_the_workspace_with_the_payload() {
    let ws = tempfile::tempdir().unwrap();
    install(ws.path(), GREP);
    let bin = ws.path().join("bin");
    let seen = ws.path().join("seen");
    homma_fixture::script(
        &bin.join("homma"),
        &format!(
            "#!/usr/bin/env bash\n{{ pwd; echo \"$*\"; cat; }} > '{}'\n",
            seen.display()
        ),
        0o755,
    );
    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let mut child =
        std::process::Command::new(ws.path().join(".claude/hooks/_nudges--PreToolUse.sh"))
            .current_dir("/")
            .env("PATH", path)
            .stdin(std::process::Stdio::piped())
            .spawn()
            .unwrap();
    let payload = b"{\"tool_name\":\"Bash\",\"tool_input\":{\"command\":\"grep x\\n\"}}\n";
    child.stdin.take().unwrap().write_all(payload).unwrap();
    assert!(child.wait().unwrap().success());
    let text = std::fs::read_to_string(&seen).unwrap();
    let ws_real = ws.path().canonicalize().unwrap();
    // every byte of the payload, its trailing newline too, and nothing after it
    assert_eq!(
        text,
        format!(
            "{}\nagent nudge PreToolUse\n{}",
            ws_real.display(),
            String::from_utf8_lossy(payload)
        )
    );
}

/// Whether the wrapper on `PreToolUse` started `homma` for `payload`, with a
/// `homma` on `PATH` that leaves a file when it runs.
fn started(ws: &Path, payload: &str) -> bool {
    let bin = ws.join("bin");
    let seen = ws.join("seen");
    let _ = std::fs::remove_file(&seen);
    homma_fixture::script(
        &bin.join("homma"),
        &format!("#!/usr/bin/env bash\ncat > '{}'\n", seen.display()),
        0o755,
    );
    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let mut child = std::process::Command::new(ws.join(".claude/hooks/_nudges--PreToolUse.sh"))
        .env("PATH", path)
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(payload.as_bytes())
        .unwrap();
    assert!(child.wait().unwrap().success());
    seen.is_file()
}

fn shell_call(command: &str) -> String {
    json!({"session_id": "s", "tool_name": "Bash", "tool_input": {"command": command}}).to_string()
}

fn wrapper_text(ws: &Path) -> String {
    std::fs::read_to_string(ws.join(".claude/hooks/_nudges--PreToolUse.sh")).unwrap()
}

// Mutation: a wrapper that execs on every call, as it did, starts homma for
// `ls` and the first assertion fails; one that never execs fails the control.
#[test]
fn a_call_holding_none_of_the_rows_words_does_not_start_the_engine() {
    let ws = tempfile::tempdir().unwrap();
    install(ws.path(), GREP);
    assert!(!started(ws.path(), &shell_call("ls -la")));
    assert!(
        started(ws.path(), &shell_call("grep -r x .")),
        "the control"
    );
}

// Mutation: the payload handed on as a here-string, which bash writes to a
// temporary file past the pipe's buffer, kills the wrapper where no file can be
// written, and the call sent on is a hook error.
#[test]
fn a_call_sent_on_needs_no_file_written() {
    let ws = tempfile::tempdir().unwrap();
    install(ws.path(), GREP);
    let bin = ws.path().join("bin");
    let seen = ws.path().join("seen");
    // the stand-in reads all it is handed and writes no byte to a file
    homma_fixture::script(
        &bin.join("homma"),
        &format!(
            "#!/usr/bin/env bash\ncat >/dev/null\n: > '{}'\n",
            seen.display()
        ),
        0o755,
    );
    let locked = ws.path().join("locked");
    std::fs::create_dir(&locked).unwrap();
    std::fs::set_permissions(&locked, std::os::unix::fs::PermissionsExt::from_mode(0o500)).unwrap();
    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    // past any pipe's buffer, so a here-string would go to a file
    let payload = shell_call(&format!("grep {}", "x".repeat(200_000)));
    let wrapper = ws.path().join(".claude/hooks/_nudges--PreToolUse.sh");
    let mut child = std::process::Command::new("bash")
        .arg("-c")
        .arg("ulimit -f 0; exec \"$0\"")
        .arg(&wrapper)
        .env("PATH", path)
        .env("TMPDIR", &locked)
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let writer = std::thread::spawn(move || input.write_all(payload.as_bytes()));
    let status = child.wait().unwrap();
    let _ = writer.join();
    assert!(status.success(), "{status}");
    assert!(seen.is_file(), "the engine was started");
}

/// `g` as a JSON escape, backslash, `u` and four hex digits.
const ESCAPED_G: &str = concat!('\\', "u0067");

// Mutation: a case list of the words alone, without `\u`, skips a shell call
// spelling `grep` with escapes, which the engine reads as `grep`.
#[test]
fn a_shell_call_spelling_a_word_with_escapes_starts_the_engine() {
    let ws = tempfile::tempdir().unwrap();
    install(ws.path(), GREP);
    let call = format!(
        "{{\"session_id\":\"s\",\"tool_name\":\"Bash\",\"tool_input\":{{\"command\":\"{}rep -r x \
         .\"}}}}",
        ESCAPED_G
    );
    assert!(!call.contains("grep"), "{call}");
    assert!(started(ws.path(), &call));
    assert!(!started(ws.path(), &shell_call("ls -la")), "the control");
}

// Mutation: as above, for a call of another tool, whose text the engine writes
// itself from the decoded input.
#[test]
fn a_call_of_another_tool_holding_an_escape_starts_the_engine() {
    let ws = tempfile::tempdir().unwrap();
    install(ws.path(), GREP);
    let call = format!(
        "{{\"session_id\":\"s\",\"tool_name\":\"Grep\",\"tool_input\":{{\"pattern\":\"{}rep\",\
         \"path\":\".\"}}}}",
        ESCAPED_G
    );
    assert!(!call.contains("grep"), "{call}");
    // the engine reads the escape as `g`, and its own writing of the input says `grep`
    let input: Value = serde_json::from_str::<Value>(&call).unwrap()["tool_input"].clone();
    assert!(input.to_string().contains("grep"), "{input}");
    assert!(started(ws.path(), &call));
    let plain = r#"{"session_id":"s","tool_name":"Grep","tool_input":{"pattern":"ls","path":"."}}"#;
    assert!(!started(ws.path(), plain), "the control");
}

// Mutation: the screen built from the rows' patterns alone leaves the marker
// out, and the answer, which no pattern matches, never reaches the engine.
#[test]
fn the_answer_carrying_a_rows_marker_starts_the_engine() {
    let ws = tempfile::tempdir().unwrap();
    install(ws.path(), GREP);
    assert!(started(
        ws.path(),
        &shell_call(": searched-first the index had nothing")
    ));
}

// Mutation: a screen written for the rows that have words while another row
// has none skips the call that row takes.
#[test]
fn a_row_with_no_pattern_or_a_reminder_keeps_the_wrapper_starting_the_engine() {
    let reminder = "[[nudges]]\nname = \"note\"\ntools = \"Bash\"\nmatches = 'cargo'\nsays = \
                    \"x\"\nstrength = \"inform\"\n";
    for rows in [format!("{GREP}{ASKED}"), format!("{GREP}{reminder}")] {
        let ws = tempfile::tempdir().unwrap();
        install(ws.path(), &rows);
        let ask = json!({"session_id": "s", "tool_name": "AskUserQuestion", "tool_input": {}});
        assert!(started(ws.path(), &ask.to_string()), "{rows}");
        assert!(started(ws.path(), &shell_call("ls")), "{rows}");
    }
}

// Mutation: a pattern parsed without the case-insensitive flag, or matched in
// shell as written, takes `grep` alone, and `GrEp` is skipped.
#[test]
fn the_words_follow_the_patterns_flags_as_the_engine_reads_them() {
    let ws = tempfile::tempdir().unwrap();
    let rows = "[[nudges]]\nname = \"g\"\ntools = \"Bash\"\nmatches = '(?i)\\bgrep\\s'\nsays = \
                \"x\"\nstrength = \"refuse\"\n";
    install(ws.path(), rows);
    assert!(started(ws.path(), &shell_call("GrEp -r x .")));
    assert!(!started(ws.path(), &shell_call("ls")), "the control");
}

// Mutation: the extractor's own class limit of ten spells out no `\s`, so the
// design's example pattern gives no word and the wrapper starts on every call.
#[test]
fn a_pattern_of_words_between_separator_classes_has_a_screen() {
    let ws = tempfile::tempdir().unwrap();
    let rows = "[[nudges]]\nname = \"s\"\ntools = \"Bash|Grep\"\nmatches = \
                '(^|[\\s|;&(])(grep|rg)\\s'\nsays = \"x\"\nstrength = \"once\"\nanswer = \
                \"searched-first\"\n";
    install(ws.path(), rows);
    assert!(!started(ws.path(), &shell_call("ls -la")));
    assert!(
        started(ws.path(), &shell_call("cat f |grep\tx")),
        "the control"
    );
}

// Mutation: a word taking `"` from the literal is `say"hi`, which the payload
// writes as `say\"hi`, and the call is skipped.
#[test]
fn a_word_holds_no_character_a_json_string_escapes() {
    let ws = tempfile::tempdir().unwrap();
    let rows = "[[nudges]]\nname = \"q\"\ntools = \"Bash\"\nmatches = 'say\"hi'\nsays = \
                \"x\"\nstrength = \"refuse\"\n";
    install(ws.path(), rows);
    assert!(started(ws.path(), &shell_call("echo say\"hi")));
    assert!(!started(ws.path(), &shell_call("ls")), "the control");
}

// Mutation: a word of digits alone counting, so `12345` is the screen, skips a
// non-shell call whose number the host wrote as `1.2345e4`.
#[test]
fn a_pattern_giving_only_number_characters_has_no_screen() {
    let ws = tempfile::tempdir().unwrap();
    let rows = "[[nudges]]\nname = \"n\"\nmatches = '12345'\nsays = \"x\"\nstrength = \
                \"refuse\"\n";
    install(ws.path(), rows);
    let call = r#"{"session_id":"s","tool_name":"Read","tool_input":{"limit":1.2345e4}}"#;
    assert!(started(ws.path(), call));
}

// Mutation: words written in the order a hash set yields them, or with a word
// holding another kept, changes the bytes between two regens or names `grep`
// beside `gre`.
#[test]
fn the_screen_is_sorted_minimal_and_the_same_on_every_regen() {
    let ws = tempfile::tempdir().unwrap();
    let rows = "[[nudges]]\nname = \"a\"\ntools = \"Bash\"\nmatches = 'zeta|grep|gre'\nsays = \
                \"x\"\nstrength = \"refuse\"\n";
    install(ws.path(), rows);
    let first = wrapper_text(ws.path());
    install(ws.path(), rows);
    assert_eq!(first, wrapper_text(ws.path()));
    assert!(first.contains("*'gre'*|*'zeta'*|*'\\u'*)"), "{first}");
    assert!(!first.contains("'grep'"), "{first}");
}
