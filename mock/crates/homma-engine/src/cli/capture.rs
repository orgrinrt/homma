//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma capture`.

use kolli::{Needed, Text, Value, Values, command, flag};

use crate::cli::bounds::REPEATED;
use crate::cli::values::{FilePath, Instant};

flag! { pub Title: Needed<Text> = "title", "The capture's title, which also names its file" }
flag! {
    /// Defaults to the session the command runs inside, named by the variable `[start]
    /// session_variable` names, and outside one to the newest transcript the agent harness keeps for
    /// this workspace.
    pub Session: Value<Text> = "session", "A session id, or a transcript's path"
}
flag! {
    /// For the first run on a session. The store's own watermark is a line in the transcript and
    /// applies as well; a message typed during a turn is stamped earlier than lines written before
    /// it, so a later run passing this loses those.
    pub Since: Value<Instant> = "since", "Take nothing stamped at or before this instant (RFC 3339)"
}
flag! {
    /// Repeatable.
    pub BearsOn: Values<Text, REPEATED> = "bears-on",
    "A path or repository the capture bears on, beyond those its words mention"
}
flag! {
    /// Defaults to `captures` under `[paths]` in the manifest, `.data/op-responses/` when it is
    /// absent.
    pub Into: Value<FilePath> = "into", "The store to write into for this run"
}

command! {
    /// Reads the session's transcript and writes every message they typed, and every question put to
    /// them with its options and their answer, as one capture file. Only what came after the last
    /// capture from that session is taken, bar a message the harness wrote twice across a compaction
    /// that cut the transcript, whose second copy is taken again. A run with nothing new writes
    /// nothing. The file is written and left for the caller to commit.
    pub Capture = "capture", "Copy what the person said to an agent session into the capture store" {
        flags: [Title, Session, Since, BearsOn, Into],
        operands: [],
        sub: [],
    }
}
