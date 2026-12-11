//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The five places a key of a seat lies in, as the two types of who writes
//! them, and the contract of the one writer of a place. No I/O.
//!
//! The generator reaches the user settings and the project's local settings;
//! a person writes the cloud environment's script, its dialog and the
//! account. The writer takes only a place of its own type, one that names a
//! [`Reachable`] place, so it is never handed a person's.

/// A place the generator reaches and writes.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Reachable {
    /// The seat's `settings.json` under the host's config directory.
    UserSettings,
    /// The `.claude/settings.local.json` of the clone a session opens in.
    ProjectSettings,
}

impl Reachable {
    /// Both, in the order a write takes them: the user settings first.
    pub const ALL: [Self; 2] = [Self::UserSettings, Self::ProjectSettings];

    /// The place's word.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::UserSettings => "user_settings",
            Self::ProjectSettings => "project_settings",
        }
    }
}

/// A place only a person writes.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum ByHand {
    /// The script field of the cloud environment.
    SetupEnv,
    /// The variables set in the cloud environment's dialog.
    EnvDialog,
    /// The account's settings on the vendor's site.
    Account,
}

impl ByHand {
    /// All three.
    pub const ALL: [Self; 3] = [Self::SetupEnv, Self::EnvDialog, Self::Account];

    /// The place's word.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SetupEnv => "setup_env",
            Self::EnvDialog => "env_dialog",
            Self::Account => "account",
        }
    }
}

/// Any of the five places, for what is read and printed of a row and never
/// written: where a probe saw a key read.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(untagged)]
pub enum KeyPlace {
    /// A place the generator reaches.
    Reachable(Reachable),
    /// A place a person writes.
    ByHand(ByHand),
}

impl KeyPlace {
    /// The place's word.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Reachable(r) => r.as_str(),
            Self::ByHand(b) => b.as_str(),
        }
    }
}

impl Reachable {
    /// The place a word names, or none.
    pub fn named(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.as_str() == word)
    }
}

impl ByHand {
    /// The place a word names, or none.
    pub fn named(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.as_str() == word)
    }
}

impl KeyPlace {
    /// The place of the five a word names, or none.
    pub fn named(word: &str) -> Option<Self> {
        Reachable::named(word)
            .map(Self::Reachable)
            .or_else(|| ByHand::named(word).map(Self::ByHand))
    }
}

/// What a key is: a key of a settings file, a variable of a session's
/// environment, or a setting of the account on the vendor's site.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Form {
    /// A key of a settings file.
    Setting,
    /// A variable of a session's environment.
    Variable,
    /// A setting of the account.
    Account,
}

impl Form {
    /// All three.
    pub const ALL: [Self; 3] = [Self::Setting, Self::Variable, Self::Account];

    /// The form's word.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Setting => "setting",
            Self::Variable => "variable",
            Self::Account => "account",
        }
    }

    /// The form a word names, or none.
    pub fn named(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.as_str() == word)
    }

    /// The places the generator reaches for a key of this form: both for a
    /// setting or a variable, none for an account setting.
    pub const fn reached(self) -> &'static [Reachable] {
        match self {
            Self::Setting | Self::Variable => &Reachable::ALL,
            Self::Account => &[],
        }
    }
}

/// What a session lacking a key of a place a person writes does: a stop,
/// carrying the place a person sets the key in, or a report.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Miss {
    /// The start stops, naming what to set and in which place.
    Stop(ByHand),
    /// The start reports it and goes on.
    Report,
}

/// The one writer of a settings file. It takes a place the generator reaches
/// and the set the call owns there, or the shared settings file a clone tracks
/// and what its sweep takes away, and nothing else of homma's writes one. The
/// place and the shared file are types of the implementor, so a crate that
/// builds them alone decides who can hand the writer one.
pub trait PlaceWriter {
    /// A place the generator reaches.
    type Place;
    /// The shared `.claude/settings.json` a clone tracks, written by hand. It
    /// is no place of a surface key: the writer takes it only for the sweep,
    /// which takes homma's registrations out of it and sets nothing there.
    type Shared;
    /// What the call owns at the place.
    type Set;
    /// What a sweep of the shared settings file takes away.
    type Sweep;
    /// Why the place was not written.
    type Error;

    /// Write `set` at `place`, leaving every key the call does not own as it
    /// was.
    fn write(&self, place: Self::Place, set: Self::Set) -> Result<(), Self::Error>;

    /// Sweep the shared settings file of what `sweep` takes away, setting
    /// nothing there and leaving every other key as it was.
    fn sweep(&self, file: Self::Shared, sweep: Self::Sweep) -> Result<(), Self::Error>;
}
