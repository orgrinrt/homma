//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma docs`.

use kolli::{Text, Value, command, flag};

use crate::cli::shared::ToolVerb;

flag! { pub OnlyRepo: Value<Text> = "repo", "Single repo from `homma.toml`. Default: all" }

command! {
    /// Reports which of `README.md`, `docs/`, `mock/DESIGN.md.tmpl`, `mock/PRINCIPLES.md.tmpl`,
    /// `mock/WORKFLOW.md.tmpl`, and `CHANGELOG.md` each member repo currently ships.
    pub Status = "status", "Discover per-repo doc surfaces" {
        flags: [OnlyRepo],
        operands: [],
        sub: [],
    }
}

command! {
    /// Reports which documentation surfaces (`README.md`, `docs/`, design templates,
    /// `CHANGELOG.md`) each member repo currently has. Aggregating and rendering them is not built.
    pub Docs = "docs", "Workspace-level documentation discovery" {
        flags: [],
        operands: [ToolVerb],
        sub: [Status],
    }
}
