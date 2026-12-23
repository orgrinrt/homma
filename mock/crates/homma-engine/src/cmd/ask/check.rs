//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The check of an answer over files: every quote above it, and the whole of the answer below them, is
//! held by the inputs before anything of it is printed.

use std::sync::LazyLock;

use regex::Regex;

use super::{Input, NOT_HELD};
use crate::cmd::more::quoted::ended_alike;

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
    split_places(&pieces, inputs)?;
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
    for found in FORMS.captures_iter(prose) {
        let whole = found.get(0).expect("a match is there");
        let Some(square) = found.name("square") else {
            if ["open", "round", "line"]
                .iter()
                .filter_map(|form| found.name(form))
                .any(|form| names_an_input(form.as_str(), inputs))
            {
                return stands_as_a_place(whole.as_str());
            }
            continue;
        };
        if !pairs_alone(square.as_str()) && !names_an_input(square.as_str(), inputs) {
            continue;
        }
        let places: Vec<String> = square
            .as_str()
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

/// Refuses `prose` that says a line in words by a number a quote was named on and does not stand on, the
/// place of which is printed corrected beside them. Words that a quote holds are its text's own.
///
/// # Errors
/// The words.
fn miscounted(prose: &str, quotes: &[Quote]) -> Result<(), String> {
    // `line` and a number or a range, `lines` and a list, `L3`. A break of the line ends a list, or an item
    // below it would be read into it.
    static WORDS: LazyLock<Regex> = LazyLock::new(|| {
        let dash = r"\u{2013}\u{2014}";
        let to_a_number = r"[\s`*_'(:#-]*(?:(?:numbers?|no|nr|from|between)\b[\s`*_'(:#.]*)?";
        let marks = r"[^\S\n]*[`*_')]*[^\S\n]*";
        let joined = r"(?:[-\u{2013}\u{2014}/&,]|,?[^\S\n]*\b(?:to|and|or|through|thru)\b)";
        Regex::new(&format!(
            r"(?i:\blines{to_a_number}\d+(?:{marks}{joined}[^\S\n]*[`*_'(]*\d+)*|\bline{to_a_number}\d+(?:[`*_']*[-{dash}/][`*_']*\d+)*)\b|\bL\d+(?:[-{dash}]L?\d+)*\b"
        ))
        .expect("the pattern reads")
    });
    static PLACES: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(r"\[\s*{PAIR}(?:\s*,\s*{PAIR})*\s*\]")).expect("the pattern reads")
    });
    let wrong = |line: usize| {
        quotes
            .iter()
            .any(|quote| quote.named.1 == line && quote.line != line)
            && quotes.iter().all(|quote| quote.line != line)
    };
    let prose = PLACES.replace_all(prose, "");
    let said = WORDS.find_iter(&prose).find(|words| {
        let numbers = words.as_str().split(|c: char| !c.is_ascii_digit());
        !prose[.. words.start()].ends_with([':', '#', '/'])
            && numbers.filter_map(|number| number.parse().ok()).any(wrong)
            && !quotes
                .iter()
                .any(|quote| holds_words(&quote.text, words.as_str()))
    });
    match said {
        Some(words) => {
            Err(format!(
                "the answer is refused: it says `{}`, and what it quotes there stands on another line",
                on_one_line(words.as_str())
            ))
        },
        None => Ok(()),
    }
}

/// Whether `text` holds `words`, which end with a number, in any case and with any marks left out of them.
fn holds_words(text: &str, words: &str) -> bool {
    let words = on_one_line(&words.replace(['`', '*', '_'], "")).to_lowercase();
    let text = on_one_line(text).to_lowercase();
    text.match_indices(&words)
        .any(|(at, _)| !text[at + words.len() ..].starts_with(|c: char| c.is_ascii_digit()))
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

/// Whether `text`, what a square bracket holds, names a file or a kept rest with a line of it.
fn names_a_file(text: &str) -> bool {
    static NAMED: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(
            r##"(?i)(?:\bkept\s+\d+|(?<name>[^\s:,;`*'"()\[\]{{}}<>#]+))(?:{AFTER_A_NAME}|\s?:\s*\d+)"##
        ))
        .expect("the pattern reads")
    });
    NAMED.captures_iter(text).any(|found| {
        found
            .name("name")
            .is_none_or(|name| is_a_file(name.as_str()))
    })
}

/// Whether `name` is one a file has: with a letter after a dot, or in the part after its last slash. What
/// follows the scheme of a link is none.
fn is_a_file(name: &str) -> bool {
    let lettered = |part: &str| part.contains(char::is_alphabetic);
    !name.starts_with("//")
        && (name
            .split('.')
            .skip(1)
            .any(|part| part.starts_with(char::is_alphabetic))
            || name
                .rsplit_once('/')
                .is_some_and(|(_, last)| lettered(last)))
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

/// Refuses a square bracket with a file and a line in it, which is how a checked place is printed, and one
/// with a quoted text in it and a pair of an input beside that. No piece of prose holds either whole where a
/// quoted text parts it.
///
/// # Errors
/// The bracket.
fn split_places(pieces: &[Piece<'_>], inputs: &[Input]) -> Result<(), String> {
    static SQUARE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\[([^\[\]]*)\]").expect("the pattern reads"));
    let bare: String = pieces
        .iter()
        .map(|piece| {
            match piece {
                Piece::Prose(text) => *text,
                Piece::Quoted {
                    ..
                } => "\"\"",
            }
        })
        .collect();
    match SQUARE.captures_iter(&bare).find(|square| {
        let held = &square[1];
        names_a_file(held) || (held.contains('"') && names_an_input(held, inputs))
    }) {
        Some(square) => stands_as_a_place(&square[0]),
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

/// Marks that may close around the name of a file, then a line of it, by each way one is written.
const AFTER_A_NAME: &str = r##"[`*_'"\u{2019}\u{201c}\u{201d}\u{ab}\u{bb})\]>]*(?:\s*[:\u{ff1a}]\s*L\d+|\s?[:\u{ff1a}][`*_]*\d+|(?:#|\s+)L\d+|(?:['\u{2019}]s)?(?:\s*[,:(\u{2013}\u{2014}-]\s*|\s+)(?:(?:at|on)\s+)?lines?\s+\d+)"##;

/// Refuses an answer, given as the `pieces` it was taken apart into, with a line of an input named by
/// that input's name, which is the form a checked place is printed in.
///
/// A name is the last part of an input's path, in any case, whatever stands before it. What lies in a
/// quoted text alone is an input's own.
///
/// # Errors
/// The place that stands there.
fn named_places(answer: &str, pieces: &[Piece<'_>], inputs: &[Input]) -> Result<(), String> {
    let mut names: Vec<String> = inputs
        .iter()
        .filter_map(|input| input.name.rsplit('/').next())
        .map(regex::escape)
        .collect();
    // The longest first, since the pattern takes the first that fits.
    names.sort_by_key(|name| std::cmp::Reverse(name.len()));
    names.dedup();
    let names = names.join("|");
    // A line before a name.
    let before = r##"\blines?\s+\d+(?:\s*(?:-|\u{2013}|to|and|,)\s*\d+)*\s+(?:of|in)\s+(?:the\s+file\s+)?[`*_'"\u{201c}\u{ab}(\[<]*(?:[^\s`*'"]*/)?"##;
    let named = Regex::new(&format!(
        r"(?i)(?<name>{names}){AFTER_A_NAME}|{before}(?:{names})\b"
    ))
    .map_err(|e| format!("the names of the inputs do not read as a pattern: {e}"))?;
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
    let mut from = 0;
    while let Some(found) = named.captures_at(answer, from) {
        let whole = found.get(0).expect("a match is there");
        let longer = found
            .name("name")
            .filter(|name| goes_on_from_a_word(&answer[.. name.start()]));
        if let Some(name) = longer {
            // Another file's name. What follows it may still be a line before one of an input's.
            from = name.end();
            continue;
        }
        if !quoted
            .iter()
            .any(|quote| quote.start <= whole.start() && whole.end() <= quote.end)
        {
            return stands_as_a_place(whole.as_str());
        }
        from = whole.end();
    }
    Ok(())
}

/// Whether a name after `before` is the end of a longer one. A letter of a script with no cases, which is
/// written with no space between words, is none of a name's.
fn goes_on_from_a_word(before: &str) -> bool {
    before
        .trim_end_matches(['_', '-', '.'])
        .ends_with(|c: char| c.is_ascii_alphanumeric() || c.is_lowercase() || c.is_uppercase())
}
