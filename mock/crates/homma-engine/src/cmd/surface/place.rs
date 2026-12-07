//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The place writer: the one writer of each settings file homma writes.
//!
//! A run reads the file and refuses one that is not a JSON object by its path
//! and the line and column of the first fault, leaving it as it is; sets every
//! key the call owns and leaves every other key as it was; and writes only
//! where the result differs, by the replacing write of a root, so a second run
//! on the same set renames nothing.

use anyhow::{Context, Result, anyhow};
use homma_api::surface_keys::{PlaceWriter, Reachable};
use homma_api::{AbsPath, ContainedPath, Denied, Root};
use homma_org::surface_keys::{Laid, Put, SurfaceValue};
use serde_json::{Map, Value};

/// A settings file the generator reaches, under the root it is written in.
pub(crate) struct Place {
    root: Root,
    file: ContainedPath,
}

impl Place {
    /// The file `file` in `dir`.
    fn new(dir: &AbsPath, file: &str, denied: &Denied) -> Result<Self> {
        let root = Root::new(dir, denied.clone().permitting(dir))?;
        let file = root.contain(&dir.join(file))?;
        Ok(Self {
            root,
            file,
        })
    }

    /// The one write of the place: every key `set` owns set, every other key
    /// left as it was, and the file replaced only where it differs.
    pub(crate) fn write(&self, set: Owned) -> Result<()> {
        let file = self.file.as_path();
        let dir = self
            .file
            .as_abs()
            .parent()
            .ok_or_else(|| anyhow!("{} has no directory", self.file))?;
        if !dir.as_path().is_dir() {
            self.root.create_dir_all(&self.root.contain(&dir)?)?;
        }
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
        if new != old {
            let mut text = serde_json::to_string_pretty(&Value::Object(new))?;
            text.push('\n');
            self.root
                .write(&self.file, text)
                .with_context(|| format!("writing {}", self.file))?;
        }
        Ok(())
    }
}

/// What a call owns at a place.
pub(crate) struct Owned {
    /// The rows' keys, as the layout lays them at the place.
    pub(crate) laid:  Vec<Laid>,
    /// The guarded keys of the seat's lists, each set whole.
    pub(crate) lists: Vec<(Vec<String>, Value)>,
}

/// The writer of the two places the generator reaches.
pub(crate) struct Writer {
    user:    Place,
    project: Place,
}

impl Writer {
    /// The writer of `settings.json` under the host's config directory
    /// `config`, and of `.claude/settings.local.json` of the clone `clone`.
    pub(crate) fn new(config: &AbsPath, clone: &AbsPath, denied: &Denied) -> Result<Self> {
        Ok(Self {
            user:    Place::new(config, "settings.json", denied)?,
            project: Place::new(&clone.join(".claude"), "settings.local.json", denied)?,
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
        self.place(place).write(set)
    }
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

/// Take the key at `path` out of `map`, where it is there, and every object
/// above it that taking it left empty, so nothing of homma's write is left
/// behind; an object that was empty before is left as it was.
fn take_at(map: &mut Map<String, Value>, path: &[String]) {
    let Some((first, rest)) = path.split_first() else {
        return;
    };
    if rest.is_empty() {
        map.remove(first);
        return;
    }
    let Some(Value::Object(next)) = map.get_mut(first) else {
        return;
    };
    if next.is_empty() {
        return;
    }
    take_at(next, rest);
    if next.is_empty() {
        map.remove(first);
    }
}
