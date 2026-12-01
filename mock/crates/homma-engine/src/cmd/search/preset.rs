//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a search is asked: its words, and the command's filters composed of a preset and the
//! filters given as flags.
//!
//! A preset's row and a flag's value are both handed to the command as flags of the text they are,
//! so what a field means and what is refused is the command's. What is homma's is which preset a
//! name takes, a TOML value as the text the row writes, and the composition by field.

use std::num::NonZeroUsize;

use anyhow::{Result, anyhow};
use homma_api::{Preset, SearchConfig};

use super::QUESTION_LIMIT;

/// The key of a preset that names the indexes it asks, the names `--in` takes.
pub const IN: &str = "in";

/// Fields of the command's narrowing, each a name and its values as text, in order.
pub type Fields = Vec<(String, Vec<String>)>;

/// What a search is asked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Asked {
    /// The question's words, joined; empty for a listing.
    pub words:  String,
    /// The preset taken, by name, where one was.
    pub preset: Option<String>,
    /// The fields applied, each a name and its values as text, in the order they compose.
    pub fields: Fields,
    /// The indexes asked, by name; every one where empty.
    pub only:   Vec<String>,
}

impl Asked {
    /// A question of `words` with no narrowing, over every index.
    #[cfg(test)]
    #[must_use]
    pub fn words(words: &str) -> Self {
        Self {
            words: words.to_string(),
            ..Self::default()
        }
    }

    /// The search a run asks: `words`, the preset named `preset` from `search`, the filters
    /// `flags` gives, each replacing the preset's field of its name or added where it sets none,
    /// and `only` in place of the preset's `in` where it names any.
    ///
    /// # Errors
    /// A name no preset carries, with the names there are; a preset value with no text; and no
    /// words with no preset or filter. What a field holds is the command's to refuse.
    pub fn compose(
        words: &[String],
        preset: Option<&str>,
        search: &SearchConfig,
        flags: Vec<(&str, Vec<String>)>,
        only: Vec<String>,
    ) -> Result<Self> {
        let (mut indexes, mut fields) = match preset {
            Some(name) => {
                let row = search.preset(name).ok_or_else(|| {
                    anyhow!(
                        "no preset is named `{name}`; the presets are: {}",
                        search.preset_names().join(", ")
                    )
                })?;
                row_of(name, &row)?
            },
            None => (Vec::new(), Vec::new()),
        };
        for (name, values) in flags {
            match fields.iter_mut().find(|(n, _)| n == name) {
                Some((_, held)) => *held = values,
                None => fields.push((name.to_string(), values)),
            }
        }
        if !only.is_empty() {
            indexes = only;
        }
        let words = words.join(" ");
        if words.trim().is_empty() && preset.is_none() && fields.is_empty() {
            return Err(anyhow!(
                "a search takes words, a preset or a filter; see `homma search --help`"
            ));
        }
        Ok(Self {
            words,
            preset: preset.map(str::to_string),
            fields,
            only: indexes,
        })
    }

    /// Whether it asks no words, and so lists what its filters keep: its words blank, decided
    /// before it asks, since its limit and the summarising pass hang on it.
    #[must_use]
    pub fn lists(&self) -> bool {
        self.words.trim().is_empty()
    }

    /// The most hits it gives: `given`, or ten for a question and `listing` for a listing.
    #[must_use]
    pub fn limit(&self, given: Option<usize>, listing: NonZeroUsize) -> usize {
        given.unwrap_or(if self.lists() { listing.get() } else { QUESTION_LIMIT })
    }

    /// The fields applied, each as the row handed to the command wrote it, `<field>=<values>`,
    /// a list joined by commas.
    #[must_use]
    pub fn filters(&self) -> Vec<String> {
        self.fields
            .iter()
            .map(|(name, values)| format!("{name}={}", values.join(",")))
            .collect()
    }
}

/// Check every preset `search` declares for each value's TOML kind, so a preset no run names is
/// refused too; its fields are the command's to refuse when a run takes it.
///
/// # Errors
/// The first declared preset refused, named, with why.
pub fn check_declared(search: &SearchConfig) -> Result<()> {
    for (name, row) in &search.presets {
        row_of(name, row)?;
    }
    Ok(())
}

/// The preset and the filters of a search as said in a sentence: the preset by name and the
/// filters after it, each in backticks; empty where it has neither.
#[must_use]
pub fn said(preset: Option<&str>, filters: &[String]) -> String {
    let filters = filters
        .iter()
        .map(|f| format!("`{f}`"))
        .collect::<Vec<_>>()
        .join(", ");
    match (preset, filters.is_empty()) {
        (Some(p), true) => format!("the preset `{p}`"),
        (Some(p), false) => format!("the preset `{p}` ({filters})"),
        (None, _) => filters,
    }
}

/// A preset's row as the indexes it asks and its fields as text, in the order of their keys.
///
/// # Errors
/// A value with no text, naming the preset, the field and the value.
fn row_of(name: &str, row: &Preset) -> Result<(Vec<String>, Fields)> {
    let mut indexes = Vec::new();
    let mut fields = Vec::new();
    for (key, value) in row.fields() {
        let texts = texts(value).ok_or_else(|| {
            anyhow!(
                "the preset `{name}` sets `{key}` to `{value}`, which has no text the filters \
                 read; write it as text, a list of text or a boolean"
            )
        })?;
        if key == IN {
            indexes = texts;
        } else {
            fields.push((key.clone(), texts));
        }
    }
    Ok((indexes, fields))
}

/// A TOML value as the text a row writes: text as itself, a boolean as `true` or `false`, a list
/// of text as its items; `None` for any other value.
fn texts(value: &toml::Value) -> Option<Vec<String>> {
    match value {
        toml::Value::String(s) => Some(vec![s.clone()]),
        toml::Value::Boolean(b) => Some(vec![b.to_string()]),
        toml::Value::Array(items) => {
            items
                .iter()
                .map(|i| i.as_str().map(str::to_string))
                .collect()
        },
        _ => None,
    }
}
