//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Output helpers shared across command bodies.
//!
//! Every command produces a typed result struct that implements both
//! [`Serialize`] (for JSON mode) and a [`Display`]-style "render to a human
//! writer" method (for the default terminal mode). [`emit`] dispatches on
//! the chosen [`OutputFormat`] and writes one document to stdout.
//!
//! Errors are emitted on stderr by `main` regardless of format; the JSON
//! contract is "one success document per command, or none."

use std::io::Write;

use serde::Serialize;

use crate::cli::OutputFormat;

/// A command-result value that knows how to render itself in human form.
///
/// JSON form is provided automatically via the [`Serialize`] supertrait.
pub trait HumanRender {
    /// Write a human-readable representation to `out`. Implementors should
    /// not add a trailing newline; [`emit`] handles that.
    fn render_human(&self, out: &mut dyn Write) -> std::io::Result<()>;
}

/// `value` as its one JSON document, with the newline that ends it.
///
/// # Errors
/// It does not serialise.
pub fn document<T: Serialize>(value: &T) -> std::io::Result<String> {
    let mut text = serde_json::to_string_pretty(value).map_err(std::io::Error::other)?;
    text.push('\n');
    Ok(text)
}

/// `value` as a person reads it, and an empty line after it, which keeps shells from concatenating
/// prompts.
///
/// # Errors
/// What its rendering gives.
pub fn to_a_person<T: HumanRender>(value: &T) -> std::io::Result<String> {
    let mut text = Vec::new();
    value.render_human(&mut text)?;
    text.push(b'\n');
    String::from_utf8(text).map_err(std::io::Error::other)
}

/// Emit a command result to stdout in the chosen format.
pub fn emit<T: Serialize + HumanRender>(value: &T, format: OutputFormat) -> std::io::Result<()> {
    let text = match format {
        OutputFormat::Human => to_a_person(value)?,
        OutputFormat::Json => document(value)?,
    };
    std::io::stdout().lock().write_all(text.as_bytes())
}
