//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma summarise`.

use kolli::{Needed, Optional, Text, command, flag, operand};

use crate::cli::values::FilePath;

flag! {
    pub Brief: Needed<Text> = "brief",
    "What the summary is for, in a line: what the reader wants out of the text"
}

operand! { pub File: Optional<FilePath> = "file", "the text to read; stdin where none is named" }

command! {
    /// Reads the file, or stdin, and prints a summary whose every line names the place it
    /// summarises. Off unless `enabled = true` under `[summary]` in the manifest; off, or with the
    /// call failing, the text is printed whole and the reason goes to stderr.
    pub Summarise = "summarise", "A large text read by one isolated call of a small model, and its summary" {
        flags: [Brief],
        operands: [File],
        sub: [],
    }
}
