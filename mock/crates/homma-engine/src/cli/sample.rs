//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma sample`, the verb the frame of a call taken up by the next is shown on.

use kolli::{Value, command, flag};

use crate::cli::values::AtLeastOne;

flag! { pub Lines: Value<AtLeastOne> = "lines", "How many numbered lines to print, one where not given" }

flag! {
    pub Choices: Value<AtLeastOne> = "choices",
    "How many choices to offer, each this command with `--lines` ten times its place among them"
}

command! {
    /// The first caller of the frame, kept so the frame is held by the engine a release builds. It
    /// reads `[more]` of the manifest and nothing else of it, and runs without one.
    unlisted pub Sample = "sample", "Numbered lines and choices, answered through the frame" {
        flags: [Lines, Choices],
        operands: [],
        sub: [],
    }
}
