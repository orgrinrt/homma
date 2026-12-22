//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma answers`.

use kolli::{One, Switch, Text, Value, command, flag, operand};

use crate::cli::shared::ToolVerb;
use crate::cli::values::FilePath;

flag! { pub Channel: Value<Text> = "channel", "A channel, read through the workspace's `msg` tool" }
flag! {
    /// Without it, the catalogue's king's.
    pub From: Value<Text> = "from", "Whose messages on the channel are taken"
}
flag! {
    /// Defaults to `captures` under `[paths]`.
    pub Into: Value<FilePath> = "into", "The store to write into for this run"
}
flag! { pub Remove: Switch = "remove", "Take the hook away rather than place it" }

operand! { pub Target: One<Text> = "target", "`<namespace>::<id>` of the row" }
operand! { pub Field: One<Text> = "field", "the field the words are appended to" }
operand! { pub Words: One<Text> = "value", "the words appended" }

// The directory form of `take` is not declared: the root's `--dir` is read anywhere on the line, and
// two flags one spelling could name is what the reader's build refuses.
command! {
    pub Take = "take",
    "Write what is new in a channel of answer and note documents as one capture, and attach each \
     answer to its row" {
        flags: [Channel, From, Into],
        operands: [],
        sub: [],
    }
}

command! {
    pub Delegate = "delegate",
    "What mockspace's `registry-append` hook runs: takes words appended to a row's `answers` whole, \
     and exits 3 for anything else so mockspace writes the row" {
        flags: [],
        operands: [Target, Field, Words],
        sub: [],
    }
}

command! {
    pub Hook = "hook",
    "Place the hook mockspace consults before it writes a row, or take it away" {
        flags: [Remove],
        operands: [],
        sub: [],
    }
}

command! {
    /// `take` writes what is new as one capture in the capture store and attaches each answer to the
    /// row it answers, and prints nothing when nothing was new. `delegate` is what a workspace's
    /// mockspace hook runs, and `hook` places or removes that hook.
    pub Answers = "answers", "Take the answers and notes left on a page or a channel" {
        flags: [],
        operands: [ToolVerb],
        sub: [Take, Delegate, Hook],
    }
}
