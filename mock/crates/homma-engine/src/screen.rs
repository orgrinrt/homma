//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the reader stops with, as it is printed: the usage screen, with the workspace's tools under
//! the root's, and the refusal line.

use std::io::IsTerminal;
use std::path::Path;

use anyhow::{Result, bail};
use kolli::{Help, Outcome as Read, Refusal, Stop, Terminal, Usage, Width};

use crate::cmd::{Engine, Globals, Outcome, manifest_path, tools};

/// How wide a screen that goes to `to` is laid out: what `COLUMNS` says where `to` is a terminal, and
/// elsewhere the widest the layout takes, so nothing on it is cut.
fn width(to: &impl IsTerminal) -> Width {
    let whole = Width::new(u16::MAX);
    if to.is_terminal() { Terminal::detect().width_or(whole) } else { whole }
}

/// The usage screen `help` asks for, as it goes to `to`. The root's ends with the `Tools:` section of the
/// workspace
/// `config` or `dir` names.
pub fn usage(
    help: &Help,
    config: Option<&Path>,
    dir: Option<&Path>,
    to: &impl IsTerminal,
) -> String {
    let mut text = String::new();
    // A string takes every write.
    let _ = kolli::render(&Usage::new(help), width(to), &mut text);
    if !text.ends_with('\n') {
        text.push('\n');
    }
    if help.trail.iter().count() == 1 {
        let manifest = manifest_path(config, dir);
        if let Some(section) = tools::help_section(&tools::root(&manifest)) {
            text.push('\n');
            text.push_str(&section);
            text.push('\n');
        }
    }
    text
}

/// The one line a refusal is said in.
pub fn refused(refusal: &Refusal<'_>) -> String {
    let mut rows = [0usize; 64];
    let mut line = String::new();
    // A string takes every write.
    let _ = kolli::refused("homma", refusal, &mut rows, &mut line);
    line
}

/// The screen of the command `words` name, printed on standard error for a command named bare,
/// which ends with status 2.
pub fn bare(words: &[&str], globals: &Globals) -> Result<Outcome> {
    let mut line = words.to_vec();
    line.push("--help");
    let Read::Err(Stop::Help(help)) = kolli::read(&line, &mut Engine::new(|_| {})) else {
        bail!("`{}` names no command", words.join(" "));
    };
    eprint!(
        "{}",
        usage(
            &help,
            globals.config.as_deref(),
            globals.dir.as_deref(),
            &std::io::stderr()
        )
    );
    Ok(Outcome::Exit(2))
}
