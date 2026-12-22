//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma archive`.

use kolli::{One, Text, Value, command, flag, operand};

flag! {
    pub From: Value<Text> = "from",
    "Forge profile name. Defaults to the forge detected from the clone's origin"
}
flag! {
    pub Owner: Value<Text> = "owner",
    "Owner override. Defaults to the owner detected from the clone's origin"
}

operand! { pub Repo: One<Text> = "repo", "repo name from `homma.toml`" }

command! {
    /// Issues the forge's archive API (read-only flag). Does not delete; the source repo stays
    /// visible as a frozen artefact. Run only after the destination is verified.
    pub Archive = "archive", "Archive a repo on its source forge after a successful migration" {
        flags: [From, Owner],
        operands: [Repo],
        sub: [],
    }
}
