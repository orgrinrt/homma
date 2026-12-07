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
use homma_api::{AbsPath, AgentHook, HandlerValue, HookPlace};
use homma_core::Config;
use homma_core::release::git;
use homma_org::seats::Rows;
use homma_org::surface_keys::{Layout, Said, Shown, SurfaceValue, layout};

use super::check::path;
use super::place::{Hooks, Ours, Owned, Place, Writer, WrittenBy, value_at};
use super::put::value_of;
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

/// What the bound seat gives the places the generator reaches: the rows, the
/// binding record where a start wrote one, and the layout of the rows under
/// the guard, none where no seat is bound.
pub(crate) struct Given {
    pub(crate) rows:   Rows,
    pub(crate) record: Option<seat::Recorded>,
    pub(crate) laid:   Option<Layout>,
    /// The registrations the hook rows of the user place give, as the bind
    /// read the rows.
    hooks:             Vec<(String, serde_json::Value)>,
    root:              PathBuf,
}

impl Given {
    /// What the seat bound at `cfg`'s clone gives, or nothing where the rows
    /// or the guard refused, each refusal printed.
    pub(crate) fn read(cfg: &Config, manifest: &Path, out: &mut Printer) -> Result<Option<Self>> {
        // A session with no binding keeps nothing a seat gave: no value is
        // given, and every key the records hold is taken away.
        let record = seat::bound_record(&cfg.workspace.path)?;
        // A bound seat's rows are read as its start read them, so a row an
        // untracked layer or an uncommitted edit gives reaches no place.
        let rows = if record.is_some() {
            match seat::checked_rows(cfg, manifest)? {
                Ok(rows) => Some(rows),
                Err(refused) => {
                    out.refused(&refused);
                    None
                },
            }
        } else {
            rows(cfg, manifest, out)?
        };
        let Some(rows) = rows else {
            return Ok(None);
        };
        // The verb answers from the record, and says so where the rows now
        // compose the bound seat otherwise.
        if let Some(r) = &record {
            if seat::otherwise(cfg, manifest, r)? {
                out.line(Shown::line().said(Said::ROWS_COMPOSE_OTHERWISE));
            }
        }
        let root = std::path::absolute(&cfg.workspace.path)?;
        // The hook rows of the user place as the bind read them, and none
        // where no seat is bound.
        let hooks = match &record {
            Some(r) => user_hooks(&r.user_hooks()?, &root),
            None => Vec::new(),
        };
        let given = record
            .as_ref()
            .map(seat::Recorded::values)
            .unwrap_or_default();
        // A produced value is kept as `put` wrote it into the user settings,
        // so a whole write lays it again rather than taking it away.
        let held = writer(cfg)?.held(Reachable::UserSettings)?;
        let produced: BTreeMap<String, SurfaceValue> = rows
            .keys()
            .iter()
            .filter(|(_, r)| r.value() == Some(&SurfaceValue::Produced))
            .filter_map(|(id, r)| {
                let at = value_at(&held, &path(r)?)?;
                Some((id.clone(), value_of(r.form(), at)?))
            })
            .collect();
        let laid = match layout(&guard(cfg), &rows, &given, &produced) {
            Ok(l) => record.is_some().then_some(l),
            Err(refused) => {
                for line in refused {
                    out.line(line);
                }
                return Ok(None);
            },
        };
        Ok(Some(Self {
            rows,
            record,
            laid,
            hooks,
            root,
        }))
    }

    /// The whole set the seat gives `place`.
    pub(crate) fn owned(&self, place: Reachable) -> Owned {
        let user = place == Reachable::UserSettings;
        Owned {
            laid:  self
                .laid
                .as_ref()
                .map(|l| l.at(place).to_vec())
                .unwrap_or_default(),
            lists: self
                .record
                .as_ref()
                .filter(|_| user)
                .map(seat::Recorded::lists)
                .unwrap_or_default(),
            hooks: user.then(|| {
                Hooks {
                    given: self.hooks.clone(),
                    ours:  Ours::Under(self.root.clone()),
                }
            }),
            whole: true,
        }
    }
}

/// `homma surface write`.
pub fn write(cfg: &Config, manifest: &Path, out: &mut Printer) -> Result<Outcome> {
    let Some(given) = Given::read(cfg, manifest, out)? else {
        return Ok(Outcome::Exit(1));
    };
    let writer = writer(cfg)?;
    for place in [Reachable::UserSettings, Reachable::ProjectSettings] {
        writer
            .write(place, given.owned(place))
            .with_context(|| format!("writing {}", place.as_str()))?;
    }
    // The home's user settings are this clone's seat's now, and the record
    // says so for the other clones on the home.
    writer.set_home(
        given
            .record
            .as_ref()
            .map(|r| WrittenBy::of(given.root.display().to_string(), r)),
    )?;
    Ok(Outcome::Ok)
}

/// Whether the home's user settings were last written for another seat than
/// the one bound at `cfg`'s clone, which the clone's next verb says in one line.
/// A clone no start bound, a home no write named and a home that cannot be read
/// say nothing.
pub(crate) fn home_moved(cfg: &Config) -> Result<bool> {
    let Some(record) = seat::bound_record(&cfg.workspace.path)? else {
        return Ok(false);
    };
    let by = writer(cfg).ok().and_then(|w| w.home().ok().flatten());
    Ok(by.is_some_and(|by| !by.names(&record)))
}

/// The regen's registrations written into the project's local settings of
/// the clone `clone` through the place writer: every registration of homma's
/// wrappers taken away whose wrapper is gone or lies under a name of
/// `rewritten`, the `<repo>` sides this run wrote its wrappers under, and
/// `entries` added, each its event, its matcher where it names one and its
/// command; the registration of a wrapper this run did not write, still there,
/// and every other key, left as they were. The record of the place is read
/// where the clone has a common git directory, and left as it is.
pub(crate) fn register(
    clone: &AbsPath,
    denied: &homma_api::Denied,
    entries: &[(String, String, String)],
    rewritten: &[String],
) -> Result<()> {
    let git = git::common_dir(clone.as_path())
        .ok()
        .and_then(|g| std::path::absolute(g).ok())
        .and_then(|g| AbsPath::new(g).ok());
    let given = entries
        .iter()
        .map(|(event, matcher, command)| {
            let handler = serde_json::json!({ "type": "command", "command": command });
            let group = if matcher.is_empty() {
                serde_json::json!({ "hooks": [handler] })
            } else {
                serde_json::json!({ "matcher": matcher, "hooks": [handler] })
            };
            (event.clone(), group)
        })
        .collect();
    Place::project(clone, git.as_ref(), denied)?.write(Owned {
        laid:  Vec::new(),
        lists: Vec::new(),
        hooks: Some(Hooks {
            ours: Ours::Wrappers {
                dir:       clone.as_path().join(".claude/hooks"),
                rewritten: rewritten.to_vec(),
            },
            given,
        }),
        whole: false,
    })
}

/// The registrations the hook rows of the user place `rows` give, each its
/// event and its matcher group: the command made absolute under `root`, the
/// row's arguments quoted after it, and the host's own handler fields the row
/// gives.
fn user_hooks(rows: &[(String, AgentHook)], root: &Path) -> Vec<(String, serde_json::Value)> {
    rows.iter()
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
