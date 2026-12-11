//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A start asks for a role only where its input is a terminal and `[start] ask_seconds` is set:
//! it lists the roles, reads one line and binds the answer as a prompt's role is bound. An empty
//! line, the end of input, a line no row answers and no line within the limit each end the ask as
//! no role. Anywhere else it never asks and never reads its input.

#![cfg(unix)]

mod support;

use std::path::Path;

use support::bin;
use support::start::{
    TABLE,
    bound,
    bound_role,
    by_hand,
    environment,
    local_role,
    own_file,
    record,
    said,
    without_a_role,
};
use support::steps::{marks, with_steps};
use support::terminal::{self, END_OF_INPUT, Ended};

/// The fixture whose roles are `builder` and `reviewer`, with no role set by the key and the table
/// carrying `ask_seconds` where `seconds` is given.
fn fixture(seconds: Option<u64>) -> tempfile::TempDir {
    let table = match seconds {
        Some(s) => format!("{TABLE}ask_seconds = {s}\n"),
        None => TABLE.to_string(),
    };
    let d = with_steps(&table, &[marks("own", "")], &[marks("theirs", "")]);
    without_a_role(d.path());
    d
}

/// Whether every role of the fixture is listed, each on a line of its own.
fn listed(seen: &[String]) -> bool {
    ["builder", "reviewer"]
        .iter()
        .all(|id| seen.iter().any(|l| l.trim() == *id))
}

/// Whether any line printed is a role's id alone, which only the listing prints.
fn lists_a_role(said: &str) -> bool {
    said.lines()
        .any(|l| matches!(l.trim(), "builder" | "reviewer"))
}

/// A start of the fixture run with a terminal that is answered with `then` once the roles are
/// listed.
fn asked(root: &Path, then: impl FnOnce(&mut terminal::Terminal)) -> Ended {
    let mut term = terminal::begin(root, &[], &[]);
    term.until(listed);
    then(&mut term);
    term.end()
}

/// What the start printed where it found no role, as a start with no terminal prints it.
fn no_role_line(root: &Path) -> String {
    let out = by_hand(root);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .find(|l| l.contains("no role is set"))
        .expect("the bind says no role is set")
        .to_string()
}

/// The ask ended as no role: the start went on as a session with no binding, wrote no role and said
/// what a bind that finds none says.
fn ended_as_no_role(root: &Path, ended: &Ended, line: &str) {
    assert_eq!(ended.code, Some(0), "{}", ended.said);
    assert!(!bound(root), "no seat is bound: {}", ended.said);
    assert_eq!(local_role(root), None, "no role is written");
    assert!(ended.says(line), "the bind's line is said: {}", ended.said);
    let rec = record(root).expect("the start wrote its record");
    assert!(
        rec.get("refused").is_none(),
        "the start is not refused: {rec:?}"
    );
}

#[test]
fn a_start_with_no_role_lists_the_roles_before_it_reads_and_binds_the_answer() {
    let d = fixture(Some(20));
    own_file(d.path());
    let ended = asked(d.path(), |t| t.line("reviewer"));
    assert_eq!(ended.code, Some(0), "{}", ended.said);
    assert_eq!(bound_role(d.path()).as_deref(), Some("reviewer"));
    assert_eq!(
        local_role(d.path()).as_deref(),
        Some("reviewer"),
        "the answer is written where the clone has its file"
    );
}

#[test]
fn the_answer_the_ask_wrote_is_the_key_of_the_next_start() {
    let d = fixture(Some(20));
    own_file(d.path());
    let ended = asked(d.path(), |t| t.line("reviewer"));
    assert_eq!(ended.code, Some(0), "{}", ended.said);
    let out = by_hand(d.path());
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(!lists_a_role(&String::from_utf8_lossy(&out.stdout)));
    assert_eq!(bound_role(d.path()).as_deref(), Some("reviewer"));
}

#[test]
fn where_the_clone_has_no_file_the_answer_is_bound_as_the_option_and_written_nowhere() {
    let d = fixture(Some(20));
    let ended = asked(d.path(), |t| t.line("reviewer"));
    assert_eq!(ended.code, Some(0), "{}", ended.said);
    assert_eq!(bound_role(d.path()).as_deref(), Some("reviewer"));
    assert!(!d.path().join("homma.local.toml").exists());
    assert!(
        ended.says("homma local set session.role reviewer"),
        "the line says how the role is kept: {}",
        ended.said
    );
}

#[test]
fn an_empty_line_ends_the_ask_as_no_role() {
    let d = fixture(Some(20));
    own_file(d.path());
    let line = no_role_line(d.path());
    let ended = asked(d.path(), |t| t.line(""));
    ended_as_no_role(d.path(), &ended, &line);
}

#[test]
fn the_end_of_input_ends_the_ask_as_no_role() {
    let d = fixture(Some(20));
    own_file(d.path());
    let line = no_role_line(d.path());
    let ended = asked(d.path(), |t| t.type_in(END_OF_INPUT));
    ended_as_no_role(d.path(), &ended, &line);
}

#[test]
fn a_line_no_row_answers_is_said_naming_the_roles_and_ends_the_ask_as_no_role() {
    let d = fixture(Some(20));
    own_file(d.path());
    let line = no_role_line(d.path());
    let ended = asked(d.path(), |t| t.line("nobody"));
    ended_as_no_role(d.path(), &ended, &line);
    assert!(
        ended
            .said
            .lines()
            .any(|l| l.contains("builder") && l.contains("reviewer")),
        "one line names the roles there are: {}",
        ended.said
    );
}

#[test]
fn no_line_within_the_limit_ends_the_ask_as_no_role() {
    let d = fixture(Some(1));
    own_file(d.path());
    let line = no_role_line(d.path());
    let ended = asked(d.path(), |_| {});
    ended_as_no_role(d.path(), &ended, &line);
}

#[test]
fn with_ask_seconds_unset_a_terminal_is_never_asked_and_its_input_never_read() {
    let d = fixture(None);
    own_file(d.path());
    let line = no_role_line(d.path());
    let mut term = terminal::begin(d.path(), &[], &[]);
    // A role waits on the terminal's input: a start that read it would bind it.
    term.line("reviewer");
    let ended = term.end();
    ended_as_no_role(d.path(), &ended, &line);
    assert!(
        !lists_a_role(&ended.said),
        "no role is listed: {}",
        ended.said
    );
}

#[test]
fn an_input_from_nothing_or_a_pipe_is_never_asked_with_ask_seconds_set() {
    let d = fixture(Some(20));
    own_file(d.path());
    let line = no_role_line(d.path());
    // A pipe holding nothing, as the helper above runs it.
    let piped = by_hand(d.path());
    assert_eq!(piped.status.code(), Some(0), "{}", said(&piped));
    assert!(!bound(d.path()));
    assert!(!lists_a_role(&String::from_utf8_lossy(&piped.stdout)));
    // An input from nothing at all.
    let mut cmd = std::process::Command::new(bin().get_program());
    cmd.arg("--config")
        .arg(d.path().join("homma.toml"))
        .arg("start")
        .current_dir(d.path())
        .env_remove("CLAUDE_PROJECT_DIR")
        .stdin(std::process::Stdio::null());
    for (name, value) in environment(d.path(), &[]) {
        match value {
            Some(value) => cmd.env(name, value),
            None => cmd.env_remove(name),
        };
    }
    let out = cmd.output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let printed = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(!bound(d.path()));
    assert!(!lists_a_role(&printed), "no role is listed: {printed}");
    assert!(
        printed.contains(&line),
        "the bind's line is said: {printed}"
    );
}

#[test]
fn a_role_the_key_names_is_never_asked() {
    let d = fixture(Some(20));
    support::surface::edit(
        d.path(),
        "homma.toml",
        "role_var = ",
        "role = \"builder\"\nrole_var = ",
    );
    support::seats::run_git(d.path(), &["commit", "-qam", "the key names the role"]);
    let mut term = terminal::begin(d.path(), &[], &[]);
    term.line("reviewer");
    let ended = term.end();
    assert_eq!(ended.code, Some(0), "{}", ended.said);
    assert_eq!(bound_role(d.path()).as_deref(), Some("builder"));
    assert!(
        !lists_a_role(&ended.said),
        "no role is listed: {}",
        ended.said
    );
}
