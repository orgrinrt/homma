//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the record holds of a start's removals: per removal its outcome as a step's, the time it
//! began, the seconds it took, its child's lines and each path's outcome; the removals a class
//! keeps, with the classes that keep them; and per root the entries found there that no removal and
//! no keep names.

use serde::{Deserialize, Serialize};

use super::record::{Outcome, Record};

/// What became of one path of a removal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum PathOutcome {
    /// It was taken away.
    Removed,
    /// It was not there: nothing to do.
    Absent,
    /// The run refused it, by a protection only the run knows.
    Refused,
    /// It could not be taken away.
    Failed,
}

/// One path of a removal and what became of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TakenPath {
    /// The path as the row wrote it.
    pub(crate) path:    String,
    /// What became of it.
    pub(crate) outcome: PathOutcome,
    /// Which protection refused it, or the kind of the error that failed it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) why:     Option<String>,
}

/// A removal the start names: its outcome, counted as a step's, and what its child said.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Removal {
    /// The removal row's id.
    pub(crate) id:      String,
    /// What became of it, as of a step: pending, running, passed or failed.
    pub(crate) outcome: Outcome,
    /// When its child began, none before it has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) began:   Option<String>,
    /// How long its child ran.
    #[serde(default)]
    pub(crate) seconds: f64,
    /// The lines its child wrote, the line of its limit among them where it ran past it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) lines:   Vec<String>,
    /// Each path's outcome, as its child wrote it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) paths:   Vec<TakenPath>,
}

impl Removal {
    /// The removal `id`, pending.
    pub(crate) fn pending(id: &str) -> Self {
        Self {
            id:      id.to_string(),
            outcome: Outcome::Pending,
            began:   None,
            seconds: 0.0,
            lines:   Vec::new(),
            paths:   Vec::new(),
        }
    }
}

impl Record {
    /// The first removal pending, in the order of their ids.
    pub(crate) fn next_removal(&self) -> Option<&Removal> {
        self.removals
            .iter()
            .filter(|r| r.outcome == Outcome::Pending)
            .min_by(|a, b| a.id.cmp(&b.id))
    }

    /// The removal `id` changed by `change`, where the record names it.
    pub(crate) fn removal_mut(&mut self, id: &str) -> Option<&mut Removal> {
        self.removals.iter_mut().find(|r| r.id == id)
    }
}
