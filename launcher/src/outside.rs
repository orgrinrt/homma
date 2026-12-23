//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The engine's verbs that run outside every workspace.
//!
//! The launcher finds its engine by the pin of a workspace, and outside every one there is none.
//! A verb that is asked about what lies where the person stands runs there all the same, with the
//! engine of the workspace the person names in [`OUTSIDE_WORKSPACE`], which serves it as it does
//! where `HOMMA_ROOT` names one: with its settings, its store and its model. A verb that is asked
//! about a workspace is no row here, since it would act on that one from a directory that has
//! nothing to do with it.

use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};

use renki::{Command, Invocation};

use crate::TOOL;
use crate::settings::{OUTSIDE_WORKSPACE, expand_home};

/// The rows of the process entry: the launcher's own command, and the engine's verbs that are let
/// through. `renki` tries them before it asks for a root.
pub const COMMANDS: &[Command] = &[
    crate::workspace::COMMANDS[0],
    let_through("search", "The files under this directory, searched."),
    let_through("read", "A file, by what it holds before it is read whole."),
    let_through("more", "What an earlier call kept."),
    let_through(
        "diff",
        "The change of the repository here, in its short form.",
    ),
];

/// The row of the engine's verb `name`.
const fn let_through(name: &'static str, doc: &'static str) -> Command {
    Command {
        name,
        doc,
        run,
    }
}

/// Run the verb: under the root that was found, or else with the engine of the workspace the
/// person names.
fn run(inv: &Invocation<'_>) -> Result<(), String> {
    if inv.root().is_some() {
        // The same arguments under the descriptor without these rows, which goes on to the engine
        // and comes back only where that was refused, having said why.
        let _ = renki::run_without_sanitizing(&TOOL);
        std::process::exit(1);
    }
    let variable = TOOL.root_env();
    // The run started below always has the variable set, so one that finds no root ends here.
    if let Some(value) = std::env::var_os(&variable).filter(|value| !value.is_empty()) {
        return Err(format!(
            "{variable} is set to {}, which is not a directory, and there is no {} in {} or any \
             directory above it",
            Path::new(&value).display(),
            TOOL.config_file,
            inv.cwd().display()
        ));
    }
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let text = inv
        .setting(OUTSIDE_WORKSPACE)
        .ok_or_else(|| format!("the launcher declares no setting {OUTSIDE_WORKSPACE:?}"))?;
    let root = named(text, home.as_deref(), inv.cwd())?;
    let own = std::env::current_exe().map_err(|e| format!("the launcher's own file: {e}"))?;
    let mut words = std::env::args_os();
    let mut again = std::process::Command::new(&own);
    // `renki` reads the name it was started by, so the second run has it too.
    if let Some(name) = words.next() {
        again.arg0(name);
    }
    let refused = again.args(words).env(variable, root).exec();
    Err(format!("{} did not start again: {refused}", own.display()))
}

/// The workspace `text` names, for a call in `cwd`.
///
/// It is looked at for the manifest here, so that the refusal names the setting: the run that is
/// started for it would say that no pin is found.
fn named(text: &str, home: Option<&Path>, cwd: &Path) -> Result<PathBuf, String> {
    let manifest = TOOL.config_file;
    if text.is_empty() {
        return Err(format!(
            "no {manifest} found in {} or any directory above it, and no workspace is named for a \
             call outside one: `homma config set {OUTSIDE_WORKSPACE} <path>` names it",
            cwd.display()
        ));
    }
    let root = expand_home(text, home)?;
    if !root.is_absolute() {
        return Err(format!(
            "{OUTSIDE_WORKSPACE} is {text:?}, which is relative; it has to be an absolute path or \
             start with ~"
        ));
    }
    if !root.join(manifest).is_file() {
        return Err(format!(
            "{OUTSIDE_WORKSPACE} is {text:?}, and there is no {manifest} in it"
        ));
    }
    Ok(root)
}
