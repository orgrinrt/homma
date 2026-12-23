//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! A TOML text read through `tomlfuse-parse`: parsed once into a node buffer
//! lent for the read, and handed as a document to what reads it.

use tomlfuse_parse::{Document, Holds, Node, Options, Scalar, Version, nodes_for, parse};

/// `text` parsed as TOML 1.0 and handed to `read`, or why it does not parse.
pub fn read<R>(text: &str, read: impl FnOnce(Document<'_, '_>) -> R) -> Result<R, String> {
    let mut nodes = vec![Node::EMPTY; nodes_for(text.len())];
    let doc = parse(
        text.as_bytes(),
        Options::new(Version::V1_0_0),
        nodes.as_mut_slice(),
        &mut (),
    )
    .map_err(|e| e.to_string())?;
    Ok(read(doc))
}

/// The string `value` holds, decoded, where it holds one.
pub fn string(value: &tomlfuse_parse::Entry<'_, '_>) -> Option<String> {
    match value.scalar() {
        Some(Scalar::String(s)) => Some(s.chars().collect()),
        _ => None,
    }
}

/// The strings `value` holds in order, decoded, where it holds an array of nothing else.
pub fn strings(value: &tomlfuse_parse::Entry<'_, '_>) -> Option<Vec<String>> {
    if value.holds() != Holds::Array {
        return None;
    }
    value.children().map(|c| string(&c)).collect()
}
