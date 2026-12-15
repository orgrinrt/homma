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
    /// Owed by a run whose process ended before it, as a start that kept the binding found it: no
    /// process of a later start's steps runs it, and only a start that binds runs it again.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) left:    bool,
}

/// The entries found directly in one root that no removal and no keep of the seat names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FoundRoot {
    /// The root as `[start] removal_roots` writes it.
    pub(crate) root:    String,
    /// The names of the entries found there, sorted.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) entries: Vec<String>,
    /// Why the root was not read, none where it was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) unread:  Option<String>,
}

/// The listing of what is found under the roots, run as a child of its own under `[start]
/// found_seconds` after the removals: its outcome, what its child said and the entries per root.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Found {
    /// What became of the listing: pending, running, passed or failed.
    pub(crate) outcome: Outcome,
    /// How long its child ran.
    #[serde(default)]
    pub(crate) seconds: f64,
    /// The lines its child wrote, the line of its limit among them where it ran past it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) lines:   Vec<String>,
    /// Per root, what was found there.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) roots:   Vec<FoundRoot>,
    /// Owed by a run whose process ended before it, as a start that kept the binding found it: no
    /// process of a later start's steps runs it, and only a start that binds lists again.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) left:    bool,
}

impl Found {
    /// A listing not yet run.
    pub(crate) const fn pending() -> Self {
        Self {
            outcome: Outcome::Pending,
            seconds: 0.0,
            lines:   Vec::new(),
            roots:   Vec::new(),
            left:    false,
        }
    }
}

/// The line the record holds where a start that binds lists nothing under its roots.
pub(crate) const UNLISTED: &str =
    "nothing under the roots is listed: `[start] found_seconds` is unset";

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
            left:    false,
        }
    }
}

impl Record {
    /// The first removal pending that no run that ended left, in the order of their ids.
    pub(crate) fn next_removal(&self) -> Option<&Removal> {
        self.removals
            .iter()
            .filter(|r| r.outcome == Outcome::Pending && !r.left)
            .min_by(|a, b| a.id.cmp(&b.id))
    }

    /// The removal that runs, the first marked running.
    pub(crate) fn running_removal(&self) -> Option<&Removal> {
        self.removals.iter().find(|r| r.outcome == Outcome::Running)
    }

    /// The removal a process of the steps was at, where removals are owed: the one running, else the
    /// first pending in the order of their ids.
    pub(crate) fn owed_removal(&self) -> Option<&Removal> {
        self.running_removal().or_else(|| {
            self.removals
                .iter()
                .filter(|r| r.outcome == Outcome::Pending)
                .min_by(|a, b| a.id.cmp(&b.id))
        })
    }

    /// The first removal that failed or that the run refused, in the order of their ids.
    pub(crate) fn failed_removal(&self) -> Option<&Removal> {
        self.removals
            .iter()
            .filter(|r| r.outcome == Outcome::Failed)
            .min_by(|a, b| a.id.cmp(&b.id))
    }

    /// Whether a removal or the listing of what is found is pending or running, which a process of
    /// the steps owes an end.
    pub(crate) fn removals_unfinished(&self) -> bool {
        let owed = |o: Outcome| matches!(o, Outcome::Pending | Outcome::Running);
        self.removals.iter().any(|r| owed(r.outcome))
            || self.found.as_ref().is_some_and(|f| owed(f.outcome))
    }

    /// Whether the listing of what is found waits for the process of the steps to run it: it is
    /// pending, and no run that ended left it.
    pub(crate) fn listing_pending(&self) -> bool {
        self.found
            .as_ref()
            .is_some_and(|f| f.outcome == Outcome::Pending && !f.left)
    }

    /// Every removal the record owes, and the listing of what is found where it is owed, marked
    /// left by a run that ended, and the removal that run was at, none where no removal is owed.
    pub(crate) fn removals_left_by_an_ended_run(&mut self) -> Option<String> {
        let owed = |o: Outcome| matches!(o, Outcome::Pending | Outcome::Running);
        if let Some(found) = self.found.as_mut().filter(|f| owed(f.outcome)) {
            found.left = true;
        }
        let at = self.owed_removal()?.id.clone();
        for removal in &mut self.removals {
            if owed(removal.outcome) {
                removal.left = true;
            }
        }
        Some(at)
    }

    /// The removal `id` changed by `change`, where the record names it.
    pub(crate) fn removal_mut(&mut self, id: &str) -> Option<&mut Removal> {
        self.removals.iter_mut().find(|r| r.id == id)
    }
}
