//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma forge`.

use kolli::{One, Text, command, operand};

use crate::cli::shared::ToolVerb;

operand! { pub Profile: One<Text> = "forge", "forge profile name from `homma.toml`" }
operand! { pub Slug: One<Text> = "slug", "`<owner>/<name>`" }

command! {
    pub Show = "show", "Fetch repo metadata from the configured forge" {
        flags: [],
        operands: [Profile, Slug],
        sub: [],
    }
}

command! {
    /// Exits 0 with `exists: true` when present, 0 with `exists: false` when absent. Network or auth
    /// failures exit non-zero.
    pub Exists = "exists", "Check whether a repo exists on the configured forge" {
        flags: [],
        operands: [Profile, Slug],
        sub: [],
    }
}

command! {
    pub Forge = "forge", "Forge operations: read repo metadata, check existence" {
        flags: [],
        operands: [ToolVerb],
        sub: [Show, Exists],
    }
}

/// What a `forge` verb does with its operands before it asks a forge anything.
pub enum ForgeOp {}

impl ForgeOp {
    /// Split a `<owner>/<name>` string into its parts.
    pub fn parse_slug(slug: &str) -> Result<(&str, &str), SlugError> {
        let mut parts = slug.splitn(2, '/');
        let owner = parts
            .next()
            .filter(|s| !s.is_empty())
            .ok_or(SlugError::Empty)?;
        let name = parts
            .next()
            .filter(|s| !s.is_empty())
            .ok_or(SlugError::Missing)?;
        if name.contains('/') {
            return Err(SlugError::TooManyParts);
        }
        Ok((owner, name))
    }
}

/// Parse error for a `<owner>/<name>` slug argument.
#[derive(Debug)]
pub enum SlugError {
    /// The slug was empty or started with `/`.
    Empty,
    /// The slug had no `/` separator.
    Missing,
    /// The slug had more than one `/`.
    TooManyParts,
}

impl std::fmt::Display for SlugError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Empty => write!(f, "slug is empty; expected `<owner>/<name>`"),
            Self::Missing => {
                write!(f, "slug missing `/`; expected `<owner>/<name>`")
            },
            Self::TooManyParts => {
                write!(f, "slug has too many `/`; expected `<owner>/<name>`")
            },
        }
    }
}

impl std::error::Error for SlugError {}
