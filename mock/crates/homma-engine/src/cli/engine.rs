//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma engine`: the engine a repository's manifest pins.

use kolli::{Optional, Text, command, operand};

use crate::cli::shared::ToolVerb;

operand! {
    pub PinRelease: Optional<Text> = "release",
    "the release's version, which for this engine is its tag"
}

command! {
    /// The release is the version a tag pin or a version pin is moved to, which for this engine is
    /// its tag. The pin is rewritten in its own key, and every whole row the release's annotated tag
    /// holds is written under `homma_built` in the same write of the manifest, every other byte kept
    /// and no layer written. The tag is fetched alone from the url the launcher told the engine its
    /// pin resolved against.
    ///
    /// It moves no lock and commits nothing: the launcher's next run writes the lock for the changed
    /// pin, and `homma pin update` does at once. It refuses a range, a branch and a revision pin, a
    /// pin held by a layer the untracked words name or by a tracked layer above the manifest, and a
    /// row of a target the release names held by such a layer.
    pub Pin = "pin",
    "Move the exact engine pin to a release and copy that release's rows into the manifest" {
        flags: [],
        operands: [PinRelease],
        sub: [],
    }
}

command! {
    /// The launcher answers every call whose first word is `pin` itself, before an engine runs, so
    /// the verb that moves the pin is `homma engine pin`.
    pub Engine = "engine",
    "The engine a repository's manifest pins: moving its exact pin to a release" {
        flags: [],
        operands: [ToolVerb],
        sub: [Pin],
    }
}
