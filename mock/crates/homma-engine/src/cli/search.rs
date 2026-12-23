//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma search`, and what it was asked as the values the command takes.

use kolli::{Attached, Maybe, Rest, Switch, Text, Value, Values, command, flag, operand};

use crate::cli::bounds::{QUESTION_WORDS, REPEATED};
use crate::cli::values::{AtLeastOne, Form, FormWord};

flag! {
    pub Preset: Value<Text> = "preset",
    "Take the preset of this name: the manifest's `[search.presets.<name>]`, or a shipped one"
}
flag! {
    pub Under: Values<Text, REPEATED> = "under",
    "Only paths opening with this prefix. Repeatable: any of them"
}
flag! {
    pub Class: Values<Text, REPEATED> = "class",
    "Only documents of this class. Repeatable, or a comma list: any of them"
}
flag! {
    pub Since: Value<Text> = "since",
    "Only what changed on or after the day: `YYYY-MM-DD`, or `<n>d` for n days before today"
}
flag! {
    pub Until: Value<Text> = "until",
    "Only what changed on or before the day, written as for `--since`"
}
flag! {
    pub Spoken: Attached<Text> = "spoken",
    "Only the speakers' own words; `--spoken=false` takes it off a preset"
}
flag! {
    pub Phrase: Attached<Text> = "phrase",
    "The words matched as one phrase; `--phrase=false` takes it off a preset"
}
flag! {
    pub Newest: Attached<Text> = "newest",
    "The last to change first; `--newest=false` takes it off a preset"
}
flag! {
    pub In: Values<Text, REPEATED> = "in",
    "Ask only the index of this name. Repeatable. Replaces a preset's `in`"
}
flag! {
    pub Members: Switch = "members",
    "Ask the members' own indexes as well, whatever `members` under `[search]` says"
}
flag! {
    pub Limit: Value<AtLeastOne> = "limit",
    "How many hits to give, where not given: ten for a question, `listing_limit` under `[search]` \
     for a listing, a hundred for a pattern or a glob; the places of a citation too, else all"
}
flag! {
    pub Summarise: Switch = "summarise",
    "Print a summary of the hits in their place, made by the pass `[summary]` turns on"
}
flag! {
    pub AsForm: Value<FormWord> = "form",
    "Outside a workspace, what the question is: `pattern`, `glob` or `prose`; told by its shape \
     where not given"
}

operand! {
    pub Words: Rest<Text, QUESTION_WORDS> = "word",
    "the question, in words; optional with a preset or a filter, which then lists"
}

command! {
    /// The content repository's corpora, and the members' own indexes where `members = true` under
    /// `[search]` in the manifest. Each index is opened read only and asked by its own ranking, and
    /// the answers are fused by rank. A line per index follows the hits: what it holds, its model,
    /// when it was last written, or why it could not be asked. Exits non-zero when no index
    /// answered.
    ///
    /// The index crate's filters narrow it, each a flag of its field's name, or a preset names a set
    /// of them: a table under `[search.presets]` in the manifest, or one homma ships. A flag beside
    /// a preset replaces the preset's field of its name, or adds it. With no words it lists what the
    /// filters keep, the last to change first, through the summarising pass where `[summary]` is on.
    /// A search that asks no words, no preset and no filter is refused.
    ///
    /// One word that is a citation, `<step>::<step>` or `<path>:<line>` or `<path>#<heading>`, is
    /// answered with its place, but beside a filter, a preset, `--in`, `--members` or `--summarise`,
    /// which only an index answers. A question asked from outside the workspace root, or where there is
    /// no workspace, is asked of the files under the working directory: as an expression, a glob or
    /// words, by its shape or by `--form`.
    pub Search = "search", "One question, asked of every index of the workspace, or of the files here outside one" {
        flags: [
            Preset, Under, Class, Since, Until, Spoken, Phrase, Newest, In, Members, Limit,
            Summarise, AsForm
        ],
        operands: [Words],
        sub: [],
    }
}

/// What one `search` was asked, as the command takes it.
#[derive(Debug, Clone, Default)]
pub struct SearchArgs {
    pub words:     Vec<String>,
    pub preset:    Option<String>,
    pub under:     Vec<String>,
    pub class:     Vec<String>,
    pub since:     Option<String>,
    pub until:     Option<String>,
    pub spoken:    Option<String>,
    pub phrase:    Option<String>,
    pub newest:    Option<String>,
    pub only:      Vec<String>,
    pub members:   bool,
    pub limit:     Option<u32>,
    pub summarise: bool,
    pub form:      Option<Form>,
}

/// A flag given bare says `true`; one with a value written onto it says that value.
pub fn said(held: &Maybe<Maybe<&str>>) -> Option<String> {
    match held {
        Maybe::Is(Maybe::Is(value)) => Some((*value).to_string()),
        Maybe::Is(Maybe::Isnt) => Some("true".to_string()),
        Maybe::Isnt => None,
    }
}

/// Every class of a `--class` that names a comma list of them.
pub fn split_classes<'a>(given: impl Iterator<Item = &'a str>) -> Vec<String> {
    given
        .flat_map(|value| value.split(','))
        .map(str::to_string)
        .collect()
}

/// The [`SearchArgs`] of the bound `search` command `$args`.
macro_rules! search_args {
    ($args:ident) => {{
        use $crate::cli::search;
        let text = |held: &kolli::Maybe<&str>| {
            match held {
                kolli::Maybe::Is(value) => Some((*value).to_string()),
                kolli::Maybe::Isnt => None,
            }
        };
        search::SearchArgs {
            words:     $args
                .operand::<search::Words, _>()
                .iter()
                .map(|w| (*w).to_string())
                .collect(),
            preset:    text($args.flag::<search::Preset, _>()),
            under:     $args
                .flag::<search::Under, _>()
                .iter()
                .map(|v| (*v).to_string())
                .collect(),
            class:     search::split_classes($args.flag::<search::Class, _>().iter().copied()),
            since:     text($args.flag::<search::Since, _>()),
            until:     text($args.flag::<search::Until, _>()),
            spoken:    search::said($args.flag::<search::Spoken, _>()),
            phrase:    search::said($args.flag::<search::Phrase, _>()),
            newest:    search::said($args.flag::<search::Newest, _>()),
            only:      $args
                .flag::<search::In, _>()
                .iter()
                .map(|v| (*v).to_string())
                .collect(),
            members:   $args.flag::<search::Members, _>().get(),
            limit:     match $args.flag::<search::Limit, _>() {
                kolli::Maybe::Is(n) => Some(*n),
                kolli::Maybe::Isnt => None,
            },
            summarise: $args.flag::<search::Summarise, _>().get(),
            form:      match $args.flag::<search::AsForm, _>() {
                kolli::Maybe::Is(form) => Some(*form),
                kolli::Maybe::Isnt => None,
            },
        }
    }};
}
pub(crate) use search_args;
