//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The contracts of composition: what a class gives, in families, and the one
//! answer a seat may give where its classes clash.
//!
//! Every crate that brings a family of gifts implements these, so the law that
//! adds the gifts of a seat's classes up is written once over them. A family is
//! keyed, a value at a key and at most one value a key for a seat, or a set,
//! items allowed and, where the family has a denying side, denied.
//!
//! **An answer exists for a keyed family only.** `Answer` is bounded on
//! [`Keyed`], so an answer of a set family does not compile, which is how no
//! answer can lift a deny.

use std::fmt::Debug;

/// One family of what a class gives.
pub trait Family {
    /// The family's name, as a refusal names it.
    const NAME: &'static str;
}

/// A family whose gifts are a value at a key, a seat getting at most one value
/// a key.
pub trait Keyed: Family {
    /// What a value is given at.
    type Key: Ord + Clone + Debug;
    /// What is given, compared as the family compares it.
    type Value: Eq + Clone + Debug;
}

/// A family whose gifts are items, allowed and, where the family has a denying
/// side, denied.
pub trait Union: Family {
    /// What is given.
    type Item: Ord + Clone + Debug;

    /// Whether a class may deny an item as well as allow one.
    const DENIES: bool;
}

/// The value a seat gives at a key where its classes clash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer<F: Keyed> {
    key:   F::Key,
    value: F::Value,
}

impl<F: Keyed> Answer<F> {
    /// The seat's answer of `value` at `key`.
    pub const fn new(key: F::Key, value: F::Value) -> Self {
        Self {
            key,
            value,
        }
    }

    /// The key the answer is given at.
    pub const fn key(&self) -> &F::Key {
        &self.key
    }

    /// The value it gives there.
    pub const fn value(&self) -> &F::Value {
        &self.value
    }
}
