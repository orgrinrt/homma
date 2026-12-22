//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The denial a call is refused by: through a line with no parentheses, matched against the tool's
//! name, or through a line on the shell tool, matched against each command of the call. A line on
//! another tool's argument or on a parameter of a call is matched against nothing here, and the
//! host's own line refuses a call such a line matches.

use super::calls::denial_lines;
use super::commands::Commands;
use super::matching::{Call, line_matches};
use super::recorded::RecordedRows;
use super::rows::DenialRow;
use crate::surface_keys::{Mark, RecordedCalls, RowId, Shown};

/// The lines of the denial `d` that have no parentheses: the tool it denies whole, and each of its
/// lines kept as written that names a tool.
fn lines_with_no_parentheses(d: &DenialRow) -> Vec<&str> {
    match (&d.tool, &d.lines) {
        (Some(tool), _) => vec![tool.as_str()],
        (None, Some(lines)) => {
            lines
                .iter()
                .map(String::as_str)
                .filter(|l| !l.contains('('))
                .collect()
        },
        (None, None) => Vec::new(),
    }
}

/// The lines of the denial `d` on a command of the shell tool `shell` that the seat's calls deny.
fn lines_on_a_command(d: &DenialRow, calls: &RecordedCalls, shell: &str) -> Vec<String> {
    denial_lines(Some(shell), d)
        .into_iter()
        .filter(|line| is_on_a_command(line, shell) && calls.denies(line))
        .collect()
}

/// Whether `line` is one on a command of the shell tool `shell`. One word before a colon is a
/// command and its trailing wildcard, or a parameter of the call and its value, and the host's
/// documentation does not say which, so such a line is not one.
fn is_on_a_command(line: &str, shell: &str) -> bool {
    line.strip_prefix(shell)
        .and_then(|rest| rest.strip_prefix('('))
        .and_then(|rest| rest.strip_suffix(')'))
        .is_some_and(|spec| {
            spec.split_once(':')
                .is_none_or(|(before, _)| before.is_empty() || before.contains(char::is_whitespace))
        })
}

impl RecordedRows {
    /// The line that names the denial refusing a call of the tool `tool`, with its reason and its
    /// allowed form as the row writes them, none where no line refuses it. A line with no
    /// parentheses refuses a call when the seat's calls deny it and it matches the tool's name, a
    /// wildcard matching any text and a server's name every tool of that server. Of two denials
    /// that refuse a call the first by id is named. No line in parentheses is matched.
    pub fn refusing_a_call(&self, calls: &RecordedCalls, tool: &str) -> Option<Shown> {
        let call = Call::tool(tool);
        self.denials()
            .values()
            .find(|d| {
                lines_with_no_parentheses(d)
                    .into_iter()
                    .any(|line| calls.denies(line) && line_matches(line, &call))
            })
            .and_then(|d| self.refusal(d))
    }

    /// Whether the seat's calls deny a line on a command of the shell tool `shell`, which is what a
    /// call's text is read for.
    pub fn deny_a_command(&self, calls: &RecordedCalls, shell: &str) -> bool {
        self.denials()
            .values()
            .any(|d| !lines_on_a_command(d, calls, shell).is_empty())
    }

    /// Whether a denial is written in leading words, whose lines are on the shell tool and are not
    /// known without its name.
    pub fn deny_leading_words(&self) -> bool {
        self.denials().values().any(|d| d.words.is_some())
    }

    /// The line that names the denial refusing one of `commands`, a call of the shell tool `shell`,
    /// with its reason, its allowed form and the command it refuses, none where no line refuses
    /// any. A command that stands where the host's documentation is silent is refused by none. Of
    /// two denials the first by id is named, with the first command it refuses.
    pub fn refusing_a_command(
        &self,
        calls: &RecordedCalls,
        shell: &str,
        commands: &Commands,
    ) -> Option<Shown> {
        self.denials().values().find_map(|d| {
            let lines = lines_on_a_command(d, calls, shell);
            let refused = commands.iter().filter(|c| c.spoken()).find(|c| {
                let call = Call::shell(shell, c.text());
                lines.iter().any(|line| line_matches(line, &call))
            })?;
            Some(
                self.refusal(d)?
                    .open(Mark::TICK)
                    .command(refused)
                    .close(Mark::TICK),
            )
        })
    }

    /// The denial `d` named, with its reason and its allowed form.
    fn refusal(&self, d: &DenialRow) -> Option<Shown> {
        let (reason, form) = (self.denial_reason(&d.id)?, self.allowed_form(&d.id)?);
        let id = RowId::read(d.id.clone());
        Some(
            Shown::line()
                .open(Mark::TICK)
                .id(&id)
                .close(Mark::TICK)
                .reason(&reason)
                .allowed(&form),
        )
    }
}
