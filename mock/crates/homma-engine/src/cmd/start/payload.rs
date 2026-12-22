//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The payload a host hands a start on its input, read as one JSON object, and the source it
//! holds.

use std::io::Read;

use homma_api::StartConfig;

/// What a start takes of its payload: the source and the session's id.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct Payload {
    /// The word of the payload's field `[start] source_field` names, none for a start by hand, for
    /// a start whose input holds nothing, and where the key is unset.
    pub(crate) source:  Option<String>,
    /// The text of the payload's field `[start] session_field` names, none where the key is unset,
    /// the payload lacks the field or holds it as no text, none of which refuses the start.
    pub(crate) session: Option<String>,
}

/// The payload of a start: its source and its session's id, read once from the input. A line is
/// what refuses the start.
///
/// # Errors
/// Where `[start] source_field` is set: the input is no JSON object, lacks the field, holds it as
/// no text, or holds a word `[start] sources` does not list: one line naming the field or the word,
/// never the payload.
pub(crate) fn read(
    start: &StartConfig,
    input: &mut impl Read,
    terminal: bool,
) -> Result<Payload, String> {
    if terminal || (start.source_field.is_none() && start.session_field.is_none()) {
        return Ok(Payload::default());
    }
    let mut text = String::new();
    if input.read_to_string(&mut text).is_err() {
        return match &start.source_field {
            Some(field) => {
                Err(format!(
                    "the payload does not read, so the field `{field}` is not found"
                ))
            },
            None => Ok(Payload::default()),
        };
    }
    if text.trim().is_empty() {
        return Ok(Payload::default());
    }
    let session = start
        .session_field
        .as_ref()
        .and_then(|field| text_at(&text, std::slice::from_ref(field)).ok());
    let Some(field) = &start.source_field else {
        return Ok(Payload {
            source: None,
            session,
        });
    };
    let word = text_at(&text, std::slice::from_ref(field))?;
    if start.sources.as_ref().is_some_and(|s| !s.contains(&word)) {
        return Err(format!(
            "the source `{word}` is not one `[start] sources` lists"
        ));
    }
    Ok(Payload {
        source: Some(word),
        session,
    })
}

/// The text a payload holds at the end of `levels`: each level but the last names an object of the
/// level before it, and the last names a text. The one reader of what a host hands a program, for
/// every field of it.
///
/// # Errors
/// The payload is no JSON object, a level is missing or no object, or the end is no text: one line
/// naming the levels joined by dots, never the payload.
pub(crate) fn text_at(payload: &str, levels: &[String]) -> Result<String, String> {
    let refused = || {
        format!(
            "the payload is not a JSON object holding the text field `{}`",
            levels.join(".")
        )
    };
    let Ok(mut at) = serde_json::from_str::<serde_json::Value>(payload) else {
        return Err(refused());
    };
    for level in levels {
        let serde_json::Value::Object(object) = at else {
            return Err(refused());
        };
        let Some(next) = object.get(level) else {
            return Err(refused());
        };
        at = next.clone();
    }
    match at {
        serde_json::Value::String(text) if !levels.is_empty() => Ok(text),
        _ => Err(refused()),
    }
}

/// Whether a start of `source` binds: a start by hand does, every source does where `[start]
/// binds` is unset, and otherwise the sources it lists.
pub(crate) fn binds(start: &StartConfig, source: Option<&str>) -> bool {
    match (source, &start.binds) {
        (Some(word), Some(binds)) => binds.iter().any(|b| b == word),
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::text_at;

    fn levels(names: &[&str]) -> Vec<String> {
        names.iter().map(|n| (*n).to_string()).collect()
    }

    // Mutation that fails it: the reader stopping at the first level, so the two-level field reads
    // the object at its first level and is refused.
    #[test]
    fn a_field_at_one_level_and_at_two_are_found_by_the_one_reader() {
        let payload = "{\"a\":\"one\",\"b\":{\"c\":\"two\"}}";
        assert_eq!(text_at(payload, &levels(&["a"])).as_deref(), Ok("one"));
        assert_eq!(text_at(payload, &levels(&["b", "c"])).as_deref(), Ok("two"));
    }

    // Mutation that fails it: the reader stopping at the first level, which reads the text at the
    // first level as the end and gives it back; or a line that holds the payload.
    #[test]
    fn a_level_that_is_no_object_is_refused_naming_the_field_and_never_the_payload() {
        let payload = "{\"b\":\"secret-text\"}";
        let line = text_at(payload, &levels(&["b", "c"])).unwrap_err();
        assert!(line.contains("`b.c`"), "{line}");
        assert!(!line.contains("secret-text"), "{line}");
    }

    #[test]
    fn a_payload_that_is_no_object_or_an_end_that_is_no_text_is_refused() {
        for payload in ["[1]", "not json", "{\"a\":3}", "{\"x\":\"y\"}"] {
            assert!(text_at(payload, &levels(&["a"])).is_err(), "{payload}");
        }
        assert!(text_at("{\"a\":\"t\"}", &[]).is_err());
    }
}
