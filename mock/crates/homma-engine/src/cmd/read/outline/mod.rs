//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The outline of a long file of code: a line for each of its items, its lines and its declaration.
//!
//! A language whose files have one implements [`Outlined`] and is named in [`LANGUAGES`]. Nothing here
//! knows what parses a text.

use std::fmt;

mod rust;

/// The characters of a declaration that are printed.
const DECLARATION_CHARS: usize = 160;

/// Every language whose files have an outline.
const LANGUAGES: &[Language] = &[Language::of::<rust::Rust>()];

/// A language whose files have an outline, and what reads one.
pub trait Outlined {
    /// Its name, and the edition its texts are read by where it has them.
    const NAME: &'static str;
    /// What the names of its files end with, each opening with a dot.
    const ENDINGS: &'static [&'static str];

    /// The items of `text`, in the order they stand.
    ///
    /// # Errors
    /// The text does not read as the language whole, so an item could be missing.
    fn declared(text: &str) -> Result<Vec<Declared>, Unread>;
}

/// An item of a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declared {
    pub lines:       Lines,
    /// How many items it is inside.
    pub depth:       usize,
    /// What it is declared as, on one line, and nothing of its docs, attributes or body.
    pub declaration: String,
}

/// The lines an item stands on, counted from one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lines {
    pub first: usize,
    pub last:  usize,
}

/// As `--lines` takes them.
impl fmt::Display for Lines {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.first == self.last {
            write!(f, "{}", self.first)
        } else {
            write!(f, "{}-{}", self.first, self.last)
        }
    }
}

/// Why a text does not read as its language whole.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unread {
    /// It has an error, the first on this line.
    Error(usize),
    /// It nests deeper than the parser holds.
    TooDeep,
    /// It has a form the parser does not hold.
    NoForm,
    /// It is more than the parser takes.
    TooMuch,
}

/// A language of [`LANGUAGES`].
#[derive(Debug, Clone, Copy)]
pub struct Language {
    name:     &'static str,
    endings:  &'static [&'static str],
    declared: fn(&str) -> Result<Vec<Declared>, Unread>,
}

/// What an outline says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outline {
    pub text:  String,
    pub items: usize,
    /// The lines of its first item.
    pub first: Lines,
}

impl Language {
    const fn of<L: Outlined>() -> Self {
        Self {
            name:     L::NAME,
            endings:  L::ENDINGS,
            declared: L::declared,
        }
    }

    /// The language of a file of the name `name`.
    pub fn of_name(name: &str) -> Option<Self> {
        LANGUAGES
            .iter()
            .find(|language| language.endings.iter().any(|ending| name.ends_with(ending)))
            .copied()
    }

    /// The outline of `text`, which leaves out `least` bytes of it or more.
    ///
    /// # Errors
    /// Why there is none, in a line.
    pub fn outline(&self, text: &str, least: usize) -> Result<Outline, String> {
        let declared = (self.declared)(text).map_err(|why| {
            match why {
                Unread::Error(line) => format!("line {line} does not read as {}", self.name),
                Unread::TooDeep => "it nests deeper than the parser holds".to_string(),
                Unread::NoForm => "it has a form the parser does not hold".to_string(),
                Unread::TooMuch => "it is more than the parser takes".to_string(),
            }
        })?;
        let Some(first) = declared.first() else {
            return Err("it has no item".to_string());
        };
        let outline = Outline {
            text:  declared.iter().map(line_of).collect(),
            items: declared.len(),
            first: first.lines,
        };
        if outline.text.len().saturating_add(least) > text.len() {
            return Err("its outline would leave out too little of it".to_string());
        }
        Ok(outline)
    }
}

/// The line of an outline that `item` is, with its newline.
fn line_of(item: &Declared) -> String {
    let said = item.declaration.as_str();
    let (said, cut) = match said.char_indices().nth(DECLARATION_CHARS) {
        Some((at, _)) => (said[.. at].trim_end(), " ..."),
        None => (said, ""),
    };
    let indent = "  ".repeat(item.depth);
    format!("{} {indent}{said}{cut}\n", item.lines)
}
