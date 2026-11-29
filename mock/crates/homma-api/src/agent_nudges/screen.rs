//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The syntax a row's `matches` is read in, and the words a row's pattern gives
//! the nudge wrapper's screen.

use std::collections::BTreeSet;

use regex::Regex;
use regex_syntax::hir::literal::{ExtractKind, Extractor};

/// The syntax a row's `matches` is read in. One configuration builds both the
/// expression a call's text is matched with and the parsed one the screen's
/// words come from, so the two read a pattern alike. The values are `regex`'s
/// defaults, every one named so that a change to one is a change to both.
pub(super) struct Syntax {
    case_insensitive:     bool,
    multi_line:           bool,
    dot_matches_new_line: bool,
    crlf:                 bool,
    line_terminator:      u8,
    swap_greed:           bool,
    ignore_whitespace:    bool,
    unicode:              bool,
    octal:                bool,
    nest_limit:           u32,
}

pub(super) const MATCHES: Syntax = Syntax {
    case_insensitive:     false,
    multi_line:           false,
    dot_matches_new_line: false,
    crlf:                 false,
    line_terminator:      b'\n',
    swap_greed:           false,
    ignore_whitespace:    false,
    unicode:              true,
    octal:                false,
    nest_limit:           250,
};

impl Syntax {
    pub(super) fn compiled(&self, pattern: &str) -> Result<Regex, regex::Error> {
        regex::RegexBuilder::new(pattern)
            .case_insensitive(self.case_insensitive)
            .multi_line(self.multi_line)
            .dot_matches_new_line(self.dot_matches_new_line)
            .crlf(self.crlf)
            .line_terminator(self.line_terminator)
            .swap_greed(self.swap_greed)
            .ignore_whitespace(self.ignore_whitespace)
            .unicode(self.unicode)
            .octal(self.octal)
            .nest_limit(self.nest_limit)
            .build()
    }

    fn parsed(&self, pattern: &str) -> Option<regex_syntax::hir::Hir> {
        regex_syntax::ParserBuilder::new()
            .case_insensitive(self.case_insensitive)
            .multi_line(self.multi_line)
            .dot_matches_new_line(self.dot_matches_new_line)
            .crlf(self.crlf)
            .line_terminator(self.line_terminator)
            .swap_greed(self.swap_greed)
            .ignore_whitespace(self.ignore_whitespace)
            .unicode(self.unicode)
            .octal(self.octal)
            .nest_limit(self.nest_limit)
            .utf8(true)
            .build()
            .parse(pattern)
            .ok()
    }
}

/// The most members a class may have and still be spelled out as literals,
/// the longest literal kept in bytes, and the most literals kept. Wide
/// enough for a class such as `\s`, so a pattern built of words and the
/// separators around them keeps its words.
const LIMIT_CLASS: usize = 64;
const LIMIT_LITERAL_LEN: usize = 32;
const LIMIT_TOTAL: usize = 512;

/// A word for every literal every match of `pattern` starts with, or where
/// any of those gives none, ends with.
pub(super) fn pattern_words(pattern: &str) -> Option<BTreeSet<String>> {
    let hir = MATCHES.parsed(pattern)?;
    [ExtractKind::Prefix, ExtractKind::Suffix]
        .into_iter()
        .find_map(|kind| {
            let mut ex = Extractor::new();
            ex.kind(kind)
                .limit_class(LIMIT_CLASS)
                .limit_literal_len(LIMIT_LITERAL_LEN)
                .limit_total(LIMIT_TOTAL);
            ex.extract(&hir)
                .literals()?
                .iter()
                .map(|l| word_of(l.as_bytes()))
                .collect()
        })
}

/// Whether a JSON string writes `b` as itself where it writes no escape,
/// and a word may hold it.
const fn worded(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'-' || b == b' '
}

/// What a number can be written with besides `+` and `.`.
const fn numeric(b: u8) -> bool {
    b.is_ascii_digit() || b == b'-' || b == b'e' || b == b'E'
}

/// The longest run in `literal` of characters a word may hold that holds
/// one no number holds, the first of the longest.
pub(super) fn word_of(literal: &[u8]) -> Option<String> {
    literal
        .split(|b| !worded(*b))
        .filter(|run| run.iter().any(|b| !numeric(*b)))
        .fold(None, |best: Option<&[u8]>, run| {
            match best {
                Some(b) if b.len() >= run.len() => Some(b),
                _ => Some(run),
            }
        })
        .map(|run| String::from_utf8_lossy(run).into_owned())
}
