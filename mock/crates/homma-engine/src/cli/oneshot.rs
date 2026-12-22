//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma oneshot`, which the summarising pass runs as a child of its own.

use kolli::{Needed, Text, command, flag};

use crate::cli::values::FilePath;

flag! { pub Model: Needed<Text> = "model", "The model's full id" }

flag! {
    pub SystemPrompt: Needed<FilePath> = "system-prompt-file",
    "The file that holds the whole system prompt"
}

command! {
    /// Prints the answer as one line of JSON. Exit 69 where it cannot serve, with no key set among the
    /// reasons, and 1 for a fault, each with one line on stderr saying why. Reads its key from
    /// `HOMMA_ONESHOT_KEY`, and starts no logging: the library it asks through logs the key.
    unlisted pub Oneshot = "oneshot",
    "Ask a model's API once, the content on the input, on a key of its own" {
        flags: [Model, SystemPrompt],
        operands: [],
        sub: [],
    }
}
