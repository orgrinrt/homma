//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A place by the name of a file and a line, which is the form a checked place is printed in: that of an
//! input wherever it stands, and that of any other file in a square bracket.

use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use super::{Input, Piece, SQUARE, less_ranges, stands_as_a_place};

/// A mark that may open around a name.
macro_rules! open {
    () => {
        r##"[`*_'"\u{2018}\u{201c}\u{201d}\u{201e}\u{ab}\u{bb}(\[<]"##
    };
}

/// A mark that may close around a name.
macro_rules! close {
    () => {
        r##"[`*_'"\u{2019}\u{201c}\u{201d}\u{ab}\u{bb})\]>]"##
    };
}

/// A mark that may open around a number. A double quote is none: what stands between two is a text an
/// input holds, and nothing is looked for in it.
macro_rules! open_number {
    () => {
        r"[`*_'\u{2018}(\[<{]"
    };
}

/// A mark that may close around a number.
macro_rules! close_number {
    () => {
        r"[`*_'\u{2019})\]>}]"
    };
}

/// The sign or the word for a number.
macro_rules! sign {
    () => {
        r"(?:#\s*|no\.\s*|number\s+)"
    };
}

/// What stands between two numbers of lines.
macro_rules! between {
    () => {
        r"\s*(?:[-/\u{2013}\u{2014}]|to|through|,|,?\s*(?:and|or))\s*"
    };
}

/// A number, or more of them, in marks that close around nothing else, so the first number of a place or of
/// words in marks is none. One after the first may be a column.
macro_rules! in_marks {
    ($number:expr) => {
        concat!(
            open_number!(),
            "+",
            $number,
            "(?:",
            between!(),
            r"(?:L|col(?:umn)?\.?\s*|",
            sign!(),
            r")?\d+)*",
            close_number!()
        )
    };
}

/// A number after a sign or the word for one or neither, in marks or not.
macro_rules! numbered {
    () => {
        concat!(
            sign!(),
            r"?(?:\d+|",
            in_marks!(concat!(sign!(), r"?\d+")),
            ")"
        )
    };
}

/// A number after an `L`, in marks with it or of its own.
macro_rules! after_an_l {
    () => {
        concat!(
            r"(?:L\d+|L",
            in_marks!(r"\d+"),
            "|",
            in_marks!(r"L\d+"),
            ")"
        )
    };
}

/// What stands between the name of a file and the word `line`.
macro_rules! to_the_word {
    () => {
        r"(?:['\u{2019}]s)?(?:\s*[,:(\u{2013}\u{2014}-]\s*|\s+)"
    };
}

/// Marks that may close around the name of a file, then a line of it, by each way one is written.
const AFTER_A_NAME: &str = concat!(
    close!(),
    r"*(?:(?:\s*[:\u{ff1a}]\s*|#|\s+)",
    after_an_l!(),
    r"|\s?[:\u{ff1a}](?:[`*_]*\d+|",
    numbered!(),
    ")|",
    to_the_word!(),
    r"(?:(?:at|on)\s+)?lines?\s+",
    numbered!(),
    "|",
    to_the_word!(),
    in_marks!(concat!(r"lines?\s+", sign!(), r"?\d+")),
    ")"
);

/// The same after a colon and a blank, which outside a square bracket and before other words is a count. One
/// with no sign and no mark, `[Node.js: 20]`, is a line only of a file the question gave.
const AFTER_A_BLANK: &str = concat!(
    close!(),
    r"*(?<blank>\s?[:\u{ff1a}]\s+)(?:(?<bare>\d+(?:",
    between!(),
    r"\d+)*)|",
    numbered!(),
    "(?:",
    between!(),
    sign!(),
    r"?\d+)*)",
    close!(),
    r"*\s*(?:[,;]|$)"
);

/// A line of a file before its name, with marks that may stand around the line, its number and the name.
/// The name after it tells it from other words, so what the marks close around is not looked at.
const BEFORE_A_NAME: &str = concat!(
    r"\blines?\s+",
    open_number!(),
    "*",
    sign!(),
    "?",
    open_number!(),
    r"*\d+(?:",
    close_number!(),
    "*",
    between!(),
    open_number!(),
    "*",
    sign!(),
    "?",
    open_number!(),
    r"*\d+)*",
    close_number!(),
    r"*\s+(?:of|in)\s+(?:the\s+file\s+)?",
    open!(),
    "*"
);

/// How many brackets inside one another are looked at.
const NESTED: usize = 8;

/// Where the quoted texts of an answer stand in it, their marks with them.
fn quoted(pieces: &[Piece<'_>]) -> Vec<Range<usize>> {
    let mut quoted = Vec::new();
    let mut at = 0;
    for piece in pieces {
        match piece {
            Piece::Prose(text) => at += text.len(),
            Piece::Quoted {
                marked,
                ..
            } => {
                quoted.push(at .. at + marked.len());
                at += marked.len();
            },
        }
    }
    quoted
}

/// Whether `place` lies in one of the `quoted` texts whole, and is an input's own.
fn in_one(quoted: &[Range<usize>], place: &Range<usize>) -> bool {
    quoted
        .iter()
        .any(|quote| quote.start <= place.start && place.end <= quote.end)
}

/// Refuses an answer, given as the `pieces` it was taken apart into, with a line of an input named by
/// that input's name, which is the form a checked place is printed in.
///
/// A name is the last part of an input's path, in any case, whatever stands before it. What lies in a
/// quoted text alone is an input's own.
///
/// # Errors
/// The place that stands there.
pub(super) fn named_places(
    answer: &str,
    pieces: &[Piece<'_>],
    inputs: &[Input],
) -> Result<(), String> {
    let mut names: Vec<String> = inputs.iter().map(last_part).map(regex::escape).collect();
    // The longest first, since the pattern takes the first that fits.
    names.sort_by_key(|name| std::cmp::Reverse(name.len()));
    names.dedup();
    let names = names.join("|");
    let named = Regex::new(&format!(
        r##"(?i)(?<name>{names}){AFTER_A_NAME}|{BEFORE_A_NAME}(?:[^\s`*'"]*/)?(?:{names})\b"##
    ))
    .map_err(|e| format!("the names of the inputs do not read as a pattern: {e}"))?;
    let quoted = quoted(pieces);
    // A range beside a name is a range, and no line of it.
    let text = less_ranges(answer);
    let mut from = 0;
    while let Some(found) = named.captures_at(&text, from) {
        let whole = found.get(0).expect("a match is there");
        let longer = found
            .name("name")
            .filter(|name| goes_on_from_a_word(&answer[.. name.start()]));
        if let Some(name) = longer {
            // Another file's name. What follows it may still be a line before one of an input's.
            from = name.end();
            continue;
        }
        if !in_one(&quoted, &whole.range()) {
            return stands_as_a_place(&answer[whole.range()]);
        }
        from = whole.end();
    }
    Ok(())
}

/// The last part of the path of `input`, which is the name a place in it is printed by.
fn last_part(input: &Input) -> &str {
    input.name.rsplit('/').next().unwrap_or(&input.name)
}

/// Whether a name after `before` is the end of a longer one. A letter of a script with no cases, which is
/// written with no space between words, is none of a name's.
fn goes_on_from_a_word(before: &str) -> bool {
    before
        .trim_end_matches(['_', '-', '.'])
        .ends_with(|c: char| c.is_ascii_alphanumeric() || c.is_lowercase() || c.is_uppercase())
}

/// Refuses an answer, given as the `pieces` it was taken apart into, with a file or a kept rest and a line
/// of it in a square bracket, whether or not it was asked over. What lies in a quoted text alone is an
/// input's own.
///
/// # Errors
/// The bracket.
pub(super) fn files_in_brackets(
    answer: &str,
    pieces: &[Piece<'_>],
    inputs: &[Input],
) -> Result<(), String> {
    static NAMED: LazyLock<Regex> = LazyLock::new(|| {
        let name = r##"[^\s:,;`*'"()\[\]{}<>#\u{201c}\u{201d}\u{ab}\u{bb}]+"##;
        Regex::new(&format!(
            r"(?i){BEFORE_A_NAME}(?:\bkept\s+\d+|(?<late>{name}))|(?:\bkept\s+\d+|(?<name>{name}))(?:{AFTER_A_NAME}|{AFTER_A_BLANK})"
        ))
        .expect("the pattern reads")
    });
    let quoted = quoted(pieces);
    // The answer with the brackets of its quoted texts taken out, a byte for a byte.
    let mut text: String = pieces
        .iter()
        .map(|piece| {
            match piece {
                Piece::Prose(text) => (*text).to_string(),
                Piece::Quoted {
                    marked,
                    ..
                } => marked.replace(['[', ']'], "'"),
            }
        })
        .collect();
    text = less_ranges(&text);
    for _ in 0 .. NESTED {
        for square in SQUARE.captures_iter(&text) {
            let (whole, held) = (square.get(0), square.get(1));
            let (whole, held) = whole.zip(held).expect("a match has both");
            let mut from = 0;
            while let Some(found) = NAMED.captures_at(held.as_str(), from) {
                let place = found.get(0).expect("a match is there").range();
                let name = found.name("late").or_else(|| found.name("name"));
                // After a blank a number and no more is a count or a version, and one beside a name with
                // no dot in it is of whatever else has a slash, but for a file the question gave.
                let counts = |name: &str| {
                    let last = name.rsplit('/').next().unwrap_or(name);
                    let given = |input| last_part(input).eq_ignore_ascii_case(last);
                    let told = found.name("bare").is_some() || !last.contains('.');
                    found.name("blank").is_some() && told && !inputs.iter().any(given)
                };
                if let Some(name) =
                    name.filter(|name| !is_a_file(name.as_str()) || counts(name.as_str()))
                {
                    // A word. What follows it may still be a line before the name of a file.
                    from = name.end();
                    continue;
                }
                if !in_one(
                    &quoted,
                    &(held.start() + place.start .. held.start() + place.end),
                ) {
                    return stands_as_a_place(&answer[whole.range()]);
                }
                from = place.end;
            }
        }
        // Each bracket read is then a part of the one around it, between marks a name may stand in.
        let around = SQUARE.replace_all(&text, "'${1}'").into_owned();
        if around == text {
            break;
        }
        text = around;
    }
    Ok(())
}

/// The last parts of two letters a word cut short has, those of degrees: `M.Sc.`.
const ENDS_OF_TWO: [&str; 3] = ["Sc", "Ed", "Th"];

/// Whether `name` is one a file has: with a letter after a dot, or in the part after its last slash. The
/// host of a link is none, and nor is a word cut short, `e.g.` or `Ph.D.`: one that ends with a dot, each
/// part of which is a letter, or one or two that begin with a capital, and the last of them a letter or one
/// of [`ENDS_OF_TWO`], since a sentence may end with a file, `X.Rs.`.
fn is_a_file(name: &str) -> bool {
    if name
        .strip_prefix("//")
        .is_some_and(|host| !host.contains('/'))
    {
        return false;
    }
    let short = name.strip_suffix('.').is_some_and(|word| {
        let mut parts = word.split('.');
        let last = parts.next_back().unwrap_or_default();
        let fits = |part: &str| {
            let most = if part.starts_with(char::is_uppercase) { 2 } else { 1 };
            part.chars().count() <= most
        };
        (last.chars().count() == 1 || ENDS_OF_TWO.contains(&last)) && parts.all(fits)
    });
    let after_a_dot = name
        .split('.')
        .skip(1)
        .any(|part| part.starts_with(char::is_alphabetic));
    let after_a_slash = name
        .rsplit_once('/')
        .is_some_and(|(_, last)| last.contains(char::is_alphabetic));
    !short && (after_a_dot || after_a_slash)
}
