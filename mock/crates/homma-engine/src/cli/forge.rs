//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma forge`.

use kolli::{One, Text, command, operand};

use crate::cli::shared::ToolVerb;

operand! { pub Profile: One<Text> = "forge", "forge profile name from `homma.toml`" }
operand! { pub Slug: One<Text> = "slug", "`<owner>/<name>`" }

command! {
    pub Show = "show", "Fetch repo metadata from the configured forge" {
        flags: [],
        operands: [Profile, Slug],
        sub: [],
    }
}

command! {
    /// Exits 0 with `exists: true` when present, 0 with `exists: false` when absent. Network or auth
    /// failures exit non-zero.
    pub Exists = "exists", "Check whether a repo exists on the configured forge" {
        flags: [],
        operands: [Profile, Slug],
        sub: [],
    }
}

command! {
    pub Forge = "forge", "Forge operations: read repo metadata, check existence" {
        flags: [],
        operands: [ToolVerb],
        sub: [Show, Exists],
    }
}
