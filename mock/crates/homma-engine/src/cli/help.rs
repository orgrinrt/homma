//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma help`.

use kolli::{Handed, command, operand};

operand! { pub Words: Handed = "word", "the words of the command" }

command! {
    /// `homma help <words>` prints what `homma <words> --help` prints.
    pub Help = "help", "Print the usage screen of a command" {
        flags: [],
        operands: [Words],
        sub: [],
    }
}
