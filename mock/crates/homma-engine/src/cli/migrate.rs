//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma migrate`.

use kolli::{Needed, One, Switch, Text, Value, command, flag, operand};

flag! { pub To: Needed<Text> = "to", "Target forge profile name from `homma.toml`" }
flag! {
    pub ToOwner: Value<Text> = "to-owner",
    "Destination owner. Defaults to the owner detected from the clone's origin"
}
flag! {
    /// Drives the create-repo endpoint dispatch on Forgejo / Gitea; GitHub ignores this (the token's
    /// user is implied for `POST /user/repos`).
    pub ToOrg: Switch = "to-org", "Destination owner is an organisation (not a user account)"
}
flag! {
    pub Source: Value<Text> = "source",
    "Source forge override. Defaults to the forge detected from the clone's origin"
}
flag! {
    /// Emits the migration plan and exits 0.
    pub DryRun: Switch = "dry-run", "Plan only; do not create the destination or push"
}

operand! { pub Repo: One<Text> = "repo", "the repository's directory name under the workspace root" }

command! {
    /// Reads source metadata, creates the destination repo (with description, visibility, and
    /// default branch replicated), mirror-clones the source, and pushes the mirror to the
    /// destination. Does not archive or delete the source; that is a deliberate second step via
    /// `homma archive`.
    ///
    /// The source forge is the one detected from the clone's origin remote unless `--source`
    /// overrides it. The source owner and repo name come from the detected owner and the repo's
    /// directory name respectively unless overridden.
    pub Migrate = "migrate", "Migrate a repo from one configured forge to another" {
        flags: [To, ToOwner, ToOrg, Source, DryRun],
        operands: [Repo],
        sub: [],
    }
}
