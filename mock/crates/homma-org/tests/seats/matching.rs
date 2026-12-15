//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The matcher of a permission line under the host's rule language: a tool's name against a line
//! with no parentheses, a server's name, and a command's text against a line on the shell tool,
//! as written and whole, the glob, the trailing wildcard and the colon, each held against the
//! lines every form of a denial gives.

use homma_org::seats::{Call, line_matches};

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
        .any(|l| line_matches(l, &Call::shell(SHELL, text)))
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
            .any(|l| line_matches(l, &Call::tool("WebFetch")))
    );
    assert!(
        !lines
            .iter()
            .any(|l| line_matches(l, &Call::tool("WebSearch")))
    );
    // A line on another tool holds no command of a shell call.
    assert!(!line_matches("Edit(/x/**)", &Call::shell(SHELL, "/x/file")));
}

// Fails if a rule with no `*` matches more than one exact command, or the bare command is not
// matched by a rule whose only wildcard trails.
#[test]
fn a_rule_with_no_wildcard_matches_one_exact_command_and_a_trailing_one_the_bare_command_too() {
    let on = |line: &str, text: &str| line_matches(line, &Call::shell(SHELL, text));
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
        &Call::shell(SHELL, "git status")
    ));
    assert!(!on("Bash(git status", "git status"));
}

/// Whether `line` matches the command `text` of a shell call.
fn matches(line: &str, text: &str) -> bool {
    line_matches(line, &Call::shell(SHELL, text))
}

// Mutation that fails it: the matcher takes a leading assignment or a wrapper off the text before
// it matches, as it did, or reads a quoted word as a unit that changes what a `*` spans.
#[test]
fn a_command_behind_an_assignment_or_a_wrapper_is_matched_as_written() {
    // The text is matched whole, so a line of the command behind a prefix does not match it.
    assert!(!matches("Bash(git restore *)", "FOO=1 git restore ."));
    assert!(!matches("Bash(git restore *)", "FOO=\"a b\" git restore ."));
    assert!(!matches("Bash(git restore *)", "timeout 5 git restore ."));
    assert!(!matches("Bash(git restore *)", "env A=1 git restore ."));
    // A line that spells the prefix matches it, and a wildcard before the command spans it.
    assert!(matches("Bash(FOO=1 git restore *)", "FOO=1 git restore ."));
    assert!(matches(
        "Bash(timeout 5 git restore *)",
        "timeout 5 git restore ."
    ));
    assert!(matches("Bash(* git restore *)", "timeout 5 git restore ."));
    assert!(matches("Bash(*git restore *)", "A=1 B=2 git restore ."));
    // A command that is only the prefix word matches the line that names it.
    assert!(matches("Bash(timeout)", "timeout"));
    assert!(!matches("Bash(timeout)", "timeout 5 git restore ."));
    // A quoted word is part of the text like any other, whole, with its spaces.
    assert!(matches(
        "Bash(git commit -m \"a b\")",
        "git commit -m \"a b\""
    ));
    assert!(!matches(
        "Bash(git commit -m \"a\")",
        "git commit -m \"a b\""
    ));
}

// Mutation that fails it: a `:*` read as a trailing ` *` anywhere in a line and not at its end, or
// a trailing `:*` read as a colon, or a line such as `timeout:*` read as anything but a command's
// trailing wildcard.
#[test]
fn a_colon_is_a_literal_colon_except_in_a_trailing_colon_star_read_as_a_trailing_wildcard() {
    // A trailing `:*` matches the bare command and the command with anything after a space.
    assert!(matches("Bash(ls:*)", "ls"));
    assert!(matches("Bash(ls:*)", "ls -l"));
    assert!(!matches("Bash(ls:*)", "lsx"));
    assert!(!matches("Bash(ls:*)", "ls:x"));
    // The line both forms of the host's documentation spell is read as the trailing wildcard.
    assert!(matches("Bash(timeout:*)", "timeout"));
    assert!(matches("Bash(timeout:*)", "timeout 5 git restore ."));
    assert!(!matches("Bash(timeout:*)", "git restore ."));
    // A `:` before a `*` that is not at the end is a colon of the text.
    assert!(matches("Bash(a:* b)", "a:x b"));
    assert!(!matches("Bash(a:* b)", "a b"));
    assert!(!matches("Bash(a:* b)", "a x b"));
    assert!(matches("Bash(a:*b)", "a:xb"));
    assert!(!matches("Bash(a:*b)", "a xb"));
    // A trailing `:*` after another wildcard is no trailing wildcard of the bare command.
    assert!(!matches("Bash(* a:*)", "a"));
    assert!(matches("Bash(* a:*)", "x a:y"));
}

// Fails if a server's name does not match each of its tools, or matches another server's.
#[test]
fn a_line_with_no_parentheses_names_a_tool_a_wildcard_or_a_server() {
    let on = |line: &str, tool: &str| line_matches(line, &Call::tool(tool));
    assert!(on("WebFetch", "WebFetch"));
    assert!(!on("WebFetch", "WebFetchAll"));
    assert!(on("mcp__srv", "mcp__srv__read"));
    assert!(!on("mcp__srv", "mcp__srv2__read"));
    assert!(on("mcp__srv__*", "mcp__srv__read"));
    assert!(on("mcp__*__read", "mcp__srv__read"));
    assert!(on("Web*", "WebSearch"));
    assert!(!on("Web*", "Edit"));
    // The shell tool's own name is a line with no parentheses, denying every command of it.
    assert!(line_matches(SHELL, &Call::shell(SHELL, "anything at all")));
}
