//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A start asks a person for a role only where its input is a terminal and `[start] ask_seconds`
//! is set, and only where the option, the variable and the key name none: it lists the roles there
//! are, reads one line and takes the role it names. An empty line, the end of the input, a line no
//! role row answers and no line within the limit each end the ask as no role. Anywhere else it
//! never asks and never reads its input.

use std::io::{BufRead, Write};
use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;

use anyhow::Result;
use homma_api::Workspace;
use homma_core::Config;

use super::role::{self, Named};
use crate::cmd::seat::{self, Composing};

/// One line of the standard input, none at the end of the input or where it does not read. The
/// read is a thread's, so a line that never comes ends the wait and not the process.
fn read_line(seconds: u64) -> Option<String> {
    let (send, recv) = mpsc::channel();
    std::thread::spawn(move || {
        let mut line = String::new();
        let read = std::io::stdin().lock().read_line(&mut line);
        // The start may have gone on without the line: nobody is left to take it then.
        let _ = send.send(matches!(read, Ok(n) if n > 0).then_some(line));
    });
    recv.recv_timeout(Duration::from_secs(seconds))
        .ok()
        .flatten()
}

/// The role a person at the terminal names, none where the start does not ask or the ask ends as
/// no role.
///
/// # Errors
/// A file of the rows cannot be read.
pub(crate) fn role(
    cfg: &Config,
    manifest: &Path,
    ws: &Workspace,
    terminal: bool,
    option: Option<&str>,
) -> Result<Option<String>> {
    let Some(seconds) = cfg.start.ask_seconds.filter(|_| terminal) else {
        return Ok(None);
    };
    if !matches!(role::named(cfg, option), Named::None) {
        return Ok(None);
    }
    // Rows that do not read are a bind's to say, once the bind is made without a role.
    let Some(roles) = seat::role_ids(cfg, manifest)? else {
        return Ok(None);
    };
    println!(
        "no role is set: name one of these roles within {seconds} seconds, or send an empty line for none"
    );
    for id in &roles {
        println!("  {id}");
    }
    std::io::stdout().flush().ok();
    let Some(line) = read_line(seconds) else {
        return Ok(None);
    };
    let answer = line.trim();
    if answer.is_empty() {
        return Ok(None);
    }
    if roles.iter().any(|id| id == answer) {
        return Ok(Some(answer.to_string()));
    }
    // A line no row answers is said as a prompt's is, naming the roles there are.
    if let Err(Composing::NoRole(lines)) = seat::composing(cfg, manifest, ws, answer)? {
        for line in &lines {
            println!("{line}");
        }
    }
    Ok(None)
}
