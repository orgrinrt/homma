//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The one call `held` lets through while a start is held: the call of the shell tool whose command
//! is, byte for byte, the repair the line names. This is the one place homma reads a shell command's
//! text, to compare it whole with the one repair it names, and it splits none. The call is the
//! payload the host hands a hook before every call, read under `[start] call_seconds` from the
//! input, through the one reader of what the host hands a program.

use std::io::{IsTerminal, Read as _};
use std::time::Duration;

use homma_api::StartConfig;

use super::payload::text_at;

/// What the read of the call found.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Read {
    /// The input was read to its end within the bound: the call, whatever it holds.
    Call(String),
    /// The bound ended the read before the input did: the call was not read whole, and no repair
    /// could pass.
    Cut,
    /// No call was read: the input is a terminal or does not read as text, or a key the pass needs
    /// is unset, which answers as an input that holds nothing.
    Nothing,
}

/// Whether the three keys a pass needs are set: the levels of the tool, the levels of the command,
/// and the shell tool's name.
fn keys(start: &StartConfig) -> Option<(&[String], &[String], &str)> {
    Some((
        start.call_tool_field.as_deref()?,
        start.call_command_field.as_deref()?,
        start.shell_tool.as_deref()?,
    ))
}

/// The call on the input of this process, read for at most `[start] call_seconds`. Nothing is read
/// where a key of the pass is unset or the input is a terminal. A read that the bound ends is left
/// to the process's end: the thread that holds it ends with it.
pub(crate) fn read(start: &StartConfig) -> Read {
    if keys(start).is_none() || std::io::stdin().is_terminal() {
        return Read::Nothing;
    }
    let (sent, received) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut text = String::new();
        let read = std::io::stdin().lock().read_to_string(&mut text);
        let _ = sent.send(read.ok().map(|_| text));
    });
    match received.recv_timeout(Duration::from_secs(start.call_seconds())) {
        Ok(Some(text)) => Read::Call(text),
        Ok(None) => Read::Nothing,
        Err(_) => Read::Cut,
    }
}

/// Whether `call`, the payload of a hook, is a call of the shell tool whose command is `repair`
/// byte for byte. No other field of the call is read: a time limit, a flag to run in the
/// background, a sandbox's, is neither compared nor kept. An input that is no JSON object, a call
/// lacking either field and a key unset answer as with no input, which is no pass.
pub(crate) fn is_the_repair(start: &StartConfig, call: &str, repair: &str) -> bool {
    let Some((tool, command, shell)) = keys(start) else {
        return false;
    };
    text_at(call, tool).is_ok_and(|t| t == shell)
        && text_at(call, command).is_ok_and(|c| c == repair)
}
