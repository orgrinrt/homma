//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface write`: the rows and the values the bound seat's classes
//! give, laid out under the guard and written to both places the generator
//! reaches, the user settings first and the project's local settings second.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow};
use homma_api::surface_keys::{PlaceWriter, Reachable};
use homma_api::{AbsPath, HandlerValue, HookPlace};
use homma_core::Config;
use homma_core::release::git;
use homma_org::surface_keys::layout;

use super::place::{Hooks, Owned, Writer};
use super::{Printer, guard, rows};
use crate::cmd::{Outcome, agent, seat};

/// The host's config directory: `CLAUDE_CONFIG_DIR`, else `.claude` in the
/// home.
pub(crate) fn host_config() -> Result<PathBuf> {
    std::env::var_os("CLAUDE_CONFIG_DIR")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".claude")))
        .ok_or_else(|| anyhow!("neither `CLAUDE_CONFIG_DIR` nor `HOME` is set"))
}

/// The writer of the two places of the clone at `cfg`'s workspace root.
pub(crate) fn writer(cfg: &Config) -> Result<Writer> {
    let clone = AbsPath::new(std::path::absolute(&cfg.workspace.path)?)?;
    let config = AbsPath::new(std::path::absolute(host_config()?)?)?;
    let git = AbsPath::new(std::path::absolute(git::common_dir(clone.as_path())?)?)?;
    let denied = agent::denied_for_aggregating(cfg, &clone)?;
    Writer::new(&config, &clone, &git, &denied)
}

/// `homma surface write`.
pub fn write(cfg: &Config, manifest: &Path, out: &mut Printer) -> Result<Outcome> {
    let Some(rows) = rows(cfg, manifest, out)? else {
        return Ok(Outcome::Exit(1));
    };
    // A session with no binding keeps nothing a seat gave: no value is
    // written, and every key the records hold is taken away.
    let record = seat::bound_record(&cfg.workspace.path)?;
    let given = record
        .as_ref()
        .map(seat::Recorded::values)
        .unwrap_or_default();
    let laid = match layout(&guard(cfg), &rows, &given, &BTreeMap::new()) {
        Ok(l) => record.is_some().then_some(l),
        Err(refused) => {
            for line in refused {
                out.line(line);
            }
            return Ok(Outcome::Exit(1));
        },
    };
    let writer = writer(cfg)?;
    let root = std::path::absolute(&cfg.workspace.path)?;
    for place in [Reachable::UserSettings, Reachable::ProjectSettings] {
        let user = place == Reachable::UserSettings;
        writer
            .write(place, Owned {
                laid:  laid
                    .as_ref()
                    .map(|l| l.at(place).to_vec())
                    .unwrap_or_default(),
                lists: record
                    .as_ref()
                    .filter(|_| user)
                    .map(seat::Recorded::lists)
                    .unwrap_or_default(),
                hooks: user.then(|| {
                    Hooks {
                        given: if record.is_some() { user_hooks(cfg, &root) } else { Vec::new() },
                        under: root.clone(),
                    }
                }),
                whole: true,
            })
            .with_context(|| format!("writing {}", place.as_str()))?;
    }
    Ok(Outcome::Ok)
}

/// The registrations the hook rows of the user place give, each its event
/// and its matcher group: the command made absolute under `root`, the row's
/// arguments quoted after it, and the host's own handler fields the row
/// gives.
fn user_hooks(cfg: &Config, root: &Path) -> Vec<(String, serde_json::Value)> {
    cfg.agent
        .hooks
        .iter()
        .filter(|(_, row)| row.place() == HookPlace::User)
        .map(|(event, row)| {
            let mut handler = serde_json::Map::new();
            handler.insert("type".into(), "command".into());
            handler.insert("command".into(), row.command(root).into());
            for (field, value) in row.handler() {
                handler.insert(field.clone(), match value {
                    HandlerValue::Flag(b) => (*b).into(),
                    HandlerValue::Number(n) => (*n).into(),
                    HandlerValue::Text(t) => t.clone().into(),
                });
            }
            (
                event.to_string(),
                serde_json::json!({ "matcher": row.matcher(), "hooks": [handler] }),
            )
        })
        .collect()
}
