//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma seat denied`: the call the host hands a hook before every call, answered from the denials
//! of the bound seat. The tool's name is matched against the lines with no parentheses the seat's
//! denials give, and each command of a call of the shell tool against the lines on that tool, both
//! through the one matcher. The call's text is read into its commands by `homma-org` alone; a call
//! this verb does not answer is the host's own line's to refuse.

use std::io::Read;

use anyhow::Result;
use homma_core::Config;
use homma_org::seats::{Commands, RecordedRows};
use homma_org::surface_keys::{RecordedCalls, Shown};

use super::bound_record;
use crate::cmd::Outcome;
use crate::cmd::start::payload::text_at;

/// One line on standard error and exit 1: the verb could not read what it needs, and the host lets
/// the call go on, its own lines refusing every call they refuse.
fn unread(line: &str) -> Outcome {
    eprintln!("{line}");
    Outcome::Exit(1)
}

/// `homma seat denied`: the call on `input`, one JSON object, answered from the binding record.
/// Where a line of the bound seat's denials refuses the call, the denial's id, its reason and its
/// allowed form, with the command it refuses where the line is on one, are one line on standard
/// error and the exit is 2, the status that blocks a call before the host reads its permission
/// rules. Where none does, or no seat is bound, nothing is printed and the exit is 0. A binding
/// record that does not read, a key the verb needs unset, a call that is no JSON object or lacks a
/// field, and a command's text that does not read into its commands are one line on standard error
/// and exit 1.
///
/// # Errors
/// None: every refusal is the line and the exit.
pub fn denied(cfg: &Config, input: &mut impl Read) -> Result<Outcome> {
    let record = match bound_record(&cfg.workspace.path) {
        Ok(Some(record)) => record,
        Ok(None) => return Ok(Outcome::Ok),
        Err(refused) => return Ok(unread(&format!("{refused:#}"))),
    };
    let Some(field) = &cfg.start.call_tool_field else {
        return Ok(unread(
            "`[start] call_tool_field` is unset, so the tool of the call is not read",
        ));
    };
    let mut call = String::new();
    if input.read_to_string(&mut call).is_err() {
        return Ok(unread(&format!(
            "the call does not read, so the field `{}` is not found",
            field.join(".")
        )));
    }
    let tool = match text_at(&call, field) {
        Ok(tool) => tool,
        Err(line) => return Ok(unread(&line)),
    };
    let rows = match record.rows(cfg) {
        Ok(rows) => rows,
        Err(refused) => return Ok(unread(&format!("{refused:#}"))),
    };
    // The lines on a tool's name first: they need no text, so one that refuses the shell tool
    // refuses a call whose text does not read.
    let refusal = match rows.refusing_a_call(record.calls(), &tool) {
        Some(line) => Ok(Some(line)),
        None => refusing_a_command(cfg, &rows, record.calls(), &tool, &call),
    };
    Ok(match refusal {
        Ok(Some(line)) => {
            eprintln!("{line}");
            Outcome::Exit(2)
        },
        Ok(None) => Outcome::Ok,
        Err(line) => unread(&line),
    })
}

/// The refusal of a command of `call`, a call of `tool`, none where no line refuses one. The text is
/// read only for a call of the shell tool under a seat that denies a command.
///
/// # Errors
/// The one line that says what does not read: a key that is needed and unset, the command's field,
/// or its text.
fn refusing_a_command(
    cfg: &Config,
    rows: &RecordedRows,
    calls: &RecordedCalls,
    tool: &str,
    call: &str,
) -> Result<Option<Shown>, String> {
    let Some(shell) = cfg.start.shell_tool.as_deref() else {
        return if rows.deny_leading_words() {
            Err(
                "`[start] shell_tool` is unset, so no denial of leading words is matched"
                    .to_string(),
            )
        } else {
            Ok(None)
        };
    };
    if tool != shell || !rows.deny_a_command(calls, shell) {
        return Ok(None);
    }
    let Some(field) = &cfg.start.call_command_field else {
        return Err(
            "`[start] call_command_field` is unset, so the command of the call is not read"
                .to_string(),
        );
    };
    let commands = Commands::read(&text_at(call, field)?, cfg.start.wrappers())
        .map_err(|unread| unread.to_string())?;
    Ok(rows.refusing_a_command(calls, shell, &commands))
}
