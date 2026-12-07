//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The place writer: the one writer of each settings file homma writes.
//!
//! A run takes an exclusive lock beside the place's file, so two writers wait
//! and neither loses the other's keys; reads the file and refuses one that is
//! not a JSON object by its path and the line and column of the first fault,
//! leaving it as it is; sets every key the call owns and leaves every other key
//! as it was; and writes only where the result differs, by the replacing write
//! of a root, so a second run on the same set renames nothing.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context, Result, anyhow};
use homma_api::surface_keys::{PlaceWriter, Reachable};
use homma_api::{AbsPath, ContainedPath, Denied, Root};
use homma_org::surface_keys::{Laid, Put, SurfaceValue};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::files::Lock;

/// How long a writer waits for another to finish with the place.
const WAIT: Duration = Duration::from_secs(60);

/// The file of a record of the keys a place writer's last write set, in the
/// directory `homma` beside what it describes.
const RECORD: &str = "written.toml";

/// A settings file the generator reaches, under the root it is written in,
/// and the record of the keys homma's last write of it set.
struct Place {
    root:    Root,
    file:    ContainedPath,
    records: Root,
    record:  ContainedPath,
}

/// A record of a place: the keys homma's last write set there.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    keys: BTreeSet<Vec<String>>,
}

impl Place {
    /// The file `file` in `dir`, its record in `homma` under `beside`.
    fn new(dir: &AbsPath, file: &str, beside: &AbsPath, denied: &Denied) -> Result<Self> {
        let root = Root::new(dir, denied.clone().permitting(dir))?;
        let file = root.contain(&dir.join(file))?;
        let at = beside.join("homma");
        let records = Root::new(&at, denied.clone().permitting(&at))?;
        let record = records.contain(&at.join(RECORD))?;
        Ok(Self {
            root,
            file,
            records,
            record,
        })
    }

    /// The keys the record holds, none where there is no record.
    fn recorded(&self) -> Result<BTreeSet<Vec<String>>> {
        match std::fs::read_to_string(self.record.as_path()) {
            Ok(text) => {
                let written: Written = toml::from_str(&text)
                    .map_err(|_| anyhow!("the record {} does not read", self.record))?;
                Ok(written.keys)
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(BTreeSet::new()),
            Err(e) => Err(e).with_context(|| format!("reading {}", self.record)),
        }
    }

    /// Record `keys` as what the last write set.
    fn record(&self, keys: BTreeSet<Vec<String>>) -> Result<()> {
        let text = toml::to_string(&Written {
            keys,
        })?;
        self.records
            .write(&self.record, text)
            .with_context(|| format!("writing {}", self.record))
    }
}

/// The keys a set gives a place: every key it sets, a value or a list.
fn given(set: &Owned) -> BTreeSet<Vec<String>> {
    set.laid
        .iter()
        .filter(|l| matches!(l.put(), Put::Set(_)))
        .map(|l| l.path().to_vec())
        .chain(set.lists.iter().map(|(p, _)| p.clone()))
        .collect()
}

/// What a call owns at a place.
pub(crate) struct Owned {
    /// The rows' keys, as the layout lays them at the place.
    pub(crate) laid:  Vec<Laid>,
    /// The guarded keys of the seat's lists, each set whole.
    pub(crate) lists: Vec<(Vec<String>, Value)>,
    /// homma's hook registrations, at the user settings only.
    pub(crate) hooks: Option<Hooks>,
    /// Whether the call gives every key the rows give the place, as a write
    /// of the whole seat does, so a key the record holds that it does not
    /// give is taken away; a call that gives some, as `put` does, adds its
    /// keys to the record and takes nothing away.
    pub(crate) whole: bool,
}

/// The hook registrations of homma's at the user settings: a registration is
/// homma's where its command runs a path under `under`, the workspace root.
pub(crate) struct Hooks {
    /// The workspace root the commands of homma's rows run under.
    pub(crate) under: PathBuf,
    /// The registrations the rows give, each its event and its matcher group.
    pub(crate) given: Vec<(String, Value)>,
}

/// The writer of the two places the generator reaches.
pub(crate) struct Writer {
    user:    Place,
    project: Place,
}

impl Writer {
    /// The writer of `settings.json` under the host's config directory
    /// `config`, recorded there, and of `.claude/settings.local.json` of the
    /// clone `clone`, recorded under its common git directory `git`.
    pub(crate) fn new(
        config: &AbsPath,
        clone: &AbsPath,
        git: &AbsPath,
        denied: &Denied,
    ) -> Result<Self> {
        Ok(Self {
            user:    Place::new(config, "settings.json", config, denied)?,
            project: Place::new(&clone.join(".claude"), "settings.local.json", git, denied)?,
        })
    }

    /// The keys the record of `place` holds that `set` no longer gives and
    /// the file still holds: each is taken away by the next write, and is
    /// `stale` until then. Sorted.
    pub(crate) fn stale(&self, place: Reachable, set: &Owned) -> Result<Vec<Vec<String>>> {
        let at = self.place(place);
        let file = read(at.file.as_path())?;
        let given = given(set);
        Ok(at
            .recorded()?
            .into_iter()
            .filter(|k| !given.contains(k) && held_at(&file, k))
            .collect())
    }

    /// The object the file of `place` holds now, an empty one where there is
    /// no file, or its refusal by path, line and column.
    pub(crate) fn held(&self, place: Reachable) -> Result<Map<String, Value>> {
        read(self.place(place).file.as_path())
    }

    const fn place(&self, place: Reachable) -> &Place {
        match place {
            Reachable::UserSettings => &self.user,
            Reachable::ProjectSettings => &self.project,
        }
    }
}

impl PlaceWriter for Writer {
    type Error = anyhow::Error;
    type Set = Owned;

    fn write(&self, place: Reachable, set: Owned) -> Result<()> {
        let at = self.place(place);
        let file = at.file.as_path();
        let dir = at
            .file
            .as_abs()
            .parent()
            .ok_or_else(|| anyhow!("{} has no directory", at.file))?;
        if !dir.as_path().is_dir() {
            at.root.create_dir_all(&at.root.contain(&dir)?)?;
        }
        let mut lock = file.as_os_str().to_owned();
        lock.push(".homma-lock");
        let _held = Lock::take(PathBuf::from(lock), WAIT, "the place writer")?;
        let old = read(file)?;
        let mut new = old.clone();
        let recorded = at.recorded()?;
        let given = if set.whole {
            for gone in recorded.difference(&given(&set)) {
                take_at(&mut new, gone);
            }
            given(&set)
        } else {
            recorded.union(&given(&set)).cloned().collect()
        };
        for laid in &set.laid {
            match laid.put() {
                Put::Set(v) => set_at(&mut new, laid.path(), json(v)),
                Put::Take => take_at(&mut new, laid.path()),
            }
        }
        for (path, items) in &set.lists {
            set_at(&mut new, path, items.clone());
        }
        if let Some(hooks) = &set.hooks {
            sweep(&mut new, hooks);
        }
        if new != old {
            let mut text = serde_json::to_string_pretty(&Value::Object(new))?;
            text.push('\n');
            at.root
                .write(&at.file, text)
                .with_context(|| format!("writing {}", at.file))?;
        }
        if given != recorded {
            at.record(given)?;
        }
        Ok(())
    }
}

/// Whether `map` holds a key at `path`.
fn held_at(map: &Map<String, Value>, path: &[String]) -> bool {
    value_at(map, path).is_some()
}

/// The value `map` holds at `path`, where it holds one.
pub(super) fn value_at<'a>(map: &'a Map<String, Value>, path: &[String]) -> Option<&'a Value> {
    let (last, above) = path.split_last()?;
    let mut at = map;
    for level in above {
        let Some(Value::Object(next)) = at.get(level) else {
            return None;
        };
        at = next;
    }
    at.get(last)
}

/// The object a settings file holds, an empty one where there is no file, or
/// its refusal by path, line and column, never by the parser's message.
pub(super) fn read(file: &std::path::Path) -> Result<Map<String, Value>> {
    let text = match std::fs::read_to_string(file) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Map::new()),
        Err(e) => return Err(e).with_context(|| format!("reading {}", file.display())),
    };
    match serde_json::from_str::<Value>(&text) {
        Ok(Value::Object(m)) => Ok(m),
        Ok(_) => {
            Err(anyhow!(
                "{} holds no JSON object, and is left as it is",
                file.display()
            ))
        },
        Err(e) => {
            Err(anyhow!(
                "{}:{}:{} does not parse as JSON, and is left as it is",
                file.display(),
                e.line(),
                e.column()
            ))
        },
    }
}

/// A surface value as a settings file spells it: an item wrapped in an
/// object of its `item_field` where the row names one.
pub(super) fn json(v: &SurfaceValue) -> Value {
    match v {
        SurfaceValue::Text(t) => Value::String(t.clone()),
        SurfaceValue::Number(n) => Value::from(*n),
        SurfaceValue::Flag(b) => Value::Bool(*b),
        SurfaceValue::Items {
            items,
            item_field,
        } => {
            Value::Array(
                items
                    .iter()
                    .map(|i| {
                        match item_field {
                            Some(f) => serde_json::json!({ f: i }),
                            None => Value::String(i.clone()),
                        }
                    })
                    .collect(),
            )
        },
        SurfaceValue::Absent | SurfaceValue::Produced | SurfaceValue::Secret => Value::Null,
    }
}

/// Set `value` at `path` in `map`, making the objects on the way.
fn set_at(map: &mut Map<String, Value>, path: &[String], value: Value) {
    let Some((last, above)) = path.split_last() else {
        return;
    };
    let mut at = map;
    for level in above {
        let slot = at
            .entry(level.clone())
            .or_insert_with(|| Value::Object(Map::new()));
        if !slot.is_object() {
            *slot = Value::Object(Map::new());
        }
        let Value::Object(next) = slot else {
            return;
        };
        at = next;
    }
    at.insert(last.clone(), value);
}

/// Take the key at `path` out of `map`, where it is there.
fn take_at(map: &mut Map<String, Value>, path: &[String]) {
    let Some((last, above)) = path.split_last() else {
        return;
    };
    let mut at = map;
    for level in above {
        let Some(Value::Object(next)) = at.get_mut(level) else {
            return;
        };
        at = next;
    }
    at.remove(last);
}

/// Whether `command` runs a path under `under`: its first word does.
pub(super) fn is_homma_s(command: &str, under: &std::path::Path) -> bool {
    command
        .split_whitespace()
        .next()
        .is_some_and(|first| std::path::Path::new(first).starts_with(under))
}

/// Take every registration of homma's out of the hooks of `map`, dropping a
/// group and an event left empty by it, then add the registrations given.
fn sweep(map: &mut Map<String, Value>, hooks: &Hooks) {
    if let Some(Value::Object(events)) = map.get_mut("hooks") {
        for groups in events.values_mut() {
            let Value::Array(groups) = groups else {
                continue;
            };
            for group in groups.iter_mut() {
                if let Some(Value::Array(handlers)) = group.get_mut("hooks") {
                    handlers.retain(|h| {
                        !h.get("command")
                            .and_then(Value::as_str)
                            .is_some_and(|c| is_homma_s(c, &hooks.under))
                    });
                }
            }
            groups.retain(|g| {
                g.get("hooks")
                    .and_then(Value::as_array)
                    .is_none_or(|h| !h.is_empty())
            });
        }
        events.retain(|_, groups| groups.as_array().is_none_or(|g| !g.is_empty()));
    }
    for (event, group) in &hooks.given {
        let events = map
            .entry("hooks")
            .or_insert_with(|| Value::Object(Map::new()));
        if let Value::Object(events) = events {
            let groups = events
                .entry(event.clone())
                .or_insert_with(|| Value::Array(Vec::new()));
            if let Value::Array(groups) = groups {
                groups.push(group.clone());
            }
        }
    }
    if map
        .get("hooks")
        .and_then(Value::as_object)
        .is_some_and(Map::is_empty)
    {
        map.remove("hooks");
    }
}
