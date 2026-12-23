//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What of the workspace cites an address: the presets `beside` under `[fetch]` names, each asked for it
//! as the group beside a search's hits is asked.

use std::path::Path;

use homma_api::FetchConfig;
use homma_core::Config;

#[cfg(feature = "search")]
pub use crate::cmd::search::beside::BesideOut as Group;

/// The heading of a group.
const HEADING: &str = "CITED";

/// A preset's group, of which an engine with no search has none.
#[cfg(not(feature = "search"))]
#[derive(Debug, serde::Serialize)]
pub enum Group {}

#[cfg(not(feature = "search"))]
impl Group {
    fn render(&self, _: &str, _: &mut dyn std::io::Write) -> std::io::Result<()> {
        match *self {}
    }
}

/// What each preset of `table` finds of the workspace at `root` citing the address `url`, or a near one,
/// or one that goes on from it. A preset that cannot be asked is a group that says so.
///
/// # Errors
/// Why none of them could be asked, for the verb to say and go on.
#[cfg(feature = "search")]
pub fn of(root: &Path, cfg: &Config, table: &FetchConfig, url: &str) -> Result<Vec<Group>, String> {
    use std::time::SystemTime;

    use crate::cmd::search::current::Brought;
    use crate::cmd::search::{Beside, discover};

    if table.beside.is_empty() {
        return Ok(Vec::new());
    }
    let search = discover::search_config(cfg, false).map_err(|e| format!("{e:#}"))?;
    let content = discover::content_name(cfg.content_repo.as_deref(), root);
    let beside = Beside::over(
        &search,
        &table.beside,
        table.beside_limit,
        super::held::phrase(url),
        &[("phrase", "true")],
        discover::of_workspace(cfg, root, &content, &search),
    );
    Ok(beside.of(
        &[],
        &[],
        SystemTime::now(),
        &mut Brought::waiting(search.wait_secs),
    ))
}

/// None, since this engine asks no index.
///
/// # Errors
/// That it does not, where the table names a preset.
#[cfg(not(feature = "search"))]
pub fn of(_: &Path, _: &Config, table: &FetchConfig, _: &str) -> Result<Vec<Group>, String> {
    if table.beside.is_empty() {
        return Ok(Vec::new());
    }
    Err("this engine was built without its search".to_string())
}

/// `groups` as a person reads them, nothing of one that was asked and found none.
pub fn to_a_person(groups: &[Group]) -> std::io::Result<String> {
    let mut text = Vec::new();
    for group in groups {
        group.render(HEADING, &mut text)?;
    }
    Ok(String::from_utf8_lossy(&text).into_owned())
}
