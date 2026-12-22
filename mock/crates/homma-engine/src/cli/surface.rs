//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface`.

use kolli::{One, Optional, Text, Value, command, flag, operand};

use crate::cli::shared::ToolVerb;
use crate::cli::values::{FilePath, Lines};

flag! {
    /// As text, or as JSON serialised from the same lines and nothing else.
    pub Format: Value<Lines> = "format", "How the lines are printed, `text` or `json`"
}

flag! {
    /// Where it is newer than the version homma's guarded list was taken at, say so once.
    pub Host: Value<Text> = "host", "The host's version, as the start hands it in"
}

flag! { pub Message: Value<FilePath> = "check", "The commit message to check" }

operand! { pub Key: Optional<Text> = "key", "the id of the one row to print" }
operand! { pub PutKey: One<Text> = "key", "the id of the produced row" }
operand! { pub KeyList: One<FilePath> = "list", "the list, a file of the content repository" }
operand! {
    /// The commit being made is read from the index it is made from.
    pub Range: Optional<Text> = "range",
    "two commits, `<rev>..<rev>`; none means the head and the commit being made"
}

command! {
    pub Guarded = "guarded",
    "Print the guarded list whole: the host version homma's list was taken at, then every entry, \
     homma's and those `[surface] guarded` adds" {
        flags: [],
        operands: [],
        sub: [],
    }
}

command! {
    pub Show = "show",
    "Print each row, or the row of one id, a line, with each place it lies in under it, its writer \
     and whether a probe saw it read there, and its miss rule" {
        flags: [],
        operands: [Key],
        sub: [],
    }
}

command! {
    pub ByHand = "by-hand",
    "Print every place of every row that a person writes, with the key and the value where it is not \
     text" {
        flags: [],
        operands: [],
        sub: [],
    }
}

command! {
    /// With no seat bound, read no row, write nothing and say so in one line.
    pub Write = "write",
    "Write the rows and the values the bound seat's classes give to both places the generator \
     reaches, the user settings first" {
        flags: [],
        operands: [],
        sub: [],
    }
}

command! {
    /// With no seat bound, compare no place with a seat and name only what the rows alone give: a
    /// row's key in the shared project file, the places no session reads and each by-hand miss.
    pub Check = "check",
    "Compare every row with every place it lies in and name each drift and each miss" {
        flags: [],
        operands: [],
        sub: [],
    }
}

command! {
    /// With no seat bound, read nothing, write nothing and say so in one line.
    pub Put = "put",
    "Write the value of a `produced` row of the bound seat, read as JSON of a value's type on \
     standard input, to both places the generator reaches" {
        flags: [],
        operands: [PutKey],
        sub: [],
    }
}

command! {
    /// One key a line, its levels joined by a dot. Name each key it holds that no row names and no
    /// guarded entry covers, then every row whose key it lacks, passing over a row marked `own`.
    pub Unlisted = "unlisted", "Read the vendor's published list of keys" {
        flags: [Host],
        operands: [KeyList],
        sub: [],
    }
}

command! {
    /// Every row whose value, places or miss rule differs; each line a seat's guarded lists add or
    /// take out, by the seat; each role row naming another seat or other classes; each user hook
    /// registration added or taken out; and last the words of `[surface] blessing`. With `--check`,
    /// refuse a commit message that does not carry that list and end on the words, and every such
    /// commit where none is configured.
    pub Changes = "changes",
    "List what changed between two commits, each read from its own files" {
        flags: [Message],
        operands: [Range],
        sub: [],
    }
}

command! {
    pub Surface = "surface",
    "The surface of a seat: the host's settings and variables a seat is given, each a row, and the \
     guarded keys no row may write" {
        flags: [Format],
        operands: [ToolVerb],
        sub: [Guarded, Show, ByHand, Write, Check, Put, Unlisted, Changes],
    }
}
