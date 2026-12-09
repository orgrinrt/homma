//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma tools uncovered`: every command a rule names that nothing covers.
//!
//! A command is a code span of a rule's card or its elaboration whose first word is `homma`, or a
//! path to an executable file under the workspace root. The words of a span are its text apart at
//! white space, and a span whose first word begins with a quote is no command named. A command is
//! covered where a tool row's command is its first words, or where an allow line or a deny line of
//! a composed seat matches the span as one command of the host's shell tool, through
//! [`homma_org::seats::line_matches`], the one matcher. No text is split at a separator, a quote or
//! a nested command here.

use std::collections::BTreeSet;
use std::path::Path;

use anyhow::Result;
use homma_api::Workspace;
use homma_core::Config;
use homma_org::seats::{Call, ComposedSeat, Rows, Wrapper, line_matches};

use crate::cmd::{Outcome, rules, seat};

/// The code spans of `text`: each run between two single backticks on one line. A run of backticks
/// of any other length, a fence of three among them, opens and closes nothing.
fn spans(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    for line in text.lines() {
        let bytes = line.as_bytes();
        let mut open: Option<usize> = None;
        let mut at = 0;
        while at < bytes.len() {
            if bytes[at] != b'`' {
                at += 1;
                continue;
            }
            let start = at;
            while at < bytes.len() && bytes[at] == b'`' {
                at += 1;
            }
            if at - start != 1 {
                continue;
            }
            match open.take() {
                Some(from) => out.push(&line[from .. start]),
                None => open = Some(at),
            }
        }
    }
    out
}

/// Whether `word` is a path to an executable file under `root`.
fn executable_under(root: &Path, word: &str) -> bool {
    if !word.contains('/') {
        return false;
    }
    let (Ok(root), Ok(file)) = (root.canonicalize(), root.join(word).canonicalize()) else {
        return false;
    };
    file.starts_with(root) && is_executable(&file)
}

#[cfg(unix)]
fn is_executable(file: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(file).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn is_executable(file: &Path) -> bool {
    file.is_file()
}

/// The command `span` names, its text trimmed, none where it names none.
fn command<'a>(root: &Path, span: &'a str) -> Option<&'a str> {
    let first = span.split_whitespace().next()?;
    if first.starts_with(['"', '\'']) {
        return None;
    }
    (first == "homma" || executable_under(root, first)).then(|| span.trim())
}

/// Whether the command of `words` begins with the words `homma` and a tool row's verb.
fn run_by_a_row(rows: &Rows, words: &[&str]) -> bool {
    rows.tools().values().any(|t| {
        words.first() == Some(&"homma")
            && words[1 ..].len() >= t.verb.len()
            && words[1 ..].iter().zip(&t.verb).all(|(w, v)| w == v)
    })
}

/// Whether an allow line or a deny line of one of `seats` matches `command` as one command of the
/// shell tool `shell`.
fn matched_by_a_seat(
    seats: &[ComposedSeat],
    shell: &str,
    wrappers: &[Wrapper],
    command: &str,
) -> bool {
    let call = Call::shell(shell, command);
    seats.iter().any(|s| {
        s.permission_allow()
            .iter()
            .chain(&s.permission_deny())
            .any(|line| line_matches(line, &call, wrappers))
    })
}

/// The words `[start] shell_wrappers` lists, none where it is unset.
fn wrappers(cfg: &Config) -> Vec<Wrapper> {
    cfg.start
        .shell_wrappers
        .iter()
        .flatten()
        .map(|w| Wrapper::new(w.word.clone(), w.takes))
        .collect()
}

/// `homma tools uncovered`: one line a command not covered, the rule's name and the command apart
/// by a tab, and exit 1 on any; nothing and exit 0 where every one is covered. Where the seats or
/// the rows do not compose, the lines `seat check` says, and exit 1; where a command needs a match
/// and `[start] shell_tool` is unset, the one line naming the key, and exit 1.
///
/// # Errors
/// The rules, the rows or the organisation cannot be read.
pub fn run(cfg: &Config, manifest: &Path, ws: &Workspace) -> Result<Outcome> {
    let (rows, seats) = match seat::composed(cfg, manifest, ws, &[])? {
        Ok(composed) => composed,
        Err(lines) => return Ok(said(&lines)),
    };
    let corpus = rules::authored(cfg)?;
    let (root, wrappers) = (&cfg.workspace.path, wrappers(cfg));
    let mut named = BTreeSet::new();
    let mut unset = false;
    for rule in &corpus.rules {
        for span in spans(&rule.card)
            .into_iter()
            .chain(spans(&rule.elaboration))
        {
            let Some(command) = command(root, span) else {
                continue;
            };
            let words: Vec<&str> = command.split_whitespace().collect();
            if run_by_a_row(&rows, &words) {
                continue;
            }
            let Some(shell) = rows.shell_tool() else {
                unset = true;
                continue;
            };
            if !matched_by_a_seat(&seats, shell, &wrappers, command) {
                named.insert((rule.name.clone(), command.to_string()));
            }
        }
    }
    let mut lines: Vec<String> = named
        .into_iter()
        .map(|(rule, command)| format!("{rule}\t{command}"))
        .collect();
    if unset {
        lines.push(
            "`[start] shell_tool` is unset, so no command a tool row does not cover is matched"
                .to_string(),
        );
    }
    Ok(said(&lines))
}

/// Print each line and give exit 1 where there is any.
fn said(lines: &[String]) -> Outcome {
    for l in lines {
        println!("{l}");
    }
    if lines.is_empty() { Outcome::Ok } else { Outcome::Exit(1) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_span_is_a_run_between_single_backticks_on_one_line() {
        assert_eq!(spans("a `x y` b `z`"), ["x y", "z"]);
        assert_eq!(spans("```\nhomma a\n```"), Vec::<&str>::new());
        assert_eq!(spans("`open\nclose`"), Vec::<&str>::new());
        assert_eq!(spans("`a``b`"), ["a``b"]);
    }

    // Mutation that fails it: the quote test dropped, so `"homma x"` read as a command beginning
    // with a quote, or the first word read as `homma` by a prefix test.
    #[test]
    fn a_span_whose_first_word_begins_with_a_quote_or_is_not_homma_is_no_command() {
        let root = Path::new(".");
        assert_eq!(command(root, " homma a b "), Some("homma a b"));
        assert_eq!(command(root, "\"homma\" a"), None);
        assert_eq!(command(root, "'homma' a"), None);
        assert_eq!(command(root, "hommaa a"), None);
        assert_eq!(command(root, "  "), None);
    }
}
