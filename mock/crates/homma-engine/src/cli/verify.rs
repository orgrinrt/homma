//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma verify`.

use kolli::{Switch, command, flag};

flag! {
    /// Off by default because it is one network round-trip per repo and the rest of the command is
    /// offline. It is the only check that catches a wrong `owner`, which is otherwise invisible
    /// until a forge operation 404s.
    pub Forge: Switch = "forge",
    "Also ask each forge whether the repo exists under the owner and name the manifest gives it"
}

command! {
    /// Parses, declares the forges its repos name, and resolves each forge's `token_env`. Exits
    /// non-zero with a per-finding diagnostic list when checks fail.
    pub Verify = "verify", "Sanity-check `homma.toml`" {
        flags: [Forge],
        operands: [],
        sub: [],
    }
}
