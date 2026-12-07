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

use crate::cmd::aggregate::carries_the_mark;
use crate::files::Lock;

/// How long a writer waits for another to finish with the place.
const WAIT: Duration = Duration::from_secs(60);

/// The file of a record of the keys a place writer's last write set, in the
/// directory `homma` beside what it describes.
const RECORD: &str = "written.toml";

/// A settings file the generator reaches, under the root it is written in,
/// and the record of the keys homma's last write of it set, where there is a
/// directory for one.
pub(crate) struct Place {
    root:   Root,
    file:   ContainedPath,
    record: Option<(Root, ContainedPath)>,
}

/// A record of a place: the keys homma's last write set there.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    keys: BTreeSet<Vec<String>>,
    /// The clone and the seat of the last whole write, held by the home's
    /// record of the user settings only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    by:   Option<WrittenBy>,
}

/// The clone a whole write of the user settings ran in, by its directory,
/// and the seat it wrote: the seat's id, or the word `formed` with the role
/// whose classes formed it, since every formed seat is recorded by that word.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WrittenBy {
    pub(crate) clone: String,
    pub(crate) seat:  String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) role:  Option<String>,
}

impl WrittenBy {
    /// What the home's record names of a write for the seat `record` binds.
    pub(crate) fn of(clone: String, record: &crate::cmd::seat::Recorded) -> Self {
        let seat = record.seat().to_string();
        let role = (seat == crate::cmd::seat::FORMED).then(|| record.role.as_str().to_string());
        Self {
            clone,
            seat,
            role,
        }
    }

    /// Whether the write named the seat `record` binds, a formed seat by its
    /// role as well as by the word.
    pub(crate) fn names(&self, record: &crate::cmd::seat::Recorded) -> bool {
        *self == Self::of(self.clone.clone(), record)
    }
}

impl Place {
    /// The file `file` in `dir`, its record in `homma` under `beside` where
    /// there is one.
    fn new(dir: &AbsPath, file: &str, beside: Option<&AbsPath>, denied: &Denied) -> Result<Self> {
        let root = Root::new(dir, denied.clone().permitting(dir))?;
        let file = root.contain(&dir.join(file))?;
        let record = match beside {
            Some(beside) => {
                let at = beside.join("homma");
                let records = Root::new(&at, denied.clone().permitting(&at))?;
                let record = records.contain(&at.join(RECORD))?;
                Some((records, record))
            },
            None => None,
        };
        Ok(Self {
            root,
            file,
            record,
        })
    }

    /// The project's local settings of the clone `clone`, recorded under its
    /// common git directory `git` where it has one.
    pub(crate) fn project(clone: &AbsPath, git: Option<&AbsPath>, denied: &Denied) -> Result<Self> {
        Self::new(&clone.join(".claude"), "settings.local.json", git, denied)
    }

    /// The record, an empty one where there is none.
    fn written(&self) -> Result<Written> {
        let Some((_, record)) = &self.record else {
            return Ok(Written::default());
        };
        match std::fs::read_to_string(record.as_path()) {
            Ok(text) => {
                toml::from_str(&text).map_err(|_| anyhow!("the record {record} does not read"))
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Written::default()),
            Err(e) => Err(e).with_context(|| format!("reading {record}")),
        }
    }

    /// The keys the record holds, none where there is no record.
    fn recorded(&self) -> Result<BTreeSet<Vec<String>>> {
        Ok(self.written()?.keys)
    }

    /// Write `written` as the record, where it differs from the one held.
    fn rewrite(&self, written: &Written) -> Result<()> {
        if self.written()? == *written {
            return Ok(());
        }
        let Some((records, record)) = &self.record else {
            return Err(anyhow!(
                "{} has no directory to record its keys in",
                self.file
            ));
        };
        let text = toml::to_string(written)?;
        records
            .write(record, text)
            .with_context(|| format!("writing {record}"))
    }

    /// Record `keys` as what the last write set, keeping who wrote it.
    fn record(&self, keys: BTreeSet<Vec<String>>) -> Result<()> {
        let mut written = self.written()?;
        written.keys = keys;
        self.rewrite(&written)
    }

    /// The one write of the place: under its lock, every key `set` owns set,
    /// every key the record holds that a whole set no longer gives taken
    /// away, every other key left as it was, the file replaced only where it
    /// differs, and the record written only where it changed.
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
        let mut lock = file.as_os_str().to_owned();
        lock.push(".homma-lock");
        let _held = Lock::take(PathBuf::from(lock), WAIT, "the place writer")?;
        let old = read(file)?;
        let mut new = old.clone();
        let recorded = self.recorded()?;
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
        // The record first holds what it held and what this write sets, then
        // the file is replaced, then the record is narrowed to the new set: a
        // write cut anywhere between leaves no key it set unrecorded, and a key
        // recorded and not set is only taken away again by the next write.
        let widened: BTreeSet<Vec<String>> = recorded.union(&given).cloned().collect();
        if widened != recorded {
            self.record(widened.clone())?;
        }
        if new != old {
            let mut text = serde_json::to_string_pretty(&Value::Object(new))?;
            text.push('\n');
            self.root
                .write(&self.file, text)
                .with_context(|| format!("writing {}", self.file))?;
        }
        if given != widened {
            self.record(given)?;
        }
        Ok(())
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

/// homma's hook registrations at a place: each handler of homma's swept and
/// the registrations given added.
pub(crate) struct Hooks {
    /// Which handlers are homma's.
    pub(crate) ours:  Ours,
    /// The registrations given, each its event and its matcher group.
    pub(crate) given: Vec<(String, Value)>,
}

/// Which handlers of a place are homma's.
pub(crate) enum Ours {
    /// At the user settings: a handler whose command runs a path under the
    /// workspace root, as homma writes one for a hook row of the user place.
    Under(PathBuf),
    /// At the project's local settings: a handler whose command runs a file
    /// under `.claude/hooks/` named `<repo>--<rest>`, something on both
    /// sides, where that file, in `dir`, is absent, or carries the line homma
    /// writes into each of its wrappers and its `<repo>` is one this run
    /// wrote again, so a registration of a wrapper that is still there and
    /// that this run did not write keeps running.
    Wrappers {
        /// The directory of the wrappers.
        dir:       PathBuf,
        /// The `<repo>` side of every name this run wrote its wrappers under.
        rewritten: Vec<String>,
    },
}

impl Ours {
    /// Whether the handler running `command` is homma's to take away.
    pub(crate) fn claims(&self, command: &str) -> bool {
        match self {
            Ours::Under(under) => is_homma_s(command, under),
            Ours::Wrappers {
                dir,
                rewritten,
            } => {
                wrapper_named(command).is_some_and(|name| {
                    let Some((repo, rest)) = name.split_once("--") else {
                        return false;
                    };
                    if repo.is_empty() || rest.is_empty() {
                        return false;
                    }
                    let file = dir.join(name);
                    !file.exists()
                        || (carries_the_mark(&file) && rewritten.iter().any(|r| r == repo))
                })
            },
        }
    }
}

/// The file name `command` runs under `.claude/hooks/`, where it runs one.
fn wrapper_named(command: &str) -> Option<&str> {
    const DIR: &str = ".claude/hooks/";
    let at = command.find(DIR)? + DIR.len();
    let rest = &command[at ..];
    let end = rest
        .find(|c: char| c.is_whitespace() || c == '"' || c == '\'')
        .unwrap_or(rest.len());
    Some(&rest[.. end]).filter(|n| !n.is_empty() && !n.contains('/'))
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
            user:    Place::new(config, "settings.json", Some(config), denied)?,
            project: Place::project(clone, Some(git), denied)?,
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

    /// The clone and the seat the home's record names as the last whole
    /// write of the user settings, where it names one.
    pub(crate) fn home(&self) -> Result<Option<WrittenBy>> {
        Ok(self.user.written()?.by)
    }

    /// Name `by` in the home's record as the last whole write of the user
    /// settings, or name none.
    pub(crate) fn set_home(&self, by: Option<WrittenBy>) -> Result<()> {
        let mut written = self.user.written()?;
        written.by = by;
        self.user.rewrite(&written)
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
        self.place(place).write(set)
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

/// Whether `command` runs a path under `under`: its first word does.
fn is_homma_s(command: &str, under: &std::path::Path) -> bool {
    command
        .split_whitespace()
        .next()
        .is_some_and(|first| std::path::Path::new(first).starts_with(under))
}

/// Take every registration of homma's out of the hooks of `map`, dropping a
/// group and an event only where taking it left them empty, then add the
/// registrations given. A group or an event somebody wrote empty, or a group
/// with no handlers homma can read, is kept as it is.
fn sweep(map: &mut Map<String, Value>, hooks: &Hooks) {
    // An empty `hooks` somebody wrote is theirs, and stays.
    let written_empty = map
        .get("hooks")
        .and_then(Value::as_object)
        .is_some_and(Map::is_empty);
    if let Some(Value::Object(events)) = map.get_mut("hooks") {
        let mut emptied = Vec::new();
        for (event, groups) in events.iter_mut() {
            let Value::Array(groups) = groups else {
                continue;
            };
            let before = groups.len();
            groups.retain_mut(|group| {
                let Some(Value::Array(handlers)) = group.get_mut("hooks") else {
                    return true;
                };
                let had = handlers.len();
                handlers.retain(|h| {
                    !h.get("command")
                        .and_then(Value::as_str)
                        .is_some_and(|c| hooks.ours.claims(c))
                });
                !(had > 0 && handlers.is_empty())
            });
            if before > 0 && groups.is_empty() {
                emptied.push(event.clone());
            }
        }
        for event in &emptied {
            events.remove(event);
        }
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
    if !written_empty
        && map
            .get("hooks")
            .and_then(Value::as_object)
            .is_some_and(Map::is_empty)
    {
        map.remove("hooks");
    }
}
