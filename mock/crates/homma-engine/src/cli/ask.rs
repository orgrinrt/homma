//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma ask`.

use kolli::{Several, Text, command, operand};

use crate::cli::bounds::QUESTION_WORDS;

operand! { pub Question: Several<Text, QUESTION_WORDS> = "question", "the question, in words" }

command! {
    /// Reads the output piped to it on stdin, `<command> | homma ask <question>`, and prints a short
    /// summary framed by the question and the answer, every line naming its place. It runs no
    /// command of its own. Unchanged chunks of output, and an unchanged question over unchanged
    /// output, are not read again. Needs `enabled = true` under `[summary]`; without it, or with a
    /// call failing, it prints why and exits 1.
    pub Ask = "ask", "A question answered over a command's output, with none of the output" {
        flags: [],
        operands: [Question],
        sub: [],
    }
}
