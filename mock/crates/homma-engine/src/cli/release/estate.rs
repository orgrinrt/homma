//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma release estate`.

use kolli::{Value, command, flag};

use crate::cli::values::FilePath;

flag! {
    alone pub Json: Value<FilePath> = "json",
    "Write the measurement as json to this path instead of printing it"
}

command! {
    pub Jumps = "jumps",
    "Only the packages whose published line skips a number; non-zero when any does" {
        flags: [],
        operands: [],
        sub: [],
    }
}

command! {
    pub Missing = "missing", "Only what is tagged and not published" {
        flags: [],
        operands: [],
        sub: [],
    }
}

command! {
    pub Estate = "estate",
    "Every package the workspace's repositories publish, against its tags and its registry" {
        flags: [Json],
        operands: [],
        sub: [Jumps, Missing],
    }
}
