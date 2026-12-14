//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Which items of a corpus a session loads.
//!
//! One function admits an item of any corpus, a rule, a principle, a skill or a
//! mode, over the audience the item declares, its `roles` and its `where`, and
//! the session. The rule corpus, the skill corpus and the verb that lists what a
//! session loads each ask it, and none has a reader of its own.

use std::path::Path;

use homma_api::session::{Audience, RoleName, Session};

/// Whether `session` loads an item declaring `item`.
///
/// A session no start bound takes every role; an item naming no role is for
/// every role; an item naming no place is for both.
pub fn admits<A: Audience + ?Sized>(session: &Session, item: &A) -> bool {
    let role = match &session.role {
        None => true,
        Some(r) => item.roles().is_empty() || item.roles().contains(r),
    };
    role && item.place().is_none_or(|p| p == session.place)
}

/// The first role `item` names that is not among `known`, the ids of the role
/// rows there are.
pub fn unknown_role<'a, A: Audience + ?Sized>(item: &'a A, known: &[&str]) -> Option<&'a RoleName> {
    item.roles().iter().find(|r| !known.contains(&r.as_str()))
}

/// The refusal of an unknown role, naming the file, the role and the roles
/// there are.
pub fn unknown_role_text(path: &Path, role: &str, known: &[String]) -> String {
    let known: Vec<String> = known.iter().map(|k| format!("`{k}`")).collect();
    format!(
        "{}: `roles` names `{role}`, and no role row is `{role}`; the roles there are: {}",
        path.display(),
        if known.is_empty() { "none".to_string() } else { known.join(", ") }
    )
}
