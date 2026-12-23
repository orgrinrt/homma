//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The denial a call is refused by, through a line with no parentheses against the tool's name or
//! through a line on the shell tool against each command of the call, and the line printed with the
//! denial's id, its reason and its allowed form as the row writes them, and the command.

use homma_org::seats::{Commands, ComposedSeat, RecordedRows};
use homma_org::surface_keys::RecordedCalls;

use super::check::checked_rows;
use super::recorded;

/// One denial of each form that gives a line with no parentheses, one that gives lines in
/// parentheses only, and one a class the seat is not given gives; two seats.
const ROWS: &str = r#"
[[denial]]
id = "no_fetch"
reason = "A fetch leaves the machine."
instead = "Read the stored page."
tool = "WebFetch"

[[denial]]
id = "no_web"
reason = "The web is closed."
instead = "Ask for it."
lines = ["Web*", "Bash(rm:*)"]

[[denial]]
id = "no_server"
reason = "That server is closed."
instead = "Use the other server."
lines = ["mcp__closed"]

[[denial]]
id = "no_shell"
reason = "No shell here."
instead = "Use a tool."
tool = "Bash"

[[denial]]
id = "no_restore"
reason = "A restore loses work."
instead = "Commit first."
words = ["git", "restore"]
options = ["--force"]

[[denial]]
id = "no_param"
reason = "Not in the background."
instead = "Run it in the foreground."
lines = ["Bash(run_in_background:true)", "Edit(/x/**)"]

[[denial]]
id = "no_search"
reason = "Search is off for the other seat."
instead = "Browse."
tool = "WebSearch"

[[seat_class]]
id = "giver"
description = "Gives calls."
denies = ["no_fetch", "no_server", "no_restore", "no_param"]

[[seat_class]]
id = "webless"
description = "Gives the web's denial."
denies = ["no_web"]

[[seat_class]]
id = "shellless"
description = "Denies the shell whole."
denies = ["no_shell"]

[[seat_class]]
id = "other"
description = "Gives another denial."
denies = ["no_search"]

[[seat]]
id = "giving"
description = "Holds it."
classes = ["giver"]

[[seat]]
id = "webbed"
description = "Holds the web's denial and the giver's."
classes = ["giver", "webless"]

[[seat]]
id = "shell_free"
description = "Holds the shell denial."
classes = ["shellless"]

[[seat]]
id = "elsewhere"
description = "Holds the other seat's denial."
classes = ["other"]
"#;

/// The rows and the calls of the seat `id` as the binding record holds them.
fn calls_of(id: &str) -> (RecordedRows, RecordedCalls) {
    let (rows, seats) = checked_rows(ROWS, Some("Bash"), &[]).expect("the rows check");
    let seat: &ComposedSeat = seats
        .iter()
        .find(|s| s.row_id().as_str() == id)
        .expect("the seat");
    (recorded(&rows, seat), RecordedCalls::of(seat))
}

/// The line printed for a call of `tool` under the seat `id`, none where nothing refuses it.
fn refused(id: &str, tool: &str) -> Option<String> {
    let (rows, calls) = calls_of(id);
    rows.refusing_a_call(&calls, tool).map(|l| l.to_string())
}

// Mutation that fails it: the line carrying the reason or the form of another denial, a denial's
// text left out, or the id not named.
#[test]
fn a_tool_denied_whole_is_refused_with_the_denial_s_id_its_reason_and_its_allowed_form() {
    assert_eq!(
        refused("giving", "WebFetch").as_deref(),
        Some("`no_fetch` A fetch leaves the machine. Read the stored page.")
    );
}

// Mutation that fails it: a wildcard line taken as the text it spells, a server's name matching a
// tool of another server, or the shell tool denied whole matching nothing.
#[test]
fn a_wildcard_a_server_s_name_and_the_shell_tool_denied_whole_refuse_the_tools_they_match() {
    assert_eq!(
        refused("webbed", "WebSearch").as_deref(),
        Some("`no_web` The web is closed. Ask for it.")
    );
    assert_eq!(
        refused("giving", "mcp__closed__read").as_deref(),
        Some("`no_server` That server is closed. Use the other server.")
    );
    assert_eq!(refused("giving", "mcp__closed2__read"), None);
    assert_eq!(
        refused("shell_free", "Bash").as_deref(),
        Some("`no_shell` No shell here. Use a tool.")
    );
    assert_eq!(refused("shell_free", "Read"), None);
}

// Mutation that fails it: a line in parentheses matched against a tool's name.
#[test]
fn a_line_in_parentheses_refuses_no_tool_by_its_name() {
    for tool in ["Bash", "Edit", "Read", "Write"] {
        assert_eq!(refused("giving", tool), None, "{tool}");
        assert_eq!(refused("webbed", tool), None, "{tool}");
    }
}

// Mutation that fails it: the denials of every row recorded and looked at, not those the seat's
// classes give.
#[test]
fn a_denial_of_a_class_the_seat_is_not_given_refuses_nothing() {
    assert_eq!(refused("giving", "WebSearch"), None);
    assert!(refused("elsewhere", "WebSearch").is_some());
    assert_eq!(refused("elsewhere", "WebFetch"), None);
}

// Mutation that fails it: the denial named by an order other than the rows' ids, or the lines of
// two denials printed together.
#[test]
fn a_call_two_denials_refuse_names_the_first_by_id() {
    let line = refused("webbed", "WebFetch").expect("refused");
    assert!(line.starts_with("`no_fetch` "), "{line}");
    assert_eq!(line.lines().count(), 1, "{line}");
}

/// The line printed for the call `text` of the shell tool under the seat `id`, none where no line on
/// a command refuses one of its commands.
fn refused_command(id: &str, text: &str) -> Option<String> {
    let (rows, calls) = calls_of(id);
    let commands = Commands::read(text, &[]).expect("the call reads");
    rows.refusing_a_command(&calls, "Bash", &commands)
        .map(|l| l.to_string())
}

// Mutation that fails it: the command left out, the whole call named in its place, or a line break
// in the command printed as one.
#[test]
fn a_command_of_leading_words_is_refused_naming_the_denial_and_the_command_on_one_line() {
    assert_eq!(
        refused_command("giving", "cd x && git restore --force . | cat").as_deref(),
        Some("`no_restore` A restore loses work. Commit first. `git restore --force .`")
    );
    assert_eq!(
        refused_command("giving", "git restore 'a\nb' --force").as_deref(),
        Some("`no_restore` A restore loses work. Commit first. `git restore 'a\\nb' --force`")
    );
    assert_eq!(refused_command("giving", "git restore ."), None);
    assert_eq!(
        refused_command("giving", "echo 'git restore --force'"),
        None
    );
}

// Mutation that fails it: a line of one word before a colon matched, by its trailing wildcard or as
// the text it spells, or a line on another tool matched against the command.
#[test]
fn a_line_of_one_word_before_a_colon_or_on_another_tool_refuses_no_command() {
    for text in ["rm x", "rm", "rm:x", "run_in_background:true", "/x/y"] {
        assert_eq!(refused_command("webbed", text), None, "{text}");
    }
}

// Mutation that fails it: the place of a command not looked at.
#[test]
fn a_command_where_the_documentation_is_silent_is_refused_by_none() {
    for text in [
        "if git restore --force .; then a; fi",
        "{ git restore --force .; }",
        "f() { git restore --force .; }",
        "cat <<E\n$(git restore --force .)\nE\n",
    ] {
        assert_eq!(refused_command("giving", text), None, "{text}");
    }
}

// Mutation that fails it: a seat with no line on a command said to have one, by a line of one word
// before a colon, by a line on another tool, or by the denials of another seat.
#[test]
fn a_seat_denies_a_command_where_a_line_that_is_answered_is_among_its_calls() {
    for (id, denies) in [("giving", true), ("shell_free", false), ("elsewhere", false)] {
        let (rows, calls) = calls_of(id);
        assert_eq!(rows.deny_a_command(&calls, "Bash"), denies, "{id}");
        assert!(!rows.deny_a_command(&calls, "Edit2"), "{id}");
    }
}

// Mutation that fails it: a control character other than a line break printed as it is, or a letter
// outside ASCII or a backslash of the command's own printed as an escape.
#[test]
fn a_control_character_of_the_command_is_printed_as_its_escape() {
    assert_eq!(
        refused_command(
            "giving",
            "git restore 'ä\\n\u{1b}[2J\r\t\u{7f}\u{9b}\u{2028}' --force"
        )
        .as_deref(),
        Some(
            "`no_restore` A restore loses work. Commit first. `git restore \
             'ä\\n\\u{1b}[2J\\r\\t\\u{7f}\\u{9b}\\u{2028}' --force`"
        )
    );
}
