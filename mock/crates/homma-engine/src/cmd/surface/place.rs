//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The place writer: the one writer of each settings file homma writes.
//!
//! A run takes an exclusive lock on the place's directory, through a handle of
//! it, so two writers wait and neither loses the other's keys and no file of
//! homma's is left beside the place; a platform that gives no lock on a
//! directory has nothing written, and the refusal names it. It reads the file
//! and refuses one that is not a JSON object by its path
//! and the line and column of the first fault, leaving it as it is; sets every
//! key the call owns and leaves every other key as it was; and writes only
//! where the result differs, by the replacing write of a root, so a second run
//! on the same set renames nothing. A run takes one set, what a place is
//! given, which only `homma-org`'s reads build. Each place has its write record,
//! `homma-org`'s, which the run reads and writes: a write of the whole seat
//! takes away every key and registration the record holds that it no longer
//! gives, and a `put` adds what it set to what the record holds.

use std::collections::BTreeSet;

use anyhow::{Context, Result, anyhow};
use homma_api::surface_keys::{PlaceWriter, Reachable};
use homma_api::{AbsPath, ContainedPath, Denied, Root};
use homma_org::surface_keys::{
    KeyLevels,
    PlaceGiven,
    Put,
    ReachedPlace,
    SharedFile,
    SharedSweep,
    SurfaceValue,
    Update,
    WriteRecord,
    WrittenBy,
    register,
};
use serde_json::{Map, Value};

use self::shared::SharedPlace;
use crate::files::Lock;

mod shared;

/// The file of a write record, in the directory `homma` beside what it
/// describes.
const RECORD: &str = "written.toml";

/// How long a writer waits for another to finish with the place.
const WAIT: std::time::Duration = std::time::Duration::from_secs(60);

/// A settings file the writer writes, under the root it is written in, and
/// its write record under the root of the directory it lies in, where it has
/// one: the shared file has none, and the local file of a clone that is no git
/// repository has none for the regen, which leaves it as it is.
pub(crate) struct Place {
    root:   Root,
    file:   ContainedPath,
    record: Option<(Root, ContainedPath)>,
    /// The root of the git work tree the file lies in, where it lies in one: git is asked of the
    /// file before it is written.
    tree:   Option<AbsPath>,
}

impl Place {
    /// The file `file` in `dir`, its record in `homma` under `beside` where
    /// it has one.
    fn new(dir: &AbsPath, file: &str, beside: Option<&AbsPath>, denied: &Denied) -> Result<Self> {
        let root = Root::new(dir, denied.clone().permitting(dir))?;
        let file = root.contain(&dir.join(file))?;
        let record = match beside {
            Some(beside) => {
                let at = beside.join("homma");
                // The record's root is permitted by the directory it lies beside, as the place's
                // own is, since that directory may be the denied one itself. Permitting it reaches
                // only `homma/` under it, and only where `homma` is that directory and no link
                // leading elsewhere in it.
                //
                // The guard leaves a window it does not close: between its resolve of `homma` and
                // the root's own resolve, a `homma` swapped for a link would set the root at the
                // link's target. Only a process already writing in the config directory can swap
                // it. Stated here so the residue is visible rather than implied by its absence.
                let want = beside.resolved()?.join("homma");
                let got = at.resolved()?;
                if got != want {
                    return Err(anyhow!(
                        "the record's directory {at} resolves to {got}, and it must be {want}, the \
                         directory `homma` of {beside} itself"
                    ));
                }
                let records = Root::new(&at, denied.clone().permitting(beside))?;
                let record = records.contain(&at.join(RECORD))?;
                Some((records, record))
            },
            None => None,
        };
        Ok(Self {
            root,
            file,
            record,
            tree: None,
        })
    }

    /// The same, its file asked of git in the tree at `tree` before every write.
    fn in_tree(mut self, tree: &AbsPath) -> Self {
        self.tree = Some(tree.clone());
        self
    }

    /// Refuse where the tree's git does not ignore the file.
    fn asked(&self) -> Result<()> {
        let Some(tree) = &self.tree else {
            return Ok(());
        };
        let Ok(rel) = self.file.as_path().strip_prefix(tree.as_path()) else {
            return Ok(());
        };
        crate::cmd::ignored::require(tree.as_path(), &[&rel.to_string_lossy()])
    }

    /// The write record, an empty one where its file is not there.
    fn written(&self) -> Result<WriteRecord> {
        let Some((_, record)) = &self.record else {
            return Err(anyhow!("{} has no directory to record it in", self.file));
        };
        WriteRecord::read(record).map_err(|line| anyhow!("{line}"))
    }

    /// Write `record` as the write record, where it differs.
    fn rewrite(&self, record: &WriteRecord) -> Result<()> {
        let Some((records, at)) = &self.record else {
            return Err(anyhow!("{} has no directory to record it in", self.file));
        };
        if !at.as_path().parent().is_some_and(std::path::Path::is_dir) {
            records.create_dir_all(&records.contain(records.as_abs())?)?;
        }
        record.write(records, at).map_err(|line| anyhow!("{line}"))
    }

    /// The one write of the place: every key `set` owns set, every key and
    /// registration the record holds that a whole set no longer gives taken
    /// away, every other key left as it was, the file replaced only where it
    /// differs, and the record written only where it changed.
    pub(crate) fn write(&self, set: PlaceGiven) -> Result<()> {
        self.asked()?;
        let _held = self.lock()?;
        let old = read(self.file.as_path())?;
        let mut new = old.clone();
        // The regen's registrations are the clone's and homma's by the mark
        // of the file they name, so its run leaves the record as it is.
        let update = if set.records() { Some(self.written()?.update(&set)) } else { None };
        lay(&mut new, &set, update.as_ref());
        let Some(update) = update else {
            return self.replace(&old, new);
        };
        // The record first holds what it held and what this write sets, then
        // the file is replaced, then the record is narrowed to the new set: a
        // write cut anywhere between leaves nothing it set unrecorded, and what
        // is recorded and not set is only taken away again by the next write.
        self.rewrite(update.widened())?;
        self.replace(&old, new)?;
        self.rewrite(update.narrowed())
    }

    /// The exclusive lock on the place's directory, made where it is not
    /// there, held until the lock is dropped.
    fn lock(&self) -> Result<Lock> {
        let dir = self
            .file
            .as_abs()
            .parent()
            .ok_or_else(|| anyhow!("{} has no directory", self.file))?;
        Lock::on_dir(dir.as_path(), WAIT, "place writer", || {
            self.root.create_dir_all(&self.root.contain(&dir)?)?;
            Ok(())
        })
    }

    /// Replace the file by the replacing write of its root with `new`, where
    /// it differs from `old`.
    fn replace(&self, old: &Map<String, Value>, new: Map<String, Value>) -> Result<()> {
        if new == *old {
            return Ok(());
        }
        let mut text = serde_json::to_string_pretty(&Value::Object(new))?;
        text.push('\n');
        self.root
            .write(&self.file, text)
            .with_context(|| format!("writing {}", self.file))
    }
}

/// The writer of the two places the generator reaches, and of the shared
/// settings file of the clone for its sweep.
pub(crate) struct Writer {
    user:  Place,
    clone: ClonePlaces,
}

/// The settings files of a clone: its local file, a place the generator
/// reaches, and its shared file, which the writer only sweeps.
pub(crate) struct ClonePlaces {
    project: Place,
    shared:  SharedPlace,
}

impl ClonePlaces {
    /// The `.claude/settings.local.json` of the tree `clone`, recorded under
    /// the tree's own git directory `git` where it has one, and its shared
    /// `.claude/settings.json`, which has no record.
    pub(crate) fn new(clone: &AbsPath, git: Option<&AbsPath>, denied: &Denied) -> Result<Self> {
        let claude = clone.join(".claude");
        Ok(Self {
            project: Place::new(&claude, "settings.local.json", git, denied)?.in_tree(clone),
            shared:  SharedPlace::new(&claude, denied)?,
        })
    }

    /// The clone's `.claude/hooks/`, where the regen writes its wrappers,
    /// proven under the root of the clone's `.claude/`.
    pub(crate) fn hooks(&self) -> Result<ContainedPath> {
        let root = &self.project.root;
        root.contain(&root.as_abs().join("hooks"))
            .map_err(|e| anyhow!("{e}"))
    }

    /// The object the local file holds now, an empty one where there is no
    /// file, or its refusal by path, line and column.
    pub(crate) fn local(&self) -> Result<Map<String, Value>> {
        read(self.project.file.as_path())
    }

    /// The regen's runs of the writer: the local file given `local`, and the
    /// shared file `file` swept by `sweep` only where `sweeping`, each under
    /// the lock for itself alone. Both files are read first, so one that does
    /// not parse leaves both as they were, and the local file is written
    /// first, so a failure between the two leaves a registration twice rather
    /// than nowhere. Where it does not sweep the shared file is written by
    /// nothing, and each registration of homma's found in it is given back as
    /// a line naming it and the flag that takes it out.
    pub(crate) fn regen(
        &self,
        local: PlaceGiven,
        file: SharedFile,
        sweep: &SharedSweep,
        sweeping: bool,
    ) -> Result<Vec<String>> {
        read(self.project.file.as_path())?;
        let held = self.shared.held()?;
        self.project.write(local)?;
        if sweeping {
            self.shared.sweep(file, sweep)?;
            return Ok(Vec::new());
        }
        Ok(sweep
            .found(&held)
            .into_iter()
            .map(|(event, command)| {
                format!(
                    "{} holds a registration of the regen's own on {event}: {command}; `agent \
                     regen --sweep-shared` takes it out",
                    self.shared.name()
                )
            })
            .collect())
    }
}

impl Writer {
    /// The writer of `settings.json` under the host's config directory
    /// `config`, recorded there, and of the settings files of the tree
    /// `clone`, its local file recorded under the tree's own git directory `git`.
    pub(crate) fn new(
        config: &AbsPath,
        clone: &AbsPath,
        git: &AbsPath,
        denied: &Denied,
    ) -> Result<Self> {
        Ok(Self {
            user:  Place::new(config, "settings.json", Some(config), denied)?,
            clone: ClonePlaces::new(clone, Some(git), denied)?,
        })
    }

    /// The keys the record of `place` holds that `set` no longer gives and
    /// the file still holds, each with its levels as the record's read gives
    /// them: each is taken away by the next write, and is `stale` until then.
    pub(crate) fn stale(&self, place: Reachable, set: &PlaceGiven) -> Result<Vec<KeyLevels>> {
        let at = self.place(place);
        let file = read(at.file.as_path())?;
        Ok(at.written()?.stale(set, |k| value_at(&file, k).is_some()))
    }

    /// The registrations the record of the user settings holds.
    pub(crate) fn registered(&self) -> Result<WriteRecord> {
        self.user.written()
    }

    /// The clone and the seat the home's record names as the last whole
    /// write of the user settings, where it names one.
    pub(crate) fn home(&self) -> Result<Option<WrittenBy>> {
        Ok(self.user.written()?.by().cloned())
    }

    /// The object the file of `place` holds now, an empty one where there is
    /// no file, or its refusal by path, line and column.
    pub(crate) fn held(&self, place: Reachable) -> Result<Map<String, Value>> {
        read(self.place(place).file.as_path())
    }

    const fn place(&self, place: Reachable) -> &Place {
        match place {
            Reachable::UserSettings => &self.user,
            Reachable::ProjectSettings => &self.clone.project,
        }
    }
}

impl PlaceWriter for Writer {
    type Error = anyhow::Error;
    type Place = ReachedPlace;
    type Set = PlaceGiven;
    type Shared = SharedFile;
    type Sweep = SharedSweep;

    fn write(&self, place: ReachedPlace, set: PlaceGiven) -> Result<()> {
        self.place(place.reached()).write(set)
    }

    fn sweep(&self, file: SharedFile, sweep: SharedSweep) -> Result<()> {
        self.clone.shared.sweep(file, &sweep)
    }
}

/// The laying of `set` over `map` and nothing else: every key the record's `update` takes away
/// taken, every key `set` owns set, the registrations given merged in and the wrappers applied,
/// every other key left as it was. It reads no file, takes no lock and writes no record, so the
/// writer and a verb that only says what a set would give lay one way.
pub(crate) fn lay(map: &mut Map<String, Value>, set: &PlaceGiven, update: Option<&Update>) {
    for gone in update.into_iter().flat_map(Update::gone) {
        take_at(map, gone);
    }
    for laid in set.laid() {
        match laid.put() {
            Put::Set(v) => set_at(map, laid.path(), json(v)),
            Put::Take => take_at(map, laid.path()),
        }
    }
    for list in set.lists() {
        set_at(map, list.key().path().as_slice(), list.items().clone());
    }
    for side in set.permissions() {
        set_at(map, &side.key().path(), side.items().clone());
    }
    if let Some(given) = set.hooks() {
        let none = BTreeSet::new();
        register(map, update.map_or(&none, Update::taken), given);
    }
    if let Some(wrappers) = set.wrappers() {
        wrappers.apply(map);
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
pub(crate) fn read(file: &std::path::Path) -> Result<Map<String, Value>> {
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
