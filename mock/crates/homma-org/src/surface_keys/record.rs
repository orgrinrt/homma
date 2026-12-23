//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The write record of a place: the keys homma's last `write` set there and
//! those each `put` after it set, each by its levels, and the registrations of
//! the user settings they set, each by its event, its matcher and its command.
//! The home's record of the user settings also names the clone and the seat of
//! the last `write`. It is read from a file under a contained root and written
//! there; the engine's place writer calls it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use homma_api::surface_keys::Form;
use homma_api::{AgentHook, ContainedPath, Handler, HandlerValue, HookPlace, Root};
use serde::{Deserialize, Serialize};

use super::committed::{TomlRefused, toml_at};
use super::route::{Route, UserHook};
use super::{Guarded, KeyLevels, PlaceGiven, Word, Writable};

/// A registration of the user settings, by its event, its matcher where it
/// has one, and its command.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Registration {
    event:   String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    matcher: Option<String>,
    command: String,
}

impl Registration {
    /// The registration on `event` under `matcher` of `command`.
    pub(crate) const fn new(event: String, matcher: Option<String>, command: String) -> Self {
        Self {
            event,
            matcher,
            command,
        }
    }

    /// The event it is registered on.
    pub fn event(&self) -> &str {
        &self.event
    }

    /// The matcher, none where the registration carries none.
    pub fn matcher(&self) -> Option<&str> {
        self.matcher.as_deref()
    }

    /// The command.
    pub fn command(&self) -> &str {
        &self.command
    }

    /// Whether the hooks of the settings `map` register this: a handler of
    /// its command in a group of its event carrying its matcher, or none
    /// where it carries none.
    pub fn held_in(&self, map: &serde_json::Map<String, serde_json::Value>) -> bool {
        self.handlers_in(map).next().is_some()
    }

    /// Every handler the hooks of the settings `map` hold for this, whatever
    /// fields it holds beside the command.
    fn handlers_in<'a>(
        &'a self,
        map: &'a serde_json::Map<String, serde_json::Value>,
    ) -> impl Iterator<Item = &'a serde_json::Value> {
        use serde_json::Value;
        map.get("hooks")
            .and_then(|h| h.get(&self.event))
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter(|g| g.get("matcher").and_then(Value::as_str) == self.matcher.as_deref())
            .flat_map(|g| {
                g.get("hooks")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
            })
            .filter(|h| h.get("command").and_then(Value::as_str) == Some(self.command.as_str()))
    }
}

/// A registration a hook row gives, with the handler it is written as.
#[derive(Debug, Clone, PartialEq)]
pub struct Registered {
    registration: Registration,
    handler:      serde_json::Value,
}

impl Registered {
    /// `registration` with the host's own handler fields `fields`: its
    /// handler is its command and those fields.
    pub(crate) fn new(registration: Registration, fields: &Handler) -> Self {
        let mut handler = serde_json::Map::new();
        handler.insert("type".into(), "command".into());
        handler.insert("command".into(), registration.command.clone().into());
        for (field, value) in fields.fields() {
            handler.insert(field.clone(), match value {
                HandlerValue::Flag(b) => (*b).into(),
                HandlerValue::Number(n) => (*n).into(),
                HandlerValue::Text(t) => t.clone().into(),
            });
        }
        Self {
            registration,
            handler: handler.into(),
        }
    }

    /// The registration.
    pub const fn registration(&self) -> &Registration {
        &self.registration
    }

    /// The matcher group a settings file holds it in: the matcher where the
    /// row gives one, and the one handler.
    fn group(&self) -> serde_json::Value {
        let mut group = serde_json::Map::new();
        if let Some(m) = &self.registration.matcher {
            group.insert("matcher".into(), m.clone().into());
        }
        group.insert(
            "hooks".into(),
            serde_json::Value::Array(vec![self.handler.clone()]),
        );
        group.into()
    }
}

/// How the hooks of the settings `map` hold the registrations `given`
/// otherwise than they are given, each word once: `missing` where no handler
/// stands for one, and `differs` where a handler that does is none of those
/// given for it, in any of its fields, or one given for it is not there.
pub(crate) fn held_otherwise(
    map: &serde_json::Map<String, serde_json::Value>,
    given: &[&Registered],
) -> BTreeSet<Word> {
    given
        .iter()
        .filter_map(|g| {
            let held: Vec<_> = g.registration.handlers_in(map).collect();
            if held.is_empty() {
                return Some(Word::Missing);
            }
            // Two rows may give one registration with two handlers, each of which then stands.
            let given_for_it = |h: &serde_json::Value| {
                given
                    .iter()
                    .any(|o| o.registration == g.registration && o.handler == *h)
            };
            let stands = held.contains(&&g.handler) && held.into_iter().all(given_for_it);
            (!stands).then_some(Word::Differs)
        })
        .collect()
}

/// [`held_otherwise`] of the registrations the hook rows of the user place
/// `given` give, against the user settings `map`.
pub fn user_hooks_otherwise(
    map: &serde_json::Map<String, serde_json::Value>,
    given: &[Writable<UserHook>],
) -> BTreeSet<Word> {
    let given: Vec<&Registered> = given.iter().map(Writable::key).collect();
    held_otherwise(map, &given)
}

/// The registrations the hook rows of the user place `rows` give, each its
/// event, the matcher where the row gives one and none where it gives none,
/// and its handler: the command made absolute under the workspace root `root`
/// with the row's arguments quoted after it, and the host's own handler fields
/// the row gives.
///
/// Each lies under `hooks`, and the guard passes it as a writable key of the
/// route of a user hook registration.
pub fn user_registrations(rows: &[(String, AgentHook)], root: &Path) -> Vec<Writable<UserHook>> {
    rows.iter()
        .filter(|(_, row)| row.place() == HookPlace::User)
        .map(|(event, row)| {
            Guarded::pass_registration(Registered::new(
                registration_of(event, row, root),
                row.handler(),
            ))
        })
        .collect()
}

/// The registration the hook row `row` of the user place on `event` gives:
/// its event, the matcher where the row gives one and none where it gives
/// none, and its command made absolute under the workspace root `root` with
/// the row's arguments quoted after it.
pub(crate) fn registration_of(event: &str, row: &AgentHook, root: &Path) -> Registration {
    Registration {
        event:   event.to_string(),
        matcher: Some(row.matcher().to_string()).filter(|m| !m.is_empty()),
        command: row.command(root),
    }
}

/// The clone a write of the user settings ran in, by its directory, and the
/// seat it wrote: the seat's id, or the word for a formed seat with the role
/// whose classes formed it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WrittenBy {
    clone: String,
    seat:  String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    role:  Option<String>,
}

impl WrittenBy {
    /// The write of `seat`, formed by `role` where it names one, from the
    /// clone at `clone`.
    pub const fn new(clone: String, seat: String, role: Option<String>) -> Self {
        Self {
            clone,
            seat,
            role,
        }
    }

    /// Whether this names the same seat as `other`, whichever clone wrote it.
    pub fn same_seat(&self, other: &Self) -> bool {
        self.seat == other.seat && self.role == other.role
    }
}

/// A key a write record holds, by its levels: a setting's levels, or a
/// variable's one name, which lies under `env` in a settings file.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Held {
    /// A setting, by its levels.
    Setting(Vec<String>),
    /// A variable, by its one name.
    Variable(String),
}

impl Held {
    /// The key of `form` at `levels`, none for an account's setting, which
    /// no place the generator reaches holds, and for a variable of more than
    /// one level, which the read of a row refuses.
    pub(crate) fn of(form: Form, levels: &[String]) -> Option<Self> {
        match (form, levels) {
            (Form::Setting, _) => Some(Self::Setting(levels.to_vec())),
            (Form::Variable, [name]) => Some(Self::Variable(name.clone())),
            _ => None,
        }
    }

    /// Its path in a settings file: a setting at its levels, a variable
    /// under `env`.
    fn path(&self) -> Vec<String> {
        match self {
            Self::Setting(levels) => levels.clone(),
            Self::Variable(name) => vec!["env".to_string(), name.clone()],
        }
    }

    /// Its levels, as the record's read gives them.
    fn levels(&self) -> KeyLevels {
        match self {
            Self::Setting(levels) => KeyLevels::read(levels.clone()),
            Self::Variable(name) => KeyLevels::read(vec![name.clone()]),
        }
    }
}

/// The record of a place as its file holds it: the settings by their levels
/// and the variables by their one name, the registrations, and the last
/// write of the home.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    settings:      BTreeSet<Vec<String>>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    variables:     BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    registrations: BTreeSet<Registration>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    by:            Option<WrittenBy>,
}

/// The write record of a place, as read from its file. Only its read and the
/// update a run of the place writer works out from it make one: it has no
/// `Default`, no `Deserialize` and no `From` of anything.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteRecord {
    written: Written,
}

/// What one run of the place writer given a set does to the place's file and
/// its record, worked out from the record as the run read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Update {
    gone:     Vec<Vec<String>>,
    taken:    BTreeSet<Registration>,
    widened:  WriteRecord,
    narrowed: WriteRecord,
}

impl Update {
    /// The paths in the place's file the run takes away first: every key the
    /// record holds that a whole set no longer gives, and none for a `put`.
    pub fn gone(&self) -> &[Vec<String>] {
        &self.gone
    }

    /// The registrations the run takes away before it adds what it is
    /// given: every one the record holds for a whole set, and none for a
    /// `put`.
    pub const fn taken(&self) -> &BTreeSet<Registration> {
        &self.taken
    }

    /// The record written before the file is replaced: what it held and what
    /// the run sets, so a run cut anywhere after it leaves nothing it set
    /// unrecorded.
    pub const fn widened(&self) -> &WriteRecord {
        &self.widened
    }

    /// The record written once the file is replaced: what a whole set gives,
    /// or what the record held and what a `put` set.
    pub const fn narrowed(&self) -> &WriteRecord {
        &self.narrowed
    }
}

impl WriteRecord {
    /// The record the file `file` holds, an empty one where there is none, or
    /// its refusal by path, line and column, never by the reader's message,
    /// with the way on: the record of a form this build does not read is
    /// removed, and the next write records afresh.
    pub fn read(file: &ContainedPath) -> Result<Self, String> {
        match toml_at(file, "the record") {
            Ok(held) => {
                Ok(Self {
                    written: held.unwrap_or_default(),
                })
            },
            Err(TomlRefused::Unparsed(line)) => {
                Err(format!(
                    "{line}; removing it and writing again records afresh, and a key it held \
                     that no row gives now is then left in its place as the person's"
                ))
            },
            Err(refused) => Err(refused.into()),
        }
    }

    /// Write the record to `file` under `root`, by the root's replacing
    /// write, where it differs from what the file holds.
    pub fn write(&self, root: &Root, file: &ContainedPath) -> Result<(), String> {
        if Self::read(file).is_ok_and(|held| held == *self) {
            return Ok(());
        }
        let text = toml::to_string(&self.written).map_err(|e| format!("the record {file}: {e}"))?;
        root.write(file, text)
            .map_err(|e| format!("writing {file}: {}", e.kind()))
    }

    /// The keys the record holds, each by the levels its read gives: a
    /// setting's levels, a variable's one name.
    pub fn keys(&self) -> Vec<KeyLevels> {
        self.held().iter().map(Held::levels).collect()
    }

    /// The keys the record holds.
    fn held(&self) -> BTreeSet<Held> {
        self.written
            .settings
            .iter()
            .cloned()
            .map(Held::Setting)
            .chain(self.written.variables.iter().cloned().map(Held::Variable))
            .collect()
    }

    /// The registrations the record holds.
    pub const fn registrations(&self) -> &BTreeSet<Registration> {
        &self.written.registrations
    }

    /// The clone and the seat of the last write the home's record names.
    pub const fn by(&self) -> Option<&WrittenBy> {
        self.written.by.as_ref()
    }

    /// This record holding `keys` and `registrations` in place of its own,
    /// and naming `by` as the last write where it is given.
    fn holding(
        &self,
        keys: BTreeSet<Held>,
        registrations: BTreeSet<Registration>,
        by: Option<&WrittenBy>,
    ) -> Self {
        let mut settings = BTreeSet::new();
        let mut variables = BTreeSet::new();
        for key in keys {
            match key {
                Held::Setting(levels) => {
                    settings.insert(levels);
                },
                Held::Variable(name) => {
                    variables.insert(name);
                },
            }
        }
        Self {
            written: Written {
                settings,
                variables,
                registrations,
                by: by.or(self.written.by.as_ref()).cloned(),
            },
        }
    }

    /// What a run of the place writer given `set` does, from this record as
    /// the run read it: a whole set takes away every key and registration
    /// the record holds that it no longer gives and records what it gives; a
    /// `put` takes nothing away and records what it sets beside what the
    /// record held. The key of a produced row the set keeps is recorded where
    /// the record held it, a `put` having set it, and is neither recorded nor
    /// taken away where it did not. A whole write of the user settings names
    /// its clone and its seat in the home's record in the same run, under the
    /// same lock.
    pub fn update(&self, set: &PlaceGiven) -> Update {
        let held = self.held();
        let kept: BTreeSet<Held> = set.kept().intersection(&held).cloned().collect();
        let keys: BTreeSet<Held> = set.keys().union(&kept).cloned().collect();
        let registrations = set.hooks().map(registrations_of).unwrap_or_default();
        let widened = self.holding(
            held.union(&keys).cloned().collect(),
            self.registrations()
                .union(&registrations)
                .cloned()
                .collect(),
            set.by(),
        );
        if set.whole() {
            Update {
                gone: held.difference(&keys).map(Held::path).collect(),
                taken: self.registrations().clone(),
                widened,
                narrowed: self.holding(keys, registrations, set.by()),
            }
        } else {
            Update {
                gone: Vec::new(),
                taken: BTreeSet::new(),
                narrowed: widened.clone(),
                widened,
            }
        }
    }

    /// The keys this record holds that `set` no longer gives and that the
    /// place's file holds by `held`, each by the levels this record's read
    /// gives them: each is taken away by the next write, and is `stale` until
    /// then.
    pub fn stale(&self, set: &PlaceGiven, held: impl Fn(&[String]) -> bool) -> Vec<KeyLevels> {
        let given: BTreeSet<Held> = set.keys().union(&set.kept()).cloned().collect();
        self.held()
            .iter()
            .filter(|k| !given.contains(*k) && held(&k.path()))
            .map(Held::levels)
            .collect()
    }
}

/// The registrations `given` holds, by their registration.
fn registrations_of<R: Route<Key = Registered>>(given: &[Writable<R>]) -> BTreeSet<Registration> {
    given.iter().map(|g| g.key().registration.clone()).collect()
}

/// The handlers of the hooks of `map` whose registration `held` names taken
/// away, a group and an event dropped only where taking them left it empty,
/// then each of `given` added. A group or an event somebody wrote empty, and a
/// handler no registration of `held` or `given` names, is kept as it is.
pub fn register<R: Route<Key = Registered>>(
    map: &mut serde_json::Map<String, serde_json::Value>,
    held: &BTreeSet<Registration>,
    given: &[Writable<R>],
) {
    let given: Vec<&Registered> = given.iter().map(Writable::key).collect();
    let taken: BTreeSet<&Registration> = held
        .iter()
        .chain(given.iter().map(|g| &g.registration))
        .collect();
    take_then_add(
        map,
        |event, matcher, command| {
            taken.contains(&Registration {
                event:   event.to_string(),
                matcher: matcher.map(str::to_string),
                command: command.to_string(),
            })
        },
        &given,
    );
}

/// The handlers of the hooks of `map` that `taken` names by their event,
/// matcher and command taken away, a group and an event dropped only where
/// taking them left it empty, then each of `given` added. A group or an event
/// somebody wrote empty, and a handler `taken` does not name, is kept as it
/// is.
pub(crate) fn take_then_add(
    map: &mut serde_json::Map<String, serde_json::Value>,
    taken: impl Fn(&str, Option<&str>, &str) -> bool,
    given: &[&Registered],
) {
    use serde_json::Value;
    let written_empty = map
        .get("hooks")
        .and_then(Value::as_object)
        .is_some_and(serde_json::Map::is_empty);
    if let Some(Value::Object(events)) = map.get_mut("hooks") {
        let mut emptied = Vec::new();
        for (event, groups) in events.iter_mut() {
            let Value::Array(groups) = groups else {
                continue;
            };
            let before = groups.len();
            groups.retain_mut(|group| {
                let matcher = group
                    .get("matcher")
                    .and_then(Value::as_str)
                    .map(str::to_string);
                let Some(Value::Array(handlers)) = group.get_mut("hooks") else {
                    return true;
                };
                let had = handlers.len();
                handlers.retain(|h| {
                    let Some(command) = h.get("command").and_then(Value::as_str) else {
                        return true;
                    };
                    !taken(event, matcher.as_deref(), command)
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
    let mut by_event: BTreeMap<&str, Vec<Value>> = BTreeMap::new();
    for g in given {
        by_event
            .entry(g.registration.event.as_str())
            .or_default()
            .push(g.group());
    }
    for (event, groups) in by_event {
        let events = map
            .entry("hooks")
            .or_insert_with(|| Value::Object(serde_json::Map::new()));
        if let Value::Object(events) = events {
            let held = events
                .entry(event.to_string())
                .or_insert_with(|| Value::Array(Vec::new()));
            if let Value::Array(held) = held {
                held.extend(groups);
            }
        }
    }
    if !written_empty
        && map
            .get("hooks")
            .and_then(Value::as_object)
            .is_some_and(serde_json::Map::is_empty)
    {
        map.remove("hooks");
    }
}
