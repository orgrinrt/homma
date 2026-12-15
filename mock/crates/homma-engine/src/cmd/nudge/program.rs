//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The programs a row names, `when` and `evidence`, run with the payload on
//! stdin.

use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

use super::REASON_VAR;

/// What a program said.
pub(crate) enum Ran {
    /// Exit 0, with what it printed.
    Yes(String),
    /// Exit 1, with what it printed.
    No(String),
    /// Anything else, with why.
    Failed(String),
}

pub(crate) fn run_program(root: &Path, path: &str, stdin: &str, reason: Option<&str>) -> Ran {
    let mut cmd = Command::new(root.join(path));
    cmd.current_dir(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(r) = reason {
        cmd.env(REASON_VAR, r);
    }
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => return Ran::Failed(format!("`{path}` did not start: {e}")),
    };
    if let Some(mut input) = child.stdin.take() {
        // a program that reads none of its input closes the pipe early, which is its right
        let _ = input.write_all(stdin.as_bytes());
    }
    let out = match child.wait_with_output() {
        Ok(o) => o,
        Err(e) => return Ran::Failed(format!("`{path}`: {e}")),
    };
    let said = String::from_utf8_lossy(&out.stdout).trim().to_string();
    match out.status.code() {
        Some(0) => Ran::Yes(said),
        Some(1) => Ran::No(said),
        other => {
            let why = String::from_utf8_lossy(&out.stderr).trim().to_string();
            let code = other.map_or_else(|| "a signal".to_string(), |c| format!("exit {c}"));
            Ran::Failed(format!("`{path}` ended with {code}: {why}"))
        },
    }
}
