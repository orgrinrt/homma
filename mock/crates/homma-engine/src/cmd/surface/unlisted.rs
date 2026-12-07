//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface unlisted <list>`: the vendor's published list of keys and
//! variables, a file of the content repository holding one key a line, its
//! levels joined by a dot, read against the rows. The keys it holds that no
//! row names and no guarded entry covers are counted, since a key of the list
//! is a text and the printer takes none; then every row whose key the list
//! does not hold is named, a row marked `own` passed over.

use std::collections::BTreeSet;
use std::path::Path;

use anyhow::{Context, Result};
use homma_core::Config;
use homma_org::surface_keys::Shown;

use super::{Printer, guard, rows};
use crate::cmd::Outcome;

/// `homma surface unlisted <list>`.
pub fn unlisted(cfg: &Config, manifest: &Path, list: &Path, out: &mut Printer) -> Result<Outcome> {
    let Some(rows) = rows(cfg, manifest, out)? else {
        return Ok(Outcome::Exit(1));
    };
    let file = cfg.workspace.path.join(list);
    let text = std::fs::read_to_string(&file)
        .with_context(|| format!("reading the list {}", file.display()))?;
    let listed: BTreeSet<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let named: BTreeSet<String> = rows
        .keys()
        .values()
        .map(|r| r.key().as_slice().join("."))
        .collect();
    let guarded = guard(cfg);
    let new = listed
        .iter()
        .filter(|k| !named.contains(**k))
        .filter(|k| {
            let levels: Vec<String> = k.split('.').map(str::to_string).collect();
            !guarded
                .entries()
                .iter()
                .any(|e| levels.starts_with(e.as_slice()))
        })
        .count();
    if new > 0 {
        out.line(
            Shown::line()
                .count(new)
                .said("keys of the list are named by no row and covered by no guarded entry"),
        );
    }
    for row in rows.keys().values() {
        if row.own() || listed.contains(row.key().as_slice().join(".").as_str()) {
            continue;
        }
        out.line(Shown::line().levels(row.key()).said("is not in the list"));
    }
    Ok(Outcome::Ok)
}
