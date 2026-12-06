//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The five places a key of a seat lies in, as the two types of who writes
//! them, and the contract of the one writer of a place. No I/O.
//!
//! The generator reaches the user settings and the project's local settings;
//! a person writes the cloud environment's script, its dialog and the
//! account. The writer takes only a [`Reachable`] place, so it is never handed
//! a person's.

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

/// The one writer of a settings file. It takes a place the generator reaches
/// and the set the call owns there, and nothing else of homma's writes one.
pub trait PlaceWriter {
    /// What the call owns at the place.
    type Set;
    /// Why the place was not written.
    type Error;

    /// Write `set` at `place`, leaving every key the call does not own as it
    /// was.
    fn write(&self, place: Reachable, set: Self::Set) -> Result<(), Self::Error>;
}
