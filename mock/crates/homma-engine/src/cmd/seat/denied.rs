//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma seat denied`: the call the host hands a hook before every call, answered from the denials
//! of the bound seat. It matches the tool's name against the lines with no parentheses the seat's
//! denials give, through the one matcher, and matches no line in parentheses against any call: no
//! shell text is read here, and the host's own line refuses what such a line matches. The one place
//! homma reads a shell command's text is `homma start held`, which compares it whole with the one
//! repair its line names and splits none.

use std::io::Read;

use anyhow::Result;
use homma_core::Config;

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
/// Where a line with no parentheses of the bound seat's denials refuses the call, the denial's id,
/// its reason and its allowed form are one line on standard error and the exit is 2, the status
/// that blocks a call before the host reads its permission rules. Where none does, or no seat is
/// bound, nothing is printed and the exit is 0. A binding record that does not read, a key the verb
/// needs unset and a call that is no JSON object or lacks the tool's field are one line on standard
/// error and exit 1.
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
    match rows.refusing_a_call(record.calls(), &tool) {
        Some(line) => {
            eprintln!("{line}");
            Ok(Outcome::Exit(2))
        },
        None => Ok(Outcome::Ok),
    }
}
