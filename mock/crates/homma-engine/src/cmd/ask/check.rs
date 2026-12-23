//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The check of an answer over files: every quote above it, and the whole of the answer below them, is
//! held by the inputs before anything of it is printed.

use std::sync::LazyLock;

use regex::Regex;

use super::{Input, NOT_HELD};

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
    let lines: Vec<&str> = said.trim().lines().collect();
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
            Piece::Prose(text) => told.push_str(&with_places(text, &quotes, inputs)?),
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
    answer["Answer:".len() ..]
        .trim_start()
        .strip_prefix(NOT_HELD)
        .is_some_and(|rest| !rest.starts_with(char::is_alphanumeric))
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
    // Marks that may close around a name, then a line after it, or a line before it.
    let after = r##"[`*_'"\u{2019}\u{201c}\u{201d}\u{ab}\u{bb})\]>]*(?:[:\u{ff1a}]\s*L\d+|[:\u{ff1a}]\d+|#L\d+|(?:['\u{2019}]s)?(?:\s*[,:(]\s*|\s+)(?:(?:at|on)\s+)?lines?\s+\d+)"##;
    let before = r##"\blines?\s+\d+(?:\s*(?:-|\u{2013}|to|and|,)\s*\d+)*\s+(?:of|in)\s+[`*_'"\u{201c}\u{ab}(\[<]*(?:[^\s`*'"]*/)?"##;
    let named = Regex::new(&format!(
        r"(?i)(?<name>{names}){after}|{before}(?:{names})\b"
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
    for found in named.captures_iter(answer) {
        let whole = found.get(0).expect("a match is there");
        let longer = found.name("name").is_some_and(|name| {
            answer[.. name.start()]
                .trim_end_matches(['_', '-', '.'])
                .ends_with(char::is_alphanumeric)
        });
        let in_a_quote = quoted
            .iter()
            .any(|quote| quote.start <= whole.start() && whole.end() <= quote.end);
        if !longer && !in_a_quote {
            return stands_as_a_place(whole.as_str());
        }
    }
    Ok(())
}
