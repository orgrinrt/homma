//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the manifest says, read as the launcher reads it: the pin by the key names alone and the
//! layer holding it, and every row of every layer with the layer that holds it, each layer's place
//! against the base and its file.

use std::path::Path;

use renki::Reference;
use renki_config::{Layer, Meta, Part, Stack, StackedBuilt, Walk, stacked};
use renki_manifest::Toml;

use crate::config::pin::KEYS;

/// Where a layer sits against the base, and which file it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Placement {
    /// Whether the layer is read over the base.
    pub above:     bool,
    /// Whether the untracked words name the layer.
    pub untracked: bool,
    /// The layer's file.
    pub file:      String,
}

/// Which of the two pin forms the verb moves a pin is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// An exact tag.
    Tag,
    /// An exact version.
    Version,
}

impl Kind {
    /// The key the form is written in.
    pub(super) const fn key(self) -> &'static str {
        match self {
            Kind::Tag => KEYS.tag,
            Kind::Version => KEYS.version,
        }
    }
}

/// The engine pin of the manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Pin {
    /// The manifest pins no engine.
    None,
    /// A form the verb does not move.
    Other {
        /// What it is called.
        form:  &'static str,
        /// What it holds.
        value: String,
    },
    /// A tag or a version pin.
    Exact {
        /// Which.
        kind:  Kind,
        /// What it holds.
        value: String,
        /// Where its key is held.
        at:    Placement,
    },
}

/// The slot of `stack` that holds the layer `part`.
fn slot_of(stack: &Stack<'_, Toml>, part: Part<'_>) -> Option<usize> {
    stack.layers().iter().position(|slot| {
        Option::<Layer<'_, Toml>>::from(*slot).is_some_and(|layer| layer.part() == part)
    })
}

/// Where the layer `layer` stands in `stack`.
fn placed(stack: &Stack<'_, Toml>, layer: &Layer<'_, Toml>) -> Placement {
    let here = slot_of(stack, layer.part());
    let base = slot_of(stack, Part::Base);
    Placement {
        above:     matches!((here, base), (Some(h), Some(b)) if h > b),
        untracked: Meta::<Toml>::names_untracked(layer.part(), stack.untracked()),
        file:      layer.label().to_owned(),
    }
}

/// The layer that holds `key`, where one does.
fn holder(stack: &Stack<'_, Toml>, key: &'static str) -> Option<Placement> {
    let Ok(found) = Result::from(stacked(stack, key)) else {
        return None;
    };
    let (layer, _) = Option::from(found)?;
    Some(placed(stack, layer))
}

/// The engine pin of the manifest whose base is `manifest`, read with every layer beside it.
pub(super) fn pin(manifest: &Path) -> Result<Pin, String> {
    renki::with_manifest(manifest, |stack| {
        let header = renki::Header::of_keys(&KEYS, &stack);
        let exact = |kind: Kind, value: String| {
            match holder(&stack, kind.key()) {
                Some(at) => {
                    Pin::Exact {
                        kind,
                        value,
                        at,
                    }
                },
                None => Pin::None,
            }
        };
        Ok(match header.pin {
            None => Pin::None,
            Some(Reference::Tag(value)) => exact(Kind::Tag, value),
            Some(Reference::Version(value)) => exact(Kind::Version, value),
            Some(Reference::Range(value)) => {
                Pin::Other {
                    form: "a range",
                    value,
                }
            },
            Some(Reference::Branch(value)) => {
                Pin::Other {
                    form: "a branch",
                    value,
                }
            },
            Some(Reference::Rev(value)) => {
                Pin::Other {
                    form: "a revision",
                    value,
                }
            },
            Some(_) => Pin::None,
        })
    })
}

/// A row of the manifest: its target, the commit it is of, and the layer that holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct HeldRow {
    /// The target.
    pub target: String,
    /// The commit the row is of.
    pub rev:    String,
    /// The layer that holds it.
    pub at:     Placement,
    /// Whether that layer is the base.
    pub base:   bool,
}

/// Every row of every layer of the manifest, lowest layer first, each with its layer, or the line
/// of the first row the launcher library refuses.
pub(super) fn rows(manifest: &Path) -> Result<Result<Vec<HeldRow>, String>, String> {
    renki::with_manifest(manifest, |stack| {
        let mut held = Vec::new();
        let mut walk = StackedBuilt::new(stack, KEYS.built);
        while let Some(step) = walk.step().map_or(None, Some) {
            match Result::from(step) {
                Ok((part, target, row)) => {
                    let Some(layer) = stack.layers().iter().find_map(|slot| {
                        Option::<Layer<'_, Toml>>::from(*slot).filter(|l| l.part() == part)
                    }) else {
                        continue;
                    };
                    held.push(HeldRow {
                        target: target.to_string(),
                        rev:    row.rev().to_string(),
                        at:     placed(&stack, &layer),
                        base:   part == Part::Base,
                    });
                },
                Err(bad @ renki_config::BadBuilt::Table(_)) => {
                    return Ok(Err(format!("{} {bad}", KEYS.built)));
                },
                Err(bad) => return Ok(Err(format!("{}.{bad}", KEYS.built))),
            }
        }
        Ok(Ok(held))
    })
}
