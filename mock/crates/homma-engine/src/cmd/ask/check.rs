//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The check of an answer over files: every quote above it, and the whole of the answer below them, is
//! held by the inputs before anything of it is printed.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use regex::Regex;

use super::{Input, NOT_HELD};
use crate::cmd::more::quoted::ended_alike;

#[path = "miscount.rs"]
mod miscount;
#[path = "named.rs"]
mod named;
use miscount::miscounted;
use named::{files_in_brackets, named_places};

#[cfg(test)]
#[path = "places_tests.rs"]
mod places_tests;
#[cfg(test)]
#[path = "check_tests.rs"]
mod tests;

/// A quote its input holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Quote {
    /// The number of its input, from one, and the line the model named.
    pub(super) named: (usize, usize),
    /// The line that holds it.
    pub(super) line:  usize,
    pub(super) text:  String,
}

/// The quotes of `lines`, a quote each, blank ones left out.
///
/// # Errors
/// A line that is no quote, or a quote its input does not hold, named.
pub(super) fn held(lines: &str, inputs: &[Input]) -> Result<Vec<Quote>, String> {
    lines
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| {
            let parted = line.strip_prefix("- ").and_then(|rest| {
                let (input, rest) = rest.split_once(':')?;
                let (at, quote) = rest.split_once(':')?;
                Some((input.trim().parse().ok()?, at.trim().parse().ok()?, quote.trim()))
            });
            let Some((number, at, quote)) = parted.filter(|(_, _, quote)| !quote.is_empty()) else {
                return Err(format!(
                    "the answer is refused: `{line}` stands where a quote belongs and is none"
                ));
            };
            let input = usize::checked_sub(number, 1)
                .and_then(|at| inputs.get(at))
                .ok_or_else(|| {
                    format!("the answer is refused: it quotes `{quote}` of input {number}, and there is none")
                })?;
            let line = input.holds(at, quote).ok_or_else(|| {
                format!(
                    "the answer is refused: it quotes `{quote}` of `{}`, which does not hold it",
                    input.name
                )
            })?;
            Ok(Quote {
                named: (number, at),
                line,
                text: quote.to_string(),
            })
        })
        .collect()
}

/// `said` as it is printed, once every quote above its answer and all of the answer is held.
///
/// # Errors
/// What of it is not, in a line.
pub(super) fn printed(said: &str, inputs: &[Input]) -> Result<String, String> {
    let said = ended_alike(said.trim());
    let lines: Vec<&str> = said.lines().collect();
    let Some(from) = lines
        .iter()
        .position(|line| line.trim_start().starts_with("Answer:"))
    else {
        return Err("the answer had no line starting `Answer:`".to_string());
    };
    let quotes = held(&lines[.. from].join("\n"), inputs)?;
    let answer = lines[from ..].join("\n");
    let answer = answer.trim();
    if quotes.is_empty() && !says_not_held(answer) {
        return Err("the answer is refused: it rests on no quote".to_string());
    }
    let mut told = String::new();
    let pieces = pieces(answer)?;
    named_places(answer, &pieces, inputs)?;
    files_in_brackets(answer, &pieces, inputs)?;
    split_places(answer, &pieces, inputs)?;
    for piece in pieces {
        match piece {
            Piece::Quoted {
                marked,
                text,
            } => {
                if !inputs.iter().any(|input| input.holds(1, text).is_some()) {
                    return Err(format!(
                        "the answer is refused: it says `{}` between double quotes, which no input holds",
                        on_one_line(text)
                    ));
                }
                told.push_str(marked);
            },
            Piece::Prose(text) => {
                miscounted(text, &quotes)?;
                told.push_str(&with_places(text, &quotes, inputs)?);
            },
        }
    }
    let mut out: String = quotes
        .iter()
        .map(|quote| {
            format!(
                "- {}:{}: {}\n",
                inputs[quote.named.0 - 1].name,
                quote.line,
                quote.text
            )
        })
        .collect();
    if !out.is_empty() {
        out.push('\n');
    }
    out.push_str(&told);
    Ok(out)
}

/// Whether `answer` says that the inputs do not answer, its words ending there.
fn says_not_held(answer: &str) -> bool {
    let said = answer["Answer:".len() ..].trim_start();
    said.get(.. NOT_HELD.len())
        .is_some_and(|words| words.eq_ignore_ascii_case(NOT_HELD))
        && !said[NOT_HELD.len() ..].starts_with(char::is_alphanumeric)
}

fn on_one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A piece of an answer, which is these two and nothing else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Piece<'a> {
    Prose(&'a str),
    Quoted {
        /// The text with the marks around it.
        marked: &'a str,
        /// What stands between them, white space at its ends left out.
        text:   &'a str,
    },
}

/// The marks that close a quotation `open` opens, or none where it opens none.
const fn closers(open: char) -> Option<&'static [char]> {
    Some(match open {
        '"' => &['"'],
        '\u{ff02}' => &['\u{ff02}'],
        '\u{201c}' | '\u{201d}' => &['\u{201d}'],
        '\u{201e}' => &['\u{201c}', '\u{201d}'],
        '\u{ab}' => &['\u{bb}'],
        '\u{bb}' => &['\u{bb}', '\u{ab}'],
        '\u{301d}' => &['\u{301e}', '\u{301f}'],
        _ => return None,
    })
}

/// `answer` taken apart into its prose and what stands between double quotes.
///
/// # Errors
/// The marks cannot be paired, so what is quoted and what is not cannot be told: one is left open, one
/// stands inside another, or a straight one touches a letter or a digit on its outer side.
fn pieces(answer: &str) -> Result<Vec<Piece<'_>>, String> {
    let unpaired = || {
        Err("the answer is refused: its double quotes cannot be paired, so what it quotes cannot be told"
            .to_string())
    };
    let straight = |mark: char| matches!(mark, '"' | '\u{ff02}');
    let mut out = Vec::new();
    // Where the prose under way began, and the mark that opened a quotation with where it stands.
    let mut prose = 0;
    let mut open: Option<(usize, char)> = None;
    let mut before = None;
    let mut chars = answer.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        let after = chars.peek().map(|(_, c)| *c);
        match (open, closers(c)) {
            (None, None) => {},
            (None, Some(_)) => {
                if straight(c) && before.is_some_and(char::is_alphanumeric) {
                    return unpaired();
                }
                out.push(Piece::Prose(&answer[prose .. at]));
                open = Some((at, c));
            },
            (Some((from, mark)), _) if closers(mark).is_some_and(|marks| marks.contains(&c)) => {
                if straight(c) && after.is_some_and(char::is_alphanumeric) {
                    return unpaired();
                }
                let end = at + c.len_utf8();
                out.push(Piece::Quoted {
                    marked: &answer[from .. end],
                    text:   answer[from + mark.len_utf8() .. at].trim(),
                });
                prose = end;
                open = None;
            },
            (Some(_), Some(_)) => return unpaired(),
            (Some(_), None) => {},
        }
        before = Some(c);
    }
    if open.is_some() {
        return unpaired();
    }
    out.push(Piece::Prose(&answer[prose ..]));
    Ok(out)
}

/// The two numbers of a place as it is asked for: an input's and a line's, neither with a zero before it.
const PAIR: &str = r"[1-9]\d*:[1-9]\d*";

/// A square bracket with none inside it.
static SQUARE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[([^\[\]]*)\]").expect("the pattern reads"));

/// `text` with a mark in place of each bracket of a half-open range, `[0, 5)` or `(5, 9]`, a byte for a
/// byte. Such a range is the text's own, and its square bracket would be paired with another's. A bracket
/// that has no other half of its own takes the one of a range next to it, which is then left as it is: a
/// person reads `[see 1:9 (5, 9]` as a bracket. One alone in a code span is a character of the code.
///
/// A range after the word `line` is of lines, so it is put in round ones, which a number may stand in.
fn less_ranges(text: &str) -> String {
    static RANGE: LazyLock<Regex> = LazyLock::new(|| {
        let ends = r"\s*[-+]?\d+(?:\.\d+)?\s*,\s*[-+]?\d+(?:\.\d+)?\s*";
        Regex::new(&format!(r"\[{ends}\)|\({ends}\]")).expect("the pattern reads")
    });
    let bytes = text.as_bytes();
    // Each range, by its ends, and by which of them is square.
    let ranges: Vec<(usize, usize, usize)> = RANGE
        .find_iter(text)
        .map(|range| {
            let (first, last) = (range.start(), range.end() - 1);
            (first, last, if bytes[first] == b'[' { first } else { last })
        })
        .collect();
    let of_a_range = |at: usize| ranges.iter().any(|(.., square)| *square == at);
    // The square brackets with no other half, once those of no range are paired with one another.
    let mut alone = BTreeSet::new();
    let mut open = Vec::new();
    let mut in_code = false;
    for (at, byte) in bytes.iter().enumerate() {
        match byte {
            b'`' => in_code = !in_code,
            b'[' | b']' if of_a_range(at) => {
                alone.insert(at);
            },
            b'[' => open.push((at, in_code)),
            b']' if open.pop().is_none() && !in_code => {
                alone.insert(at);
            },
            _ => {},
        }
    }
    alone.extend(
        open.into_iter()
            .filter(|(_, in_code)| !in_code)
            .map(|(at, _)| at),
    );
    let alone: Vec<usize> = alone.into_iter().collect();
    let shared = |square: usize| {
        alone.windows(2).any(|next| {
            next.contains(&square)
                && (bytes[next[0]], bytes[next[1]]) == (b'[', b']')
                && of_a_range(next[0]) != of_a_range(next[1])
        })
    };
    let mut less = text.to_string();
    for (first, last, square) in &ranges {
        let (open, close) = if of_lines(&text[.. *first]) {
            ("(", ")")
        } else if shared(*square) {
            continue;
        } else {
            (IN_ITS_PLACE, IN_ITS_PLACE)
        };
        less.replace_range(*first ..= *first, open);
        less.replace_range(*last ..= *last, close);
    }
    less
}

/// Whether what stands after `before` stands after the word `line`.
fn of_lines(before: &str) -> bool {
    static WORD: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\blines?\s+\z").expect("the pattern reads"));
    WORD.is_match(before)
}

/// What stands for a bracket of a range, a byte that is no mark around a name or a number.
const IN_ITS_PLACE: &str = "~";

/// `prose` with every place in it written by the name of its input, each one a quote names.
///
/// # Errors
/// What reads as a place in the form it is asked for and is no list of places that quotes name.
fn with_places(prose: &str, quotes: &[Quote], inputs: &[Input]) -> Result<String, String> {
    // A square bracket, one left open before a pair, a round one of pairs alone, a line in the
    // form of a quote.
    static FORMS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(
            r"(?m)\[(?<square>[^\[\]]*)\]|\[\s*(?<open>{PAIR})|\(\s*(?<round>{PAIR}(?:\s*,\s*{PAIR})*)\s*\)|^\s*[-*+]\s+(?<line>{PAIR})\s*:"
        ))
        .expect("the pattern reads")
    });
    let mut out = String::new();
    let mut from = 0;
    for found in FORMS.captures_iter(&less_ranges(prose)) {
        let whole = found.get(0).expect("a match is there");
        let Some(square) = found.name("square") else {
            if ["open", "round", "line"]
                .iter()
                .filter_map(|form| found.name(form))
                .any(|form| names_an_input(form.as_str(), inputs))
            {
                return stands_as_a_place(&prose[whole.range()]);
            }
            continue;
        };
        let square = &prose[square.range()];
        if !pairs_alone(square) && !names_an_input(square, inputs) {
            continue;
        }
        let places: Vec<String> = square
            .split(',')
            .map(|place| {
                lines_of(place.trim(), quotes, inputs).ok_or_else(|| {
                    format!(
                        "the answer is refused: it rests on `{}`, a place it quotes nothing of",
                        on_one_line(place)
                    )
                })
            })
            .collect::<Result<_, _>>()?;
        out.push_str(&prose[from .. whole.start()]);
        out.push_str(&format!("[{}]", places.join(", ")));
        from = whole.end();
    }
    out.push_str(&prose[from ..]);
    Ok(out)
}

fn stands_as_a_place<T>(place: &str) -> Result<T, String> {
    Err(format!(
        "the answer is refused: `{}` stands in it as a place and is not written as one",
        on_one_line(place)
    ))
}

/// Whether `text` is pairs with commas between them and nothing else.
fn pairs_alone(text: &str) -> bool {
    static ALONE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(r"^\s*{PAIR}(?:\s*,\s*{PAIR})*\s*$")).expect("the pattern reads")
    });
    ALONE.is_match(text)
}

/// Whether a pair in `text` begins with the number of an input. One that goes on from a letter, a dot or a
/// colon is the end of something longer, an address or a time.
fn names_an_input(text: &str, inputs: &[Input]) -> bool {
    static NUMBERS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"([\w.:]*?)\b([1-9]\d*):[1-9]").expect("the pattern reads"));
    NUMBERS.captures_iter(text).any(|pair| {
        pair[1].is_empty()
            && pair[2]
                .parse()
                .is_ok_and(|n: usize| (1 ..= inputs.len()).contains(&n))
    })
}

/// Refuses a bracket with a quoted text in it and a pair of an input beside that, which no piece of prose
/// holds whole.
///
/// # Errors
/// The bracket.
fn split_places(answer: &str, pieces: &[Piece<'_>], inputs: &[Input]) -> Result<(), String> {
    // The answer with a mark for each byte of a quoted text, so a place in it is one in the answer.
    let bare: String = pieces
        .iter()
        .map(|piece| {
            match piece {
                Piece::Prose(text) => (*text).to_string(),
                Piece::Quoted {
                    marked,
                    ..
                } => "\"".repeat(marked.len()),
            }
        })
        .collect();
    match SQUARE.captures_iter(&less_ranges(&bare)).find(|square| {
        let held = &square[1];
        held.contains('"') && names_an_input(held, inputs)
    }) {
        Some(square) => {
            stands_as_a_place(&answer[square.get(0).expect("a match is there").range()])
        },
        None => Ok(()),
    }
}

/// The lines the quotes that name `place` stand on, each by the name of its input, once.
fn lines_of(place: &str, quotes: &[Quote], inputs: &[Input]) -> Option<String> {
    let mut lines: Vec<String> = Vec::new();
    for quote in quotes
        .iter()
        .filter(|quote| format!("{}:{}", quote.named.0, quote.named.1) == place)
    {
        let line = format!("{}:{}", inputs[quote.named.0 - 1].name, quote.line);
        if !lines.contains(&line) {
            lines.push(line);
        }
    }
    (!lines.is_empty()).then(|| lines.join(", "))
}
