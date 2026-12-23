//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma replace`.

use kolli::{Needed, Rest, Text, Value, command, flag, operand};

use crate::cli::bounds::PATHS;
use crate::cli::values::{FilePath, Mark, SomeText};

flag! {
    /// Looked for as it is and never as a pattern. One that opens with a dash is written onto the
    /// flag, `--from=-x`.
    pub FromText: Needed<SomeText> = "from", "The text to replace, looked for as it is"
}
flag! { pub ToText: Needed<Text> = "to", "What it becomes; empty takes the text out" }
flag! {
    /// Without it nothing is written, and the answer ends in the line that writes, which gives it.
    pub Write: Value<Mark> = "write",
    "Write the places this mark was given for; where others are there now nothing is written"
}

operand! {
    pub Paths: Rest<FilePath, PATHS> = "path",
    "a file, or a directory for every file git lists under it"
}

command! {
    /// The files are those git lists under the paths, tracked or new, less the ones it ignores. A
    /// link and a file that is not text are passed over. A place in a file that `written_by` under
    /// `[replace]` gives to one verb refuses the whole of it, naming the verb. Exit 1 where nothing
    /// was found, or the mark is of other places, or a file could not be written.
    pub Replace = "replace", "One text made another over many files, shown first, written on a second call" {
        flags: [FromText, ToText, Write],
        operands: [Paths],
        sub: [],
    }
}
