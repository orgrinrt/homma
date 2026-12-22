//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma org`.

use kolli::{Needed, One, Switch, Text, Value, command, flag, operand};

use crate::cli::shared::ToolVerb;
use crate::cli::values::{FilePath, Kin};

flag! { pub OrgRole: Needed<Kin> = "role", "king, hand, expert, general or journeyman" }
flag! { pub Nickname: Value<Text> = "nickname", "The short name a human uses" }
flag! {
    pub FullName: Value<Text> = "full-name", "The full form, for when the short one is too familiar"
}
flag! {
    pub Domain: Value<Text> = "domain",
    "What it is good at. A default for routing, never a partition"
}
flag! {
    pub Staffed: Switch = "staffed",
    "Meant to have a workspace. Without this the entry is mapped"
}
flag! { pub GitName: Value<Text> = "git-name", "The name its commits are authored by" }
flag! { pub GitEmail: Value<Text> = "git-email", "The address its commits are authored by" }
flag! { pub Workspace: Value<Text> = "workspace", "Where its work happens" }

flag! {
    /// Defaults to the directory holding the configuration file, resolved to an absolute path. Not
    /// the current directory: where somebody happens to be standing is not a statement about which
    /// workspace is being operated on.
    pub Root: Value<FilePath> = "root", "The workspace root to stand it up in"
}

operand! {
    /// Becomes a directory name and a file name, so it carries only letters, digits, `-`, `_` and
    /// `.`, and never starts with a dot.
    pub Handle: One<Text> = "handle", "what everything else addresses the identity by"
}

command! {
    pub List = "list", "List every identity, with where each stands" {
        flags: [],
        operands: [],
        sub: [],
    }
}

command! {
    /// Written **mapped** by default: an entry records that a domain is taken before anybody is put
    /// on it. `--staffed`, with a workspace and a git identity, is what says somebody has been.
    pub Add = "add", "Add an identity to the registry" {
        flags: [OrgRole, Nickname, FullName, Domain, Staffed, GitName, GitEmail, Workspace],
        operands: [Handle],
        sub: [],
    }
}

command! {
    /// Idempotent: running it again against a workspace that already has them changes nothing and
    /// does not clear what is remembered.
    pub Up = "up", "Create an identity's workspace directories, memory link and definitions" {
        flags: [Root],
        operands: [Handle],
        sub: [],
    }
}

command! {
    /// Reads the identities from the workspace configuration. Standing one up creates its
    /// directories, links its memory where the agent harness looks for it, and generates the
    /// definitions it and its twin run under.
    pub Org = "org", "The registry: who exists, and standing them up" {
        flags: [],
        operands: [ToolVerb],
        sub: [List, Add, Up],
    }
}
