//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma more`.

use kolli::{One, Switch, command, flag, operand};

use crate::cli::values::KeptNumber;

flag! { pub All: Switch = "all", "Print the rest whole, and keep nothing" }

operand! { pub Kept: One<KeptNumber> = "n", "the number the rest was kept under" }

command! {
    /// An answer of over twice `cap_bytes` under `[more]` is printed to the cap, and the line that
    /// says so on standard error names this command with the number its rest was kept under. The
    /// rest is printed the same way, so a long answer is read a cap at a time. It runs nothing: a
    /// choice an answer offers is a line to type, a call of the verb it names. Exit 1 with one line
    /// where nothing is kept under the number.
    pub More = "more",
    "The rest of an answer an earlier call cut, by the number it was kept under" {
        flags: [All],
        operands: [Kept],
        sub: [],
    }
}
