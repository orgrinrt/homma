//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a comparison answers of one config in one repo.

use super::tags::Severity;

/// What was found for one config in one repo.
///
/// Its fields are what a program asks. The line a person reads is written from
/// them and carries nothing they do not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigFinding {
    /// The config this is about, by the name it deploys as.
    pub file:      String,
    /// The ecosystem whose copy the repo takes, where it takes one.
    pub ecosystem: Option<String>,
    pub kind:      FindingKind,
}

/// What the finding says of its config.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FindingKind {
    /// It is there and is the canonical copy.
    Matches,
    /// It is there and is something else. Left alone, because the difference
    /// may be meant and this cannot tell.
    Differs,
    /// The repo wants it and does not have it.
    Missing(Severity),
    /// It was missing and now is not. Only [`super::ensure`] produces this.
    Placed,
    /// It was placed and could not be staged. Carries git's reason. Only the
    /// command that stages produces this.
    Unstaged(String),
    /// It is missing and where it belongs is not known, so a human places it.
    CannotInfer,
    /// The repo is in the wider set but not the tagged one, and has no copy.
    /// The variant that would fit has not been written, so a human writes it.
    /// Carries what does not fit.
    NoVariantFits(String),
    /// It is missing and placing it did not work.
    Failed(String),
    /// It is there and could not be read.
    Unread(String),
}

impl FindingKind {
    /// The word a program asks for it by.
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Matches => "matches",
            Self::Differs => "differs",
            Self::Missing(_) => "missing",
            Self::Placed => "placed",
            Self::Unstaged(_) => "unstaged",
            Self::CannotInfer => "cannot_infer",
            Self::NoVariantFits(_) => "no_variant_fits",
            Self::Failed(_) => "failed",
            Self::Unread(_) => "unread",
        }
    }

    /// How hard a rule the config is, where that is what the finding says.
    pub const fn severity(&self) -> Option<Severity> {
        match self {
            Self::Missing(s) => Some(*s),
            _ => None,
        }
    }
}

impl ConfigFinding {
    /// Whether this stops a commit.
    ///
    /// Only a missing required config. Everything else reports and lets the
    /// commit through, and each for its own reason.
    ///
    /// A difference does not, because blocking would mean the only way forward
    /// is to overwrite it, which makes this a worse version of doing that on
    /// purpose. An unplaceable template does not, because that is a fault in
    /// the shared directory rather than in the repo, and refusing a repo's
    /// commits over the workspace's own configuration punishes the wrong party.
    /// A near miss does not, because the variant that would fit has not been
    /// written and nobody in that repo can write it from there.
    pub fn blocks(&self) -> bool {
        self.kind == FindingKind::Missing(Severity::Required)
    }

    /// Whether this is something an operator has to act on.
    ///
    /// A difference is not one: a warning is not an error, and a tool that
    /// refuses to run over a workspace whose configs are fine is a tool
    /// somebody switches off.
    pub fn needs_a_human(&self) -> bool {
        matches!(
            self.kind,
            FindingKind::Unstaged(_)
                | FindingKind::CannotInfer
                | FindingKind::NoVariantFits(_)
                | FindingKind::Failed(_)
                | FindingKind::Unread(_)
        ) || self.blocks()
    }
}

impl std::fmt::Display for ConfigFinding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let n = &self.file;
        match &self.kind {
            FindingKind::Matches => write!(f, "{n} matches"),
            FindingKind::Differs => {
                write!(f, "{n} differs from the shared copy")?;
                if let Some(ecosystem) = &self.ecosystem {
                    write!(f, " for `{ecosystem}`")?;
                }
                write!(
                    f,
                    ", left as it is; where the difference is drift, put the shared copy back; \
                     where the copy carries something the shared one lacks, add a variant of it \
                     beside the shared ones, since putting it back would drop that"
                )
            },
            FindingKind::Missing(s) => write!(f, "{n} is missing, and is {s} here"),
            FindingKind::Placed => write!(f, "placed {n}"),
            FindingKind::Unstaged(why) => {
                write!(
                    f,
                    "placed {n} and could not stage it, so it is in no commit yet: {why}"
                )
            },
            FindingKind::CannotInfer => {
                write!(f, "{n} is not there and nothing says which repos want it")
            },
            FindingKind::NoVariantFits(why) => {
                write!(
                    f,
                    "{n} is not there and the shared copy does not fit: {why}"
                )
            },
            FindingKind::Failed(e) => write!(f, "could not place {n}: {e}"),
            FindingKind::Unread(e) => write!(f, "could not read {n}: {e}"),
        }
    }
}
