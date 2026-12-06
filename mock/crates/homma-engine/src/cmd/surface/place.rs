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

use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context, Result, anyhow};
use homma_api::surface_keys::{PlaceWriter, Reachable};
use homma_api::{AbsPath, ContainedPath, Denied, Root};
use homma_org::surface_keys::{Laid, Put, SurfaceValue};
use serde_json::{Map, Value};

use crate::files::Lock;

/// How long a writer waits for another to finish with the place.
const WAIT: Duration = Duration::from_secs(60);

/// A settings file the generator reaches, under the root it is written in.
struct Place {
    root: Root,
    file: ContainedPath,
}

impl Place {
    fn new(dir: &AbsPath, file: &str, denied: Denied) -> Result<Self> {
        let root = Root::new(dir, denied.permitting(dir))?;
        let file = root.contain(&dir.join(file))?;
        Ok(Self {
            root,
            file,
        })
    }
}

/// What a call owns at a place.
pub(crate) struct Owned {
    /// The rows' keys, as the layout lays them at the place.
    pub(crate) laid:  Vec<Laid>,
    /// The guarded keys of the seat's lists, each set whole.
    pub(crate) lists: Vec<(Vec<String>, Value)>,
    /// homma's hook registrations, at the user settings only.
    pub(crate) hooks: Option<Hooks>,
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
    /// `config` and of `.claude/settings.local.json` of the clone `clone`.
    pub(crate) fn new(config: &AbsPath, clone: &AbsPath, denied: &Denied) -> Result<Self> {
        Ok(Self {
            user:    Place::new(config, "settings.json", denied.clone())?,
            project: Place::new(
                &clone.join(".claude"),
                "settings.local.json",
                denied.clone(),
            )?,
        })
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
        if new == old {
            return Ok(());
        }
        let mut text = serde_json::to_string_pretty(&Value::Object(new))?;
        text.push('\n');
        at.root
            .write(&at.file, text)
            .with_context(|| format!("writing {}", at.file))
    }
}

/// The object a settings file holds, an empty one where there is no file, or
/// its refusal by path, line and column, never by the parser's message.
fn read(file: &std::path::Path) -> Result<Map<String, Value>> {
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
fn json(v: &SurfaceValue) -> Value {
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
fn is_homma_s(command: &str, under: &std::path::Path) -> bool {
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
