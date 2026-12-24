//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The registrations hook rows give: each by its event, its matcher and its
//! command, written with the row's handler fields onto one handler, laid into
//! the hooks of a settings file, and read back out of one to say how it holds
//! them. The write record holds the registrations a write set, and the read of
//! the wrappers gives the regen's.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use homma_api::{AgentHook, Handler, HandlerValue, HookPlace};
use serde::{Deserialize, Serialize};

use super::route::{Route, UserHook};
use super::{Guarded, Word, Writable};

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

/// The registrations `given` holds, by their registration.
pub(super) fn registrations_of<R: Route<Key = Registered>>(
    given: &[Writable<R>],
) -> BTreeSet<Registration> {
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
