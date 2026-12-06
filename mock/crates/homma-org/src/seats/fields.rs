//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The check the registry does not make of a higher layer: a field of homma's
//! kinds declared again folds over homma's declaration, its type and whether it
//! is required replaced, and the registry does not refuse that.
//!
//! So homma folds its own layer alone and compares each of its fields with the
//! fold of every layer, and refuses a field that differs, naming the kind, the
//! field and the first layer whose fold changed it.

use mockspace_registry::{Field, Kinds, Layer, RegistryEnv};

use super::check::Refusal;
use super::content::{Content, KINDS, KINDS_LABEL};

/// The kinds homma's layer declares.
pub(crate) const HOMMA_KINDS: [&str; 3] = ["seat", "seat_class", "role"];

/// Every field of homma's kinds that a layer of `content` retyped or changed
/// the `required` of, one refusal each.
pub(crate) fn retyped(content: &Content) -> Vec<Refusal> {
    let own = [Layer {
        label: KINDS_LABEL,
        text:  KINDS,
    }];
    let (alone, _) = Kinds::from_layers(&own);
    let layers = content.declarations();
    let (folded, _) = Kinds::from_layers(&layers);
    let mut refused = Vec::new();
    for kind in HOMMA_KINDS {
        let Some(ours) = alone.get(kind) else {
            continue;
        };
        for field in &ours.fields {
            let theirs = folded.get(kind).and_then(|k| k.field(&field.name));
            if theirs.is_some_and(|f| same(f, field)) {
                continue;
            }
            refused.push(Refusal::new(format!(
                "the field `{}` of `{kind}` is {} in homma's layer, and {} makes it {}",
                field.name,
                spelled(Some(field)),
                changed_by(&layers, kind, field),
                spelled(theirs),
            )));
        }
    }
    refused
}

/// Whether a folded field keeps homma's type and `required`.
fn same(a: &Field, b: &Field) -> bool {
    a.ty == b.ty && a.required == b.required
}

/// A field's type and whether it is required, as a line spells it.
fn spelled(field: Option<&Field>) -> String {
    match field {
        None => "undeclared".to_string(),
        Some(f) => {
            format!(
                "`{}`, {}",
                f.ty,
                if f.required { "required" } else { "optional" }
            )
        },
    }
}

/// The label of the first layer above homma's whose fold changes `field`.
fn changed_by(layers: &[Layer<'_>], kind: &str, field: &Field) -> String {
    for upto in 2 ..= layers.len() {
        let (folded, _) = Kinds::from_layers(&layers[.. upto]);
        let kept = folded
            .get(kind)
            .and_then(|k| k.field(&field.name))
            .is_some_and(|f| same(f, field));
        if !kept {
            return format!("`{}`", layers[upto - 1].label);
        }
    }
    "a layer".to_string()
}
