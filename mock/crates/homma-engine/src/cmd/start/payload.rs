//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The payload a host hands a start on its input, read as one JSON object, and the source it
//! holds.

use std::io::Read;

use homma_api::StartConfig;

/// The source of a start: the word of the payload's field, none for a start by hand, for a start
/// whose input holds nothing, and where `[start] source_field` is unset and no field is read. A
/// line is what refuses the start.
///
/// # Errors
/// The input is no JSON object, lacks the field, holds it as no text, or holds a word
/// `[start] sources` does not list: one line naming the field or the word, never the payload.
pub(crate) fn source(
    start: &StartConfig,
    input: &mut impl Read,
    terminal: bool,
) -> Result<Option<String>, String> {
    let Some(field) = &start.source_field else {
        return Ok(None);
    };
    if terminal {
        return Ok(None);
    }
    let mut text = String::new();
    if input.read_to_string(&mut text).is_err() {
        return Err(format!(
            "the payload does not read, so the field `{field}` is not found"
        ));
    }
    if text.trim().is_empty() {
        return Ok(None);
    }
    let refused = || format!("the payload is not a JSON object holding the text field `{field}`");
    let Ok(serde_json::Value::Object(object)) = serde_json::from_str(&text) else {
        return Err(refused());
    };
    let Some(serde_json::Value::String(word)) = object.get(field) else {
        return Err(refused());
    };
    if start.sources.as_ref().is_some_and(|s| !s.contains(word)) {
        return Err(format!(
            "the source `{word}` is not one `[start] sources` lists"
        ));
    }
    Ok(Some(word.clone()))
}

/// Whether a start of `source` binds: a start by hand does, every source does where `[start]
/// binds` is unset, and otherwise the sources it lists.
pub(crate) fn binds(start: &StartConfig, source: Option<&str>) -> bool {
    match (source, &start.binds) {
        (Some(word), Some(binds)) => binds.iter().any(|b| b == word),
        _ => true,
    }
}
