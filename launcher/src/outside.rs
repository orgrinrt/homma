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

use notko::Maybe;
use renki::{Command, Header, Invocation};
use renki_config::{Walk, misplaced_keys};

use crate::TOOL;
use crate::settings::{OUTSIDE_WORKSPACE, SETTINGS, expand_home};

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
/// Its manifest is looked for and read here, so that a refusal names the setting and the directory:
/// the run that is started for it knows nothing of the setting, and its line gives the name of the
/// file alone, which the person's own file has too.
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
            "{OUTSIDE_WORKSPACE} is {text:?}, which comes to {}: HOME is no absolute path",
            root.display()
        ));
    }
    let path = root.join(manifest);
    if !path.is_file() {
        return Err(format!(
            "{OUTSIDE_WORKSPACE} is {text:?}, and there is no {manifest} in it"
        ));
    }
    serves(&path).map_err(|refused| {
        format!(
            "{OUTSIDE_WORKSPACE} names {}, whose manifest is refused: {refused}",
            root.display()
        )
    })?;
    Ok(root)
}

/// Whether a run under the manifest at `path` gets as far as looking for its engine, or why not.
///
/// A malformed row of a built engine is left to that run, whose line gives the whole path.
fn serves(path: &Path) -> Result<(), String> {
    renki::with_manifest(path, |stack| {
        if let Maybe::Is((key, layer)) = misplaced_keys(SETTINGS, stack.layers()).step() {
            return Err(format!(
                "{} sets {key:?}, which is a user setting and belongs in your own file",
                layer.label()
            ));
        }
        let keys = &TOOL.pin_keys;
        if Header::of_keys(keys, &stack).pin.is_none() && !names_an_engine() {
            return Err(format!(
                "{} has no pin of an engine, which is one of {}, {}, {} and {}",
                TOOL.config_file, keys.version, keys.tag, keys.rev, keys.branch
            ));
        }
        Ok(())
    })
}

/// Whether the call names an engine itself, with which no pin is asked for.
///
/// The words are looked at and not parsed, so one that is the engine's to read counts too. The run
/// that is started says of the missing pin then what it says anywhere.
fn names_an_engine() -> bool {
    std::env::args_os().any(|word| {
        word.to_str()
            .and_then(|word| word.strip_prefix(TOOL.engine_flag))
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('='))
    })
}
