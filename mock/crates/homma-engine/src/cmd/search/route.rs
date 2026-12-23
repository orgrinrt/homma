//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Where a question goes: to the indexes of a workspace, or to the files under the directory it is
//! asked in.

use std::path::Path;

use anyhow::{Result, anyhow};

use crate::cli::search::SearchArgs;

/// Where a question goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// The indexes of the workspace.
    Indexes,
    /// The files under the directory it is asked in.
    Files,
}

/// The workspace a run found.
#[derive(Debug, Clone, Copy)]
pub struct Workspace<'r> {
    /// Whether its manifest is there.
    pub found: bool,
    /// Whether the run named the manifest itself, which asks its workspace from anywhere.
    pub named: bool,
    pub root:  &'r Path,
}

/// Where the question `asked`, asked in the directory `here`, goes. One under the root goes to the
/// indexes, and so does one that names the manifest or asks what only an index answers. Any other
/// goes to the files.
///
/// # Errors
/// What only an index answers asked with no workspace there, and a form asked of the indexes.
pub fn of(ws: &Workspace<'_>, here: &Path, asked: &SearchArgs) -> Result<Route> {
    let of_an_index = index_alone(asked);
    // A manifest that is named and not there is refused by its own read.
    let indexes = ws.named || (ws.found && (of_an_index.is_some() || under(here, ws.root)));
    match (indexes, of_an_index, asked.form) {
        (true, _, Some(_)) => {
            Err(anyhow!(
                "`--form` is for a question asked of files, and this one is asked of the indexes of the \
                 workspace at {}; leave the flag out, or ask from a directory outside it",
                ws.root.display()
            ))
        },
        (true, _, None) => Ok(Route::Indexes),
        (false, Some(flag), _) => {
            Err(anyhow!(
                "`--{flag}` is asked of an index, and there is no workspace here: leave it out to search \
                 the files, or name a workspace with `--config <its homma.toml>`"
            ))
        },
        (false, None, _) => Ok(Route::Files),
    }
}

/// The first flag of `asked` that only an index answers.
pub fn index_alone(asked: &SearchArgs) -> Option<&'static str> {
    [
        ("preset", asked.preset.is_some()),
        ("under", !asked.under.is_empty()),
        ("class", !asked.class.is_empty()),
        ("since", asked.since.is_some()),
        ("until", asked.until.is_some()),
        ("spoken", asked.spoken.is_some()),
        ("phrase", asked.phrase.is_some()),
        ("newest", asked.newest.is_some()),
        ("in", !asked.only.is_empty()),
        ("members", asked.members),
        ("summarise", asked.summarise),
    ]
    .into_iter()
    .find_map(|(flag, given)| given.then_some(flag))
}

/// Whether `here` is `root` or under it, each with its links followed.
fn under(here: &Path, root: &Path) -> bool {
    match (here.canonicalize(), root.canonicalize()) {
        (Ok(here), Ok(root)) => here.starts_with(root),
        _ => false,
    }
}
