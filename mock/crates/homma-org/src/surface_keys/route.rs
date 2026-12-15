//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The routes by which a key reaches the place writer, each a type, and the
//! key the guard passed for one.
//!
//! The guard answers by route: a row's key passes where it lies under no
//! entry, a guarded list's key where it lies under a setting entry, and a user
//! hook registration and a wrapper's registration each lie under `hooks`. A
//! writable key carries its route as a type parameter, so a key of one route
//! is not handed where another's is taken. The routes are closed: no route of
//! another crate's can be added.

use super::guard::Answered;
use super::{KeyLevels, ListKey, Registered};

mod sealed {
    /// Closes the routes to this crate's five.
    pub trait Sealed {}
}

/// A route by which a key reaches the place writer, and what a key of it
/// holds.
pub trait Route: sealed::Sealed {
    /// What a key of the route holds: a row's key's levels, a guarded list's
    /// key's path, or a registration.
    type Key: Clone + std::fmt::Debug + PartialEq;
}

/// The route of a row's key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Row {}

/// The route of a guarded list's key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum List {}

/// The route of a permission line's side: `permissions.allow` or
/// `permissions.deny`, whose lines a seat is given by the calls of its classes
/// and by its guarded lists' allow lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Permission {}

/// The route of a registration a hook row of the user place gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum UserHook {}

/// The route of a registration of a wrapper the regen writes, into the local
/// file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Wrapper {}

impl sealed::Sealed for Row {}
impl sealed::Sealed for List {}
impl sealed::Sealed for Permission {}
impl sealed::Sealed for UserHook {}
impl sealed::Sealed for Wrapper {}

impl Route for Row {
    type Key = KeyLevels;
}

impl Route for List {
    type Key = ListKey;
}

impl Route for Permission {
    type Key = Side;
}

impl Route for UserHook {
    type Key = Registered;
}

/// Which side of the host's permission lines a key is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Side {
    /// `permissions.allow`.
    Allow,
    /// `permissions.deny`.
    Deny,
}

impl Side {
    /// The level of the settings file beneath `permissions` that names the side.
    pub const fn level(self) -> &'static str {
        match self {
            Self::Allow => "allow",
            Self::Deny => "deny",
        }
    }
}

impl Route for Wrapper {
    type Key = Registered;
}

/// A key the guard passed for its route `R`, which is the only key the place
/// writer takes. Its field is private and only this crate makes one; it has
/// no `Default`, no `Deserialize` and no `From` of anything.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Writable<R: Route> {
    key: R::Key,
}

impl<R: Route> Writable<R> {
    /// The key the guard passed, by the guard's answer, which only the guard
    /// makes.
    pub(super) const fn passed(key: R::Key, _answered: Answered) -> Self {
        Self {
            key,
        }
    }

    /// What the key holds.
    pub const fn key(&self) -> &R::Key {
        &self.key
    }
}

impl Writable<Row> {
    /// The key's levels.
    pub const fn levels(&self) -> &KeyLevels {
        &self.key
    }
}

impl Writable<List> {
    /// The key's path in the user settings.
    pub const fn path(&self) -> &ListKey {
        &self.key
    }
}

impl Writable<Permission> {
    /// The side of the permission lines the key is.
    pub const fn side(&self) -> Side {
        self.key
    }

    /// The key's path in the user settings: `permissions` and the side.
    pub fn path(&self) -> Vec<String> {
        vec![super::PERMISSIONS.to_string(), self.key.level().to_string()]
    }
}

impl Writable<UserHook> {
    /// The registration, and the matcher group it is written as.
    pub const fn registered(&self) -> &Registered {
        &self.key
    }
}

impl Writable<Wrapper> {
    /// The registration, and the matcher group it is written as.
    pub const fn registered(&self) -> &Registered {
        &self.key
    }
}
