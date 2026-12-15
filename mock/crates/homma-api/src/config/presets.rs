//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The search's presets: the manifest's `[search.presets]`, and the ones homma ships.
//!
//! A preset is held as the TOML values it was written as. Nothing here reads a field of one: the
//! search hands them to the index crate, whose fields and refusals they are.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::tables::SearchConfig;

/// One preset: its fields, each a key and the TOML value it was written as.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Preset(BTreeMap<String, toml::Value>);

impl Preset {
    /// The fields, by key, in the order of their keys.
    #[must_use]
    pub const fn fields(&self) -> &BTreeMap<String, toml::Value> {
        &self.0
    }
}

impl From<BTreeMap<String, toml::Value>> for Preset {
    fn from(fields: BTreeMap<String, toml::Value>) -> Self {
        Self(fields)
    }
}

/// The presets homma ships, as data.
const SHIPPED: &str = include_str!("presets.toml");

impl SearchConfig {
    /// The presets homma ships, read from the crate's own table.
    ///
    /// # Panics
    /// Never on a build whose table reads; the crate's tests read it.
    #[must_use]
    pub fn shipped() -> BTreeMap<String, Preset> {
        toml::from_str(SHIPPED).expect("the shipped presets are a table of presets")
    }

    /// The preset of `name`: the manifest's where it declares one, else the shipped one.
    #[must_use]
    pub fn preset(&self, name: &str) -> Option<Preset> {
        self.presets
            .get(name)
            .cloned()
            .or_else(|| Self::shipped().remove(name))
    }

    /// Every preset name there is, the manifest's and the shipped, each once, in order.
    #[must_use]
    pub fn preset_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.presets.keys().cloned().collect();
        names.extend(Self::shipped().into_keys());
        names.sort();
        names.dedup();
        names
    }
}

#[cfg(test)]
mod tests;
