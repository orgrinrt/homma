//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma tools`.

use kolli::{Handed, One, Text, Value, command, flag, operand};

use crate::cli::shared::{
    ModeBodyMax,
    ModePrefix,
    Modes,
    NoEffort,
    PrinciplePrefix,
    PrincipleTitle,
    Principles,
};
use crate::cli::values::Lines;

flag! {
    pub Format: Value<Lines> = "format",
    "How the rows are printed: `text`, a table, or `json`, a list of objects"
}

operand! { pub ToolName: One<Text> = "name", "the tool" }
operand! { pub Words: Handed = "word", "its verb and the words it is given" }

command! {
    pub List = "list", "Every tool, its verbs, and the descriptors that cannot be used" {
        flags: [],
        operands: [],
        sub: [],
    }
}

command! {
    pub Check = "check",
    "Print the descriptors that cannot be used, and exit non-zero while there are any" {
        flags: [],
        operands: [],
        sub: [],
    }
}

command! {
    /// `--format json` prints the same as a list of objects.
    pub Rows = "rows",
    "The tool rows of the content repository: id, verb, reach, command, what each stands in for and \
     the lines a seat is given for it" {
        flags: [Format],
        operands: [],
        sub: [],
    }
}

command! {
    /// The rule's name and the command; then a `homma` command of a rule, a principle, a skill or a
    /// mode that a seat which loads it is not offered. Non-zero while there is any. The principles
    /// and the modes are read by the options `rules load` takes for them.
    pub Uncovered = "uncovered",
    "Every command a rule names that no tool row and no line of any seat covers: one line a command" {
        flags: [
            Principles, PrinciplePrefix, PrincipleTitle, Modes, ModePrefix, ModeBodyMax, NoEffort
        ],
        operands: [],
        sub: [],
    }
}

command! {
    pub Run = "run", "Run a tool by name, promoted or not, and whatever built-in holds the name" {
        flags: [],
        operands: [ToolName, Words],
        sub: [],
    }
}

command! {
    /// Each is a directory `tools/<name>/` with a `tool.toml`. `homma tools` lists them with their
    /// verbs and says which descriptors are broken; a tool with `promote = true` is also reached as
    /// `homma <name> <verb>`.
    pub Tools = "tools", "The content repository's own tools" {
        flags: [],
        operands: [],
        sub: [List, Check, Rows, Uncovered, Run],
    }
}
