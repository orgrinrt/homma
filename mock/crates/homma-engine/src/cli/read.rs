//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma read`.

use kolli::{One, Switch, Value, command, flag, operand};

use crate::cli::values::{FilePath, LineRange};

flag! {
    pub Lines: Value<LineRange> = "lines",
    "Only these lines, whole: `10-40`, `10-` to the end, or `10` alone, counted from one"
}

flag! { pub Summary: Switch = "summary", "The longer summary of a long prose file, made where none is kept" }

flag! { pub Whole: Switch = "whole", "The file whole, whatever its length" }

operand! { pub File: One<FilePath> = "path", "the file to read" }

command! {
    /// A file up to `whole_bytes` under `[read]` in the manifest is printed as it is. A longer one of
    /// prose gives a short abstract made by a small model, whose places are lines of the file, and
    /// the lines to type for the longer summary, where the abstract does not hold it all, and for the
    /// file. A longer one of Rust gives an outline made by a parser: the lines of each item and what it is
    /// declared as, and the lines to type for one item and for the file. A longer one of anything else is
    /// printed to the cap, the rest by `homma more`.
    ///
    /// What the model made is kept by the file's bytes: with the content repository where they are
    /// committed, in this clone for any other. With the pass of `[summary]` off, or a call that
    /// failed, the file is printed to the cap and the reason goes to stderr.
    pub Read = "read", "A file, or first what a long one holds and the lines that give the rest" {
        flags: [Lines, Summary, Whole],
        operands: [File],
        sub: [],
    }
}
