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
        let file = std::path::Path::new(place.file());
        let file = file.strip_prefix(content.root()).unwrap_or(file);
        said.push_str(&format!(", at {}:{}", file.display(), place.line()));
    }
    said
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
