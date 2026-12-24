//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A line an answer says in words, which stands but for a number that is known to be wrong.
//!
//! The words are read in the forms the pattern names and no others: what tells a line from a count in
//! any other is the sentence.

use std::sync::LazyLock;

use regex::Regex;

use super::{PAIR, Quote, on_one_line};

/// `line` and a number or a range of them, `lines` and a list, and `L3`, each on one line.
static WORDS: LazyLock<Regex> = LazyLock::new(|| {
    let gap = r"[^\S\n]";
    let number = format!(
        r"(?:#{gap}*|no\.{gap}*|number{gap}+)?(?:\d+(?:\b|_)|`\d+`|\*\*\d+\*\*|\*\d+\*|_\d+_)"
    );
    let dash = r"[-\u{2013}\u{2014}]";
    let places = format!(r"(?:{gap}*{})?{gap}*", places());
    let range = format!(r"{places}(?:{dash}|/|\b(?:to|through)\b){gap}*");
    let list = format!(r"{places}(?:{dash}|[/,&]|,?{gap}*\b(?:to|through|and|or)\b){gap}*");
    Regex::new(&format!(
        r"(?i:(?:\b|_)lines{gap}+{number}(?:{list}{number})*|(?:\b|_)line{gap}+{number}(?:{range}{number})*)|(?<short>L\d+(?:{gap}*{dash}{gap}*L?\d+)*(?:\b|_))"
    ))
    .expect("the pattern reads")
});

/// The places of a bracket as they are asked for.
static PLACES: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&places()).expect("the pattern reads"));

fn places() -> String {
    format!(r"\[\s*{PAIR}(?:\s*,\s*{PAIR})*\s*\]")
}

/// Refuses `prose` that says a line in words by a number a quote was named on and does not stand on, the
/// place of which is printed corrected beside them. Words that a quote holds are its text's own.
///
/// # Errors
/// The words.
pub(super) fn miscounted(prose: &str, quotes: &[Quote]) -> Result<(), String> {
    let wrong = |line: usize| {
        quotes
            .iter()
            .any(|quote| quote.named.1 == line && quote.line != line)
            && quotes.iter().all(|quote| quote.line != line)
    };
    for found in WORDS.captures_iter(prose) {
        let words = found.get(0).expect("a match is there");
        let (before, after) = (&prose[.. words.start()], &prose[words.end() ..]);
        // `other.rs#L3` is a line of another file, and `x-L3` a name.
        let onto = found.name("short").is_some()
            && !before.is_empty()
            && !before.ends_with(|c: char| c.is_whitespace() || "([`*_'\u{2018}".contains(c));
        let goes_on = after
            .strip_prefix([',', '.'])
            .is_some_and(|after| after.starts_with(|c: char| c.is_ascii_digit()));
        if onto || goes_on {
            continue;
        }
        let words = plain(&PLACES.replace_all(words.as_str(), " "));
        let numbers = words.split(|c: char| !c.is_ascii_digit());
        if numbers.filter_map(|number| number.parse().ok()).any(wrong)
            && !quotes
                .iter()
                .any(|quote| holds_words(&plain(&quote.text), &words))
        {
            return Err(format!(
                "the answer is refused: it says `{words}`, and what it quotes there stands on another line"
            ));
        }
    }
    Ok(())
}

/// `text` on one line, less the marks of a code span and of bold.
fn plain(text: &str) -> String {
    on_one_line(&text.replace(['`', '*', '_'], ""))
}

/// Whether `text` holds `words`, which end with a number, in any case, and neither begins nor ends inside a
/// longer word.
fn holds_words(text: &str, words: &str) -> bool {
    let (text, words) = (text.to_lowercase(), words.to_lowercase());
    text.match_indices(&words).any(|(at, _)| {
        !text[.. at].ends_with(char::is_alphanumeric)
            && !text[at + words.len() ..].starts_with(char::is_alphanumeric)
    })
}
