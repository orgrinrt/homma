//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The printer's line type. Every output of a surface verb and of `homma
//! seat` is a run of these, so what a line can hold is what its builders take:
//! a key's levels, a row's place, a row's id, a number, a flag, a count, the
//! fixed words, and the fixed sentences of homma's own source. None takes a
//! text value or an item of a list.

use std::fmt;

use homma_api::surface_keys::{Form, KeyPlace};
use serde::Serialize;

use super::names::{KeyLevels, RowId, RowPlace};
use super::value::SurfaceValue;

/// The fixed words a line may carry in place of a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Word {
    /// A value of text, never shown.
    Text,
    /// A list of items, never shown.
    Items,
    /// A secret, never held.
    Secret,
    /// A key taken out of every place.
    Absent,
    /// A value handed in by the program that works it out.
    Produced,
    /// A place holding another value than its row.
    Differs,
    /// A place lacking its row's key.
    Missing,
    /// A key homma set that no row gives any more.
    Stale,
}

impl Word {
    /// The word as printed.
    pub const fn as_str(self) -> &'static str {
        match self {
            Word::Text => "text",
            Word::Items => "items",
            Word::Secret => "secret",
            Word::Absent => "absent",
            Word::Produced => "produced",
            Word::Differs => "differs",
            Word::Missing => "missing",
            Word::Stale => "stale",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Part {
    Levels(KeyLevels),
    Place(RowPlace),
    Id(RowId),
    KeyPlace(KeyPlace),
    Form(Form),
    Number(i64),
    Flag(bool),
    Count(usize),
    Word(Word),
    Said(&'static str),
    /// Punctuation the next part follows with no space.
    Open(&'static str),
    /// Punctuation that follows the part before it with no space.
    Close(&'static str),
}

/// One printed line. Built from nothing that can hold a text value: it has no
/// `Default`, no `Deserialize` and no `From` of a text. It serialises as its
/// parts, which is what `--format json` prints.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Shown(Vec<Part>);

impl Shown {
    /// A line with nothing on it yet.
    pub const fn line() -> Self {
        Self(Vec::new())
    }

    /// The line with a key's levels after what it holds.
    #[must_use]
    pub fn levels(self, levels: &KeyLevels) -> Self {
        self.with(Part::Levels(levels.clone()))
    }

    /// The line with a row's place after what it holds.
    #[must_use]
    pub fn place(self, place: &RowPlace) -> Self {
        self.with(Part::Place(place.clone()))
    }

    /// The line with a row's id after what it holds.
    #[must_use]
    pub fn id(self, id: &RowId) -> Self {
        self.with(Part::Id(id.clone()))
    }

    /// The line with a place of the five after what it holds.
    #[must_use]
    pub fn key_place(self, place: KeyPlace) -> Self {
        self.with(Part::KeyPlace(place))
    }

    /// The line with a key's form after what it holds.
    #[must_use]
    pub fn form(self, form: Form) -> Self {
        self.with(Part::Form(form))
    }

    /// The line with a surface value after what it holds: a number or a flag
    /// as itself, and every other value by the word of its field, so no text
    /// and no item reaches the line.
    #[must_use]
    pub fn value(self, value: &SurfaceValue) -> Self {
        match value {
            SurfaceValue::Number(n) => self.number(*n),
            SurfaceValue::Flag(b) => self.flag(*b),
            SurfaceValue::Text(_) => self.word(Word::Text),
            SurfaceValue::Items {
                ..
            } => self.word(Word::Items),
            SurfaceValue::Absent => self.word(Word::Absent),
            SurfaceValue::Produced => self.word(Word::Produced),
            SurfaceValue::Secret => self.word(Word::Secret),
        }
    }

    /// The line with a number after what it holds.
    #[must_use]
    pub fn number(self, n: i64) -> Self {
        self.with(Part::Number(n))
    }

    /// The line with a flag after what it holds.
    #[must_use]
    pub fn flag(self, b: bool) -> Self {
        self.with(Part::Flag(b))
    }

    /// The line with a count after what it holds.
    #[must_use]
    pub fn count(self, n: usize) -> Self {
        self.with(Part::Count(n))
    }

    /// The line with a fixed word after what it holds.
    #[must_use]
    pub fn word(self, w: Word) -> Self {
        self.with(Part::Word(w))
    }

    /// The line with a fixed sentence of homma's own after what it holds.
    #[must_use]
    pub fn said(self, words: &'static str) -> Self {
        self.with(Part::Said(words))
    }

    /// The line with punctuation of homma's own that the next part follows
    /// with no space between.
    #[must_use]
    pub fn open(self, mark: &'static str) -> Self {
        self.with(Part::Open(mark))
    }

    /// The line with punctuation of homma's own put straight after what it
    /// holds.
    #[must_use]
    pub fn close(self, mark: &'static str) -> Self {
        self.with(Part::Close(mark))
    }

    fn with(mut self, part: Part) -> Self {
        self.0.push(part);
        self
    }
}

impl fmt::Display for Shown {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut glued = true;
        for part in &self.0 {
            if !glued && !matches!(part, Part::Close(_)) {
                f.write_str(" ")?;
            }
            glued = matches!(part, Part::Open(_));
            match part {
                Part::Levels(l) => write!(f, "{l}")?,
                Part::Place(p) => write!(f, "{p}")?,
                Part::Id(id) => write!(f, "{id}")?,
                Part::KeyPlace(p) => f.write_str(p.as_str())?,
                Part::Form(form) => f.write_str(form.as_str())?,
                Part::Number(n) => write!(f, "{n}")?,
                Part::Flag(b) => write!(f, "{b}")?,
                Part::Count(n) => write!(f, "{n}")?,
                Part::Word(w) => f.write_str(w.as_str())?,
                Part::Said(s) | Part::Open(s) | Part::Close(s) => f.write_str(s)?,
            }
        }
        Ok(())
    }
}
