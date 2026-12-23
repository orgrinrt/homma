//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma save`.

use kolli::{Rest, Text, Value, command, flag, operand};

use crate::cli::bounds::PATHS;
use crate::cli::values::FilePath;

flag! { pub Message: Value<Text> = "message", 'm', "The commit's message, whole" }

operand! {
    pub Paths: Rest<FilePath, PATHS> = "path",
    "a file or a directory to commit, one taken away included"
}

command! {
    /// Commits what is at the paths and nothing else, in the repository the call is made in, and
    /// pushes the branch to the one of its name on the remote. What the branch gained there is merged
    /// in and no commit is rewritten; a push that lost to another writer is made again, `tries` times
    /// under `[save]`. With no path and no message it pushes what is committed and not pushed.
    ///
    /// Exit 0 says the remote holds it. Exit 1 says nothing landed, with one line on why and, where
    /// the commit was made, the line that pushes it.
    pub Save = "save", "Named paths committed and the branch pushed, or the reason it did not land" {
        flags: [Message],
        operands: [Paths],
        sub: [],
    }
}
