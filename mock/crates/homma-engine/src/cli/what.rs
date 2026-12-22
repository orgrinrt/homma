//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma what`.

use kolli::{Rest, Switch, Text, Value, Values, command, flag, operand};

use crate::cli::bounds::{QUESTION_WORDS, REPEATED};
use crate::cli::values::{AtLeastOne, FilePath};
use crate::cmd::what::doc::Kind;

flag! {
    pub Brief: Value<FilePath> = "brief",
    "The text of a unit of work to brief in place of the words, a file or `-` for stdin"
}
flag! {
    pub Limit: Value<AtLeastOne> = "limit",
    "How many answers to give: five for words, twelve candidates for a brief"
}
flag! {
    pub OfKind: Values<Kind, REPEATED> = "kind",
    "Only things of this kind: `tool`, `script`, `verb`, `mock`, `skill` or `rule`. Repeatable"
}
flag! {
    pub NoMock: Switch = "no-mock", "Leave out the mockspace commands, the one source that starts a process"
}

operand! { pub Words: Rest<Text, QUESTION_WORDS> = "word", "what you want to do, in your own words" }

command! {
    /// Say what you want to do in your own words: `homma what land a branch`. The answer is the
    /// things that do it, each with the exact command and the words that matched, and what sits
    /// beside them. Names, tags and summaries are matched by stem, synonym, prefix and misspelling.
    /// A footer counts what could not be searched for want of a descriptor. Exits non-zero when
    /// nothing matches.
    ///
    /// With `--brief <file>` it takes the text of a unit of work in place of the words, `-` for
    /// stdin, and answers with the rules, skills and tools that bear on it, each with its lines that
    /// apply quoted from its source, through the summarising pass where `[summary]` is on.
    pub What = "what", "Which tool, script, verb, skill or rule does a thing, found by words" {
        flags: [Brief, Limit, OfKind, NoMock],
        operands: [Words],
        sub: [],
    }
}
