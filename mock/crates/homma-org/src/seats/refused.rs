//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A refusal of the registry as homma prints it: by what was refused, the
//! row's kind and key, the field and the place, and never by a value it
//! carries as written, an expression, or a reader's message that can quote the
//! file.

use mockspace_registry::Refusal as Registry;

use super::content::Content;

/// The line homma prints for a refusal of the registry over `content`.
pub(crate) fn line(r: &Registry, content: &Content) -> String {
    let (kind, key, field) = named(r);
    let mut said = format!("the registry refuses a row, {}", r.kind());
    match (kind, key) {
        (Some(kind), Some(key)) => said.push_str(&format!(": `{kind}::{key}`")),
        (Some(kind), None) => said.push_str(&format!(": a row of `{kind}`")),
        _ => {},
    }
    if let Some(field) = field {
        said.push_str(&format!(", its field `{field}`"));
    }
    if let Some(place) = r.place() {
        let path = std::path::Path::new(place.file());
        let file = path.strip_prefix(content.root()).unwrap_or(path);
        let unread = matches!(r, Registry::Unreadable { .. });
        match unread
            .then(|| fault_at(&content.root().join(path)))
            .flatten()
        {
            Some((line, column)) => {
                said.push_str(&format!(", at {}:{line}:{column}", file.display()))
            },
            None => said.push_str(&format!(", at {}:{}", file.display(), place.line())),
        }
    }
    said
}

/// The line and column of the first fault of a row file that does not parse,
/// from the span the parser gives and never from its message, which can quote
/// the file.
fn fault_at(file: &std::path::Path) -> Option<(usize, usize)> {
    let text = std::fs::read_to_string(file).ok()?;
    let fault = toml::from_str::<toml::Table>(&text).err()?;
    fault_in(&text, &fault)
}

/// The line and column in `text` where the TOML reader's `fault` lies, from
/// the span it gives and never from its message, which can quote the text;
/// none where it gives no span.
pub fn fault_in(text: &str, fault: &toml::de::Error) -> Option<(usize, usize)> {
    let before = text.get(.. fault.span()?.start)?;
    let line = before.matches('\n').count() + 1;
    let column = before.chars().rev().take_while(|c| *c != '\n').count() + 1;
    Some((line, column))
}

/// The row's kind, its key and the field a refusal names, where it names them.
fn named(r: &Registry) -> (Option<&str>, Option<String>, Option<&str>) {
    match r {
        Registry::UndeclaredKind {
            kind,
            ..
        }
        | Registry::MissingId {
            kind,
            ..
        } => (Some(kind), None, None),
        Registry::MalformedKey {
            kind,
            key,
            ..
        } => (Some(kind), Some(key.clone()), None),
        Registry::UndeclaredField {
            kind,
            key,
            field,
            ..
        }
        | Registry::DuplicateField {
            kind,
            key,
            field,
            ..
        }
        | Registry::FoldedFieldWritten {
            kind,
            key,
            field,
            ..
        }
        | Registry::WrongType {
            kind,
            key,
            field,
            ..
        }
        | Registry::MissingField {
            kind,
            key,
            field,
            ..
        }
        | Registry::NotInSet {
            kind,
            key,
            field,
            ..
        }
        | Registry::OutOfBounds {
            kind,
            key,
            field,
            ..
        }
        | Registry::MalformedExpression {
            kind,
            key,
            field,
            ..
        }
        | Registry::AnswerOfWrongType {
            kind,
            key,
            field,
            ..
        }
        | Registry::UnresolvedExpression {
            kind,
            key,
            field,
            ..
        }
        | Registry::ExpressionCycle {
            kind,
            key,
            field,
            ..
        } => (Some(kind), Some(key.clone()), Some(field)),
        Registry::DuplicateId {
            id,
            ..
        }
        | Registry::IdIsABranch {
            id,
            ..
        }
        | Registry::UnfoldableId {
            id,
            ..
        } => (Some(id.kind()), Some(id.key().to_string()), None),
        _ => (None, None, None),
    }
}
