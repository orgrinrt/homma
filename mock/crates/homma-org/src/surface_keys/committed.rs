//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The three things `changes` alone takes, since its list is carried into a
//! commit message: a line of a guarded list, a user hook registration, and the
//! words of `[surface] blessing`. Each is a type only the read of its
//! committed source builds, a list file, the hook rows of the user place in
//! the manifest's tracked layers and the configuration's blessing, each a file
//! under a contained root and never a text. None has a `Default`, a
//! `Deserialize` or a `From` of a text.

use std::collections::BTreeMap;
use std::path::Path;

use homma_api::{AgentTable, ContainedPath, HookPlace, Root, SurfaceConfig};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use super::{Guarded, GuardedList, Registration, registration_of};

/// Why a TOML file was not read: the file could not be opened, or its text does
/// not parse. The kind is the maker's, so a caller that answers the two
/// differently matches on it and never on the line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum TomlRefused {
    /// The file exists and cannot be read, by path and the kind of the failure.
    Unopened(String),
    /// The text does not parse, by path and, where the parser gives them, line
    /// and column.
    Unparsed(String),
}

impl From<TomlRefused> for String {
    fn from(refused: TomlRefused) -> Self {
        match refused {
            TomlRefused::Unopened(line) | TomlRefused::Unparsed(line) => line,
        }
    }
}

/// The TOML the file `file` holds, none where there is no such file, or its
/// refusal: by path where it does not read, and by path, line and column,
/// after `what`, where it does not parse, never by the parser's message.
pub(super) fn toml_at<T: DeserializeOwned>(
    file: &ContainedPath,
    what: &str,
) -> Result<Option<T>, TomlRefused> {
    let text = match std::fs::read_to_string(file.as_path()) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => {
            return Err(TomlRefused::Unopened(format!(
                "{file} does not read: {}",
                e.kind()
            )));
        },
    };
    toml::from_str(&text).map(Some).map_err(|fault| {
        TomlRefused::Unparsed(match crate::seats::fault_in(&text, &fault) {
            Some((line, column)) => format!("{what} {file}:{line}:{column} does not read"),
            None => format!("{what} {file} does not read"),
        })
    })
}

/// What a layer of the manifest holds that these reads take: the hook rows of
/// `[agent]` and `[surface]`; every other table is passed over.
#[derive(Deserialize)]
struct Layer {
    #[serde(default)]
    agent:   Option<AgentTable>,
    #[serde(default)]
    surface: Option<SurfaceConfig>,
}

/// The layers `layers`, in the order given, each one that exists read.
fn layers_at(layers: &[ContainedPath]) -> Result<Vec<Layer>, String> {
    let mut read = Vec::new();
    for file in layers {
        if let Some(layer) = toml_at::<Layer>(file, "the layer")? {
            read.push(layer);
        }
    }
    Ok(read)
}

/// A line of a guarded list: a guarded key's item, allowed or denied, as the
/// list writes it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct ListLine {
    key:    Vec<String>,
    denied: bool,
    item:   String,
}

impl ListLine {
    /// The lines of the list file `file`, read under `guarded`, every allowed
    /// item and then every denied one, or the list's refusal.
    pub fn read(file: &ContainedPath, guarded: &Guarded) -> Result<Vec<Self>, String> {
        let text = std::fs::read_to_string(file.as_path())
            .map_err(|e| format!("{file} does not read: {}", e.kind()))?;
        let list = GuardedList::read(&file.to_string(), &text, guarded)?;
        let line = |denied| {
            move |i: &super::ListItem| {
                Self {
                    key: i.key.clone(),
                    denied,
                    item: i.item.clone(),
                }
            }
        };
        Ok(list
            .allow()
            .iter()
            .map(line(false))
            .chain(list.deny().iter().map(line(true)))
            .collect())
    }

    /// The line of a permission the host holds, allowed or denied: the item
    /// at the key `permissions`, as a seat's calls give it.
    pub fn permission(denied: bool, item: &str) -> Self {
        Self {
            key: vec![super::guard::PERMISSIONS.to_string()],
            denied,
            item: item.to_string(),
        }
    }

    /// Whether the line lies at the key of the host's permissions or beneath it.
    pub fn is_permission(&self) -> bool {
        self.key
            .first()
            .is_some_and(|k| k == super::guard::PERMISSIONS)
    }

    /// The guarded key the item lies at.
    pub fn key(&self) -> &[String] {
        &self.key
    }

    /// Whether the line denies its item.
    pub const fn denied(&self) -> bool {
        self.denied
    }

    /// The item, as the list writes it.
    pub fn item(&self) -> &str {
        &self.item
    }
}

/// The guarded lists and the guard a commit's manifest `manifest` gives: its
/// `[surface] lists`, each a name and its file under the root, and homma's
/// guarded list with the entries its `[surface] guarded` adds, read as a
/// start reads them, from the manifest's own `[surface]`.
pub fn surface_of(manifest: &ContainedPath) -> Result<(BTreeMap<String, String>, Guarded), String> {
    let surface = toml_at::<Layer>(manifest, "the manifest")?
        .and_then(|l| l.surface)
        .unwrap_or_default();
    let guarded = Guarded::shipped().with_added(&surface.guarded);
    Ok((surface.lists, guarded))
}

/// The event a registration of the user settings is on and nothing else of it: what a line that
/// counts the registrations of an event carries, so no matcher and no command reaches it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct HookEvent(String);

impl HookEvent {
    /// The event `registration` is on.
    pub fn of(registration: &Registration) -> Self {
        Self(registration.event().to_string())
    }

    /// Each event the registrations `hooks` are on, in the order the events first appear, with
    /// how many registrations are on it.
    pub fn counted(hooks: &[super::Writable<super::route::UserHook>]) -> Vec<(Self, usize)> {
        let mut counted: Vec<(Self, usize)> = Vec::new();
        for hook in hooks {
            let event = Self::of(hook.registered().registration());
            match counted.iter_mut().find(|(e, _)| *e == event) {
                Some((_, n)) => *n += 1,
                None => counted.push((event, 1)),
            }
        }
        counted
    }

    /// Whether the event is spelled `word`, the word a settings file names an event by.
    pub fn is(&self, word: &str) -> bool {
        self.0 == word
    }

    /// The event as printed.
    pub(super) fn as_str(&self) -> &str {
        &self.0
    }
}

/// A registration of the user settings a hook row of the user place gives,
/// as `changes` lists it: its event, matcher and command, and the host's
/// handler fields the row carries onto it, each by its name and its value as
/// JSON spells it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct UserRegistration {
    registration: Registration,
    handler:      Vec<(String, String)>,
}

impl UserRegistration {
    /// The registrations the hook rows of the user place in the manifest's
    /// tracked layers `layers` give, the layers' rows appended in the order
    /// given, each command made absolute under the root `root`.
    pub fn read(root: &Root, layers: &[ContainedPath]) -> Result<Vec<Self>, String> {
        let base: &Path = root.as_abs().as_path();
        let mut hooks = homma_api::AgentHooks::default();
        for layer in layers_at(layers)? {
            if let Some(agent) = layer.agent {
                hooks.append(&agent.hooks);
            }
        }
        hooks
            .iter()
            .filter(|(_, row)| row.place() == HookPlace::User)
            .map(|(event, row)| {
                let handler = row
                    .handler()
                    .fields()
                    .iter()
                    .map(|(field, value)| {
                        serde_json::to_string(value)
                            .map(|v| (field.clone(), v))
                            .map_err(|_| format!("the handler field `{field}` does not spell"))
                    })
                    .collect::<Result<_, _>>()?;
                Ok(Self {
                    registration: registration_of(event, row, base),
                    handler,
                })
            })
            .collect()
    }

    /// The registration, by its event, matcher and command.
    pub const fn registration(&self) -> &Registration {
        &self.registration
    }

    /// The host's handler fields carried onto it, each by its name and its
    /// value as JSON spells it.
    pub fn handler(&self) -> &[(String, String)] {
        &self.handler
    }
}

/// The words a commit message changing what a seat is allowed ends on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Blessing(String);

impl Blessing {
    /// The words `[surface] blessing` sets in the manifest's tracked layers
    /// `layers`, a later layer's over an earlier's, none where no layer sets
    /// them.
    pub fn read(layers: &[ContainedPath]) -> Result<Option<Self>, String> {
        Ok(layers_at(layers)?
            .into_iter()
            .filter_map(|l| l.surface?.blessing)
            .next_back()
            .map(Self))
    }

    /// The words, one line each.
    pub fn lines(&self) -> impl Iterator<Item = &str> {
        self.0.lines().map(str::trim)
    }
}
