//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma ask`.

use kolli::{Several, Text, Values, command, flag, operand};

use crate::cli::bounds::{QUESTION_WORDS, REPEATED};
use crate::cli::values::{FilePath, KeptNumber};

flag! {
    pub Of: Values<FilePath, REPEATED> = "of",
    "A file to answer from, by quotes checked against it; once for each"
}

flag! {
    pub Kept: Values<KeptNumber, REPEATED> = "kept",
    "A rest `homma more` prints, by its number, to answer from the same way; once for each"
}

operand! { pub Question: Several<Text, QUESTION_WORDS> = "question", "the question, in words" }

command! {
    /// Reads the output piped to it on stdin, `<command> | homma ask <question>`, and prints a short
    /// summary framed by the question and the answer, every line naming its place. It runs no
    /// command of its own. Unchanged chunks of output, and an unchanged question over unchanged
    /// output, are not read again. Needs `enabled = true` under `[summary]`; without it, or with a
    /// call failing, it prints why and exits 1.
    ///
    /// With `--of` or `--kept` it answers from those and reads no stdin. The answer rests on quotes,
    /// each looked up in its file before anything is printed: one the file does not hold refuses the
    /// whole answer.
    pub Ask = "ask", "A question answered over a command's output, or over files by quotes they hold" {
        flags: [Of, Kept],
        operands: [Question],
        sub: [],
    }
}
