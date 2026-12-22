//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma local`.

use kolli::{Needed, One, Switch, Text, command, flag, operand};

use crate::cli::shared::ToolVerb;

flag! { pub Work: Needed<Text> = "work", "The body of work this clone is for" }
flag! { pub Effective: Switch = "effective", "Print the merged document rather than the file's own text" }
flag! {
    pub Replace: Switch = "replace",
    "Move a file for another work, or a link, aside and install over it"
}

operand! { pub Stored: One<Text> = "name", "the stored name, which is the work it is for" }
operand! { pub Key: One<Text> = "key", "`instance.<key>`, `tools.<name>.<key>` or `session.role`" }
operand! { pub Setting: One<Text> = "value", "the string to write" }

command! {
    /// Refuses to overwrite one that exists.
    pub Init = "init", "Write the file with every key in it, and ignore it in `.gitignore`" {
        flags: [Work],
        operands: [],
        sub: [],
    }
}

command! {
    /// As written by default. With `--effective`, the document in force, the file merged over the
    /// stored config of its project; `--output json` is always that one.
    pub Show = "show", "Print the file. Exit 1 where there is none" {
        flags: [Effective],
        operands: [],
        sub: [],
    }
}

command! {
    /// The store is `.shared/local/` under the workspace root. A name is installed where the file's
    /// `instance.project` is that name, or its `instance.work` is, for a full copy.
    pub List = "list",
    "The stored configs by name, and which one is installed. Exit 1 where there is no store" {
        flags: [],
        operands: [],
        sub: [],
    }
}

command! {
    /// Writes a `homma.local.toml` of one line naming the project, which is read over the stored
    /// config with no copy and no link. A file already naming it is left alone. A full copy of the
    /// same work is migrated: what equals the store is dropped and the rest stays as overrides and
    /// additions. A file for another work, or a link, is refused unless `--replace` is given, which
    /// moves the old file aside to `homma.local.toml.replaced`.
    pub Install = "install", "Make this clone inherit a stored config" {
        flags: [Replace],
        operands: [Stored],
        sub: [],
    }
}

command! {
    /// Keeps every comment, and refuses a value that would leave the file unable to load.
    pub Set = "set", "Write one string at `instance.<key>`, `tools.<name>.<key>` or `session.role`" {
        flags: [],
        operands: [Key, Setting],
        sub: [],
    }
}

command! {
    /// Beside the manifest and never committed. `[instance]` is homma's, `[tools.<name>]` belongs to
    /// the workspace's own tools.
    pub Local = "local", "`homma.local.toml`: what this clone of the workspace is for" {
        flags: [],
        operands: [ToolVerb],
        sub: [Init, Show, List, Install, Set],
    }
}
