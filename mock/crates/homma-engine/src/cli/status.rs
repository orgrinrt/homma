//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma status`.

use kolli::{Switch, command, flag};

flag! {
    /// Human output only. The JSON document always carries every population in full, because a
    /// machine reading one with the healthy members dropped would be reading a lie about the
    /// population.
    pub Full: Switch = "full", "Print every population whole rather than only what is wrong"
}

command! {
    /// Covers every population homma can report offline: the manifest and its forges, the agent
    /// surfaces including whether each repo's git hooks are wired, the shared tool configs, and the
    /// working tree. By default it shows only what is not in the state it should be in, because that
    /// is what the question is usually asking.
    ///
    /// The narrower verbs stay the place to see one population entirely, healthy entries included.
    pub Status = "status", "What state the workspace is in" {
        flags: [Full],
        operands: [],
        sub: [],
    }
}
