//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The matcher of a permission line under the host's rule language: a tool's name against a line
//! with no parentheses, a server's name, and a command's text against a line on the shell tool,
//! its assignments and wrappers taken off, a quoted word whole, the glob and the trailing
//! wildcard, each held against the lines every form of a denial gives.

use homma_org::seats::{Call, Wrapper, line_matches};

use super::check::checked;

const SHELL: &str = "Bash";

/// One denial of each form, given to a seat of one class.
const ROWS: &str = r#"
[[denial]]
id = "no_restore"
reason = "r"
instead = "i"
words = ["git", "restore"]

[[denial]]
id = "no_verify"
reason = "r"
instead = "i"
words = ["git", "commit"]
options = ["--no-verify"]

[[denial]]
id = "no_fetch"
reason = "r"
instead = "i"
tool = "WebFetch"

[[denial]]
id = "kept"
reason = "r"
instead = "i"
lines = ["Bash(*secret*)", "Edit(/x/**)", "Bash(rm:*)"]

[[seat_class]]
id = "giver"
description = "Gives calls."
denies = ["no_restore", "no_verify", "no_fetch", "kept"]

[[seat]]
id = "giving"
description = "Holds it."
classes = ["giver"]
"#;

/// Whether any of `lines` matches the command `text` of a shell call, no wrapper listed.
fn command(lines: &[String], text: &str) -> bool {
    lines
        .iter()
        .any(|l| line_matches(l, &Call::shell(SHELL, text), &[]))
}

fn denied_lines() -> Vec<String> {
    let seats = checked(ROWS).expect("the rows check");
    let seat = seats
        .iter()
        .find(|s| s.row_id().as_str() == "giving")
        .expect("the seat");
    seat.permission_deny()
}

// Fails if a form of a denial writes a line the matcher does not read as the form says.
#[test]
fn the_lines_of_every_form_of_a_denial_match_what_the_form_denies_and_nothing_else() {
    let lines = denied_lines();
    // Leading words: only a command that begins with them, bare or with anything after.
    assert!(command(&lines, "git restore"));
    assert!(command(&lines, "git restore src/lib.rs"));
    assert!(!command(&lines, "git restored"));
    assert!(!command(&lines, "git status"));
    assert!(!command(&lines, "echo git restore"));
    // An option, first, later and last, and a quoted message holding it after a space.
    assert!(command(&lines, "git commit --no-verify"));
    assert!(command(&lines, "git commit --no-verify -m x"));
    assert!(command(&lines, "git commit -m x --no-verify -a"));
    assert!(command(&lines, "git commit -m x --no-verify"));
    assert!(command(
        &lines,
        "git commit -m \"fix --no-verify handling\""
    ));
    assert!(!command(&lines, "git commit -m x"));
    // Lines kept as written: a wildcard before a word, and the legacy prefix form.
    assert!(command(&lines, "cat my-secret.txt"));
    assert!(command(&lines, "rm"));
    assert!(command(&lines, "rm -rf target"));
    assert!(!command(&lines, "rmdir target"));
    // A tool denied whole is a line with no parentheses: it names the tool.
    assert!(
        lines
            .iter()
            .any(|l| line_matches(l, &Call::tool("WebFetch"), &[]))
    );
    assert!(
        !lines
            .iter()
            .any(|l| line_matches(l, &Call::tool("WebSearch"), &[]))
    );
    // A line on another tool holds no command of a shell call.
    assert!(!line_matches(
        "Edit(/x/**)",
        &Call::shell(SHELL, "/x/file"),
        &[]
    ));
}

// Fails if a rule with no `*` matches more than one exact command, or the bare command is not
// matched by a rule whose only wildcard trails.
#[test]
fn a_rule_with_no_wildcard_matches_one_exact_command_and_a_trailing_one_the_bare_command_too() {
    let on = |line: &str, text: &str| line_matches(line, &Call::shell(SHELL, text), &[]);
    assert!(on("Bash(git status)", "git status"));
    assert!(!on("Bash(git status)", "git status -s"));
    assert!(on("Bash(git status *)", "git status"));
    assert!(on("Bash(git status *)", "git status -s"));
    assert!(!on("Bash(git status *)", "git statusx"));
    assert!(on("Bash(git * main)", "git push origin main"));
    assert!(!on("Bash(git * main)", "git push origin main2"));
    // A wildcard that is not the only one does not make the bare command match.
    assert!(!on("Bash(git * x *)", "git x"));
    assert!(on("Bash(git * x *)", "git a x b"));
    // A line on another tool, and a line whose parentheses do not close, match nothing.
    assert!(!line_matches(
        "Write(git status)",
        &Call::shell(SHELL, "git status"),
        &[]
    ));
    assert!(!on("Bash(git status", "git status"));
}

// Fails if a quoted word is split into two where the words are counted, or an assignment or a
// wrapper is left on the command, or one is taken off that the configuration does not list.
#[test]
fn assignments_and_listed_wrappers_are_taken_off_and_a_quoted_word_counts_whole() {
    let wrappers = [Wrapper::new("timeout", 1), Wrapper::new("env", 0), Wrapper::new("nice", 1)];
    let on = |text: &str, wrappers: &[Wrapper]| {
        line_matches("Bash(git restore *)", &Call::shell(SHELL, text), wrappers)
    };
    assert!(on("FOO=\"a b\" git restore .", &[]));
    assert!(on("timeout 5 git restore .", &wrappers));
    assert!(!on("timeout 5 git restore .", &[]));
    assert!(on("env A=1 B=\"x y\" git restore .", &wrappers));
    assert!(on("nice \"-n 5\" git restore .", &wrappers));
    assert!(on("A=1 timeout 5 env B=2 git restore .", &wrappers));
    // A wrapper that lacks the words it takes is not taken off.
    assert!(!on("timeout", &wrappers));
    assert!(!on("env", &wrappers));
    // A wrapper that lacks the words it takes stays on the command as written.
    let stays = |line: &str, text: &str| line_matches(line, &Call::shell(SHELL, text), &wrappers);
    assert!(stays("Bash(timeout)", "timeout"));
    assert!(!stays("Bash(timeout)", "timeout 5 git restore ."));
}

// Fails if a server's name does not match each of its tools, or matches another server's.
#[test]
fn a_line_with_no_parentheses_names_a_tool_a_wildcard_or_a_server() {
    let on = |line: &str, tool: &str| line_matches(line, &Call::tool(tool), &[]);
    assert!(on("WebFetch", "WebFetch"));
    assert!(!on("WebFetch", "WebFetchAll"));
    assert!(on("mcp__srv", "mcp__srv__read"));
    assert!(!on("mcp__srv", "mcp__srv2__read"));
    assert!(on("mcp__srv__*", "mcp__srv__read"));
    assert!(on("mcp__*__read", "mcp__srv__read"));
    assert!(on("Web*", "WebSearch"));
    assert!(!on("Web*", "Edit"));
    // The shell tool's own name is a line with no parentheses, denying every command of it.
    assert!(line_matches(
        SHELL,
        &Call::shell(SHELL, "anything at all"),
        &[]
    ));
}
