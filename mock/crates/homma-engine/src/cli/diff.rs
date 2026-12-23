//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma diff`.

use kolli::{Rest, Switch, Value, Values, command, flag, operand};

use crate::cli::bounds::{PATHS, REPEATED};
use crate::cli::values::{Between, FilePath, Place, Revision};

flag! {
    pub Range: Value<Between> = "range",
    "Between two commits, `a..b`, or `a...b` from where they parted, or `a` to the working tree"
}
flag! { pub Commit: Value<Revision> = "commit", "What this commit changed" }
flag! {
    pub Hunk: Values<Place<'static>, REPEATED> = "hunk",
    "Only the hunk that begins at `<path>:<line>`, as the short form names it. Repeatable"
}
flag! { pub Whole: Switch = "whole", "The patch, whatever its length" }
flag! { pub Abstract: Switch = "abstract", "What the small model of `[summary]` makes of the change" }

operand! {
    pub Paths: Rest<FilePath, PATHS> = "path",
    "a file or a directory to give the change of; every file where none is given"
}

command! {
    /// With neither `--range` nor `--commit`, the working tree against the last commit, staged or
    /// not, with the files git does not track and those in conflict named.
    ///
    /// A change of up to two caps of an answer is printed as git writes it. A larger one is printed
    /// as its files and a line a hunk, `<path>:<line>`, and the lines to type for one hunk, for the
    /// whole and, where `[summary]` is on, for an abstract. Exits 1 where a path names nothing or a
    /// place begins no hunk.
    pub Diff = "diff", "What changed: a small change whole, a large one as its files and hunks" {
        flags: [Range, Commit, Hunk, Whole, Abstract],
        operands: [Paths],
        sub: [],
    }
}
