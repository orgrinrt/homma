//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma ask --of <path>`: a question answered over files and kept rests by quotes, each checked
//! against its input before anything of the answer is printed.

use std::path::Path;
use std::sync::LazyLock;

use regex::{Captures, Regex};

use super::cache::{self, Asker, Cache};
use crate::cmd::more::store::Store;
use crate::cmd::read::text_of;
use crate::cmd::summary::{BYTES_PER_TOKEN, Budget, OneShot, parts, version_of};

#[cfg(test)]
#[path = "files_tests.rs"]
mod tests;

/// How every quote is written, by the call that answers and by one that reads a part.
const QUOTES: &str = "\
A quote is one line of your answer: `- `, the number of the input, a colon, the number of the line in \
it, a colon, and then a piece of that line copied exactly, character for character, with nothing left \
out, changed or put around it. Quote no more of the line than bears on the question.
";

/// The rules of the call that answers.
const ANSWER: &str = "\
You answer one question from texts the reader will not see. You have no tools and no other context: \
only these rules, the question after them, and the texts, which arrive as the user message. Each text \
is headed `=== input <number>: <name> ===`, and either every line of it starts with its line number \
and a tab, or only the lines that bear on the question are given, already in the form of quotes.

Write first the quotes your answer rests on, and nothing else before it.
";

const ANSWER_ENDS: &str = "\
Then a line that starts `Answer:` and the answer, in a few sentences, naming after each claim the quotes \
it rests on as `[<input>:<line>]`. Put between double quotes only what a text says word for word, and \
use double quotes for nothing else. Where the texts do not answer the question write no quote and \
start the answer `Answer: not in the files`, and say what they hold instead. Never add what the texts \
do not say.

The question:
";

/// The rules of the call that reads a part of inputs that do not fit one call.
const PART: &str = "\
You find what bears on one question in a part of some texts, for somebody who will answer it from what \
you find and will not see the texts. You have no tools and no other context: only these rules, the \
question after them, and the part, which arrives as the user message. Each text is headed `=== input \
<number>: <name> ===` and every line of it starts with its line number and a tab.

Write one quote for each place that bears on the question, in order, and nothing else. Where nothing \
does, write the one line `none`.
";

/// What an answer with no quote opens with.
const NOT_HELD: &str = "not in the files";

/// One text a question is asked over, by the name it is printed under.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Input {
    pub name: String,
    pub text: String,
}

impl Input {
    /// The file at `path`.
    ///
    /// # Errors
    /// It cannot be read as text, in a line.
    pub fn file(path: &str) -> Result<Self, String> {
        text_of(path).map(|text| {
            Self {
                name: path.to_string(),
                text,
            }
        })
    }

    /// The rest the frame kept under `n` in the workspace at `root`.
    ///
    /// # Errors
    /// Nothing is kept under it, in a line.
    pub fn kept(root: &Path, n: u64) -> Result<Self, String> {
        match Store::of_workspace(root).and_then(|store| store.kept(n)) {
            Ok(Some(text)) => {
                Ok(Self {
                    name: format!("kept {n}"),
                    text,
                })
            },
            Ok(None) => Err(format!("nothing is kept under {n}")),
            Err(why) => Err(format!("nothing is kept under {n}: {why}")),
        }
    }

    /// The line that holds `quote`: `named` where it does, else the nearest one that does.
    fn holds(&self, named: usize, quote: &str) -> Option<usize> {
        self.text
            .lines()
            .enumerate()
            .filter(|(_, line)| line.contains(quote))
            .map(|(at, _)| at + 1)
            .min_by_key(|at| at.abs_diff(named))
    }
}

/// A quote its input holds.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Quote {
    /// The number of its input, from one, and the line the model named.
    named: (usize, usize),
    /// The line that holds it.
    line:  usize,
    text:  String,
}

/// An answer, and whether it was kept from before.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answered {
    pub text:     String,
    pub kept:     bool,
    /// Why it could not be kept.
    pub not_kept: Option<String>,
}

fn rules_version() -> String {
    version_of(&[QUOTES, ANSWER, ANSWER_ENDS, PART])
}

/// Answer `question` over `inputs` through `model`, or print again what `cache` holds.
///
/// # Errors
/// Why there is no answer, in a line: the inputs are empty, a call failed, or an answer rests on what
/// no input holds.
pub fn answer<M: OneShot>(
    model: &M,
    asker: Asker<'_>,
    cache: &Cache,
    question: &str,
    inputs: &[Input],
) -> Result<Answered, String> {
    if inputs.iter().all(|input| input.text.trim().is_empty()) {
        return Err("every input is empty, so there was nothing to answer from".to_string());
    }
    let digests: Vec<String> = inputs
        .iter()
        .map(|input| blake3::hash(input.text.as_bytes()).to_hex().to_string())
        .collect();
    let named: Vec<&str> = inputs
        .iter()
        .zip(&digests)
        .flat_map(|(input, digest)| [input.name.as_str(), digest.as_str()])
        .collect();
    let key = cache::answer_key(question, &rules_version(), asker, &named);
    if let Some(text) = cache.answer(&key) {
        return Ok(Answered {
            text,
            kept: true,
            not_kept: None,
        });
    }
    let text = made(model, &Budget::DEFAULT, question, inputs)?;
    Ok(Answered {
        not_kept: cache.keep_answer(&key, &text).err(),
        text,
        kept: false,
    })
}

/// The answer as it is printed, each quote and place by the name of its input.
fn made<M: OneShot>(
    model: &M,
    budget: &Budget,
    question: &str,
    inputs: &[Input],
) -> Result<String, String> {
    let system = format!("{ANSWER}{QUOTES}{ANSWER_ENDS}{question}\n");
    if system.len() > budget.system.saturating_mul(BYTES_PER_TOKEN) {
        return Err("the question is over what a call's rules may take".to_string());
    }
    let room = budget.part_bytes(system.len());
    let whole: String = inputs
        .iter()
        .enumerate()
        .map(|(at, input)| headed(at, input, &numbered(&input.text)))
        .collect();
    let content = if whole.len() <= room {
        whole
    } else {
        let quotes = of_parts(model, budget, question, inputs)?;
        if quotes.is_empty() {
            return Ok(format!(
                "Answer: {NOT_HELD}: no part of them bears on the question."
            ));
        }
        let content: String = inputs
            .iter()
            .enumerate()
            .filter_map(|(at, input)| {
                let of: String = quotes
                    .iter()
                    .filter(|quote| quote.named.0 == at + 1)
                    .map(|quote| format!("- {}:{}: {}\n", at + 1, quote.line, quote.text))
                    .collect();
                (!of.is_empty()).then(|| headed(at, input, &of))
            })
            .collect();
        if content.len() > room {
            return Err(format!(
                "what bears on the question is {} bytes of quotes, over the {room} one call takes; ask \
                 over fewer files, or a narrower question",
                content.len()
            ));
        }
        content
    };
    let said = model
        .ask(&system, &content)
        .map_err(|why| format!("the answering call failed: {why}"))?;
    printed(&said, inputs)
}

fn headed(at: usize, input: &Input, body: &str) -> String {
    format!("=== input {}: {} ===\n{body}", at + 1, input.name)
}

fn numbered(text: &str) -> String {
    parts::cut(text, usize::MAX)
        .into_iter()
        .map(|part| part.body)
        .collect()
}

/// The quotes that bear on `question`, asked of `inputs` a part at a time and each held.
fn of_parts<M: OneShot>(
    model: &M,
    budget: &Budget,
    question: &str,
    inputs: &[Input],
) -> Result<Vec<Quote>, String> {
    let system = format!("{PART}{QUOTES}\nThe question:\n{question}\n");
    let room = budget.part_bytes(system.len());
    let mut calls: Vec<String> = Vec::new();
    for (at, input) in inputs.iter().enumerate() {
        let head = headed(at, input, "");
        for part in parts::cut(&input.text, room.saturating_sub(head.len())) {
            let part = format!("{head}{}", part.body);
            match calls.last_mut() {
                Some(open) if open.len() + part.len() <= room => open.push_str(&part),
                _ => calls.push(part),
            }
        }
    }
    let many = calls.len();
    let mut quotes = Vec::new();
    for (at, call) in calls.iter().enumerate() {
        let said = model
            .ask(&system, call)
            .map_err(|why| format!("the call for part {} of {many} failed: {why}", at + 1))?;
        let said = said.trim();
        if said.is_empty() {
            return Err(format!(
                "the answer for part {} of {many} was empty",
                at + 1
            ));
        }
        if said != "none" {
            quotes.extend(held(said, inputs)?);
        }
    }
    Ok(quotes)
}

/// The quotes of `lines`, a quote each, blank ones left out.
///
/// # Errors
/// A line that is no quote, or a quote its input does not hold, named.
fn held(lines: &str, inputs: &[Input]) -> Result<Vec<Quote>, String> {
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

/// `said` as it is printed, once every quote and every place in it is held.
///
/// # Errors
/// What of it is not, in a line.
fn printed(said: &str, inputs: &[Input]) -> Result<String, String> {
    static PLACES: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\[(\d+:[^\]]*)\]").expect("the pattern of a place reads"));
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
    if quotes.is_empty()
        && !answer["Answer:".len() ..]
            .trim_start()
            .starts_with(NOT_HELD)
    {
        return Err("the answer is refused: it rests on no quote".to_string());
    }
    for quote in between_quotes(answer)? {
        if !inputs.iter().any(|input| input.holds(1, quote).is_some()) {
            return Err(format!(
                "the answer is refused: it says `{quote}` between double quotes, which no input holds"
            ));
        }
    }
    let mut wrong = None;
    let answer = PLACES.replace_all(answer, |found: &Captures<'_>| {
        let places: Vec<String> = found[1]
            .split(',')
            .map(str::trim)
            .map(|place| {
                let quote = quotes
                    .iter()
                    .find(|quote| format!("{}:{}", quote.named.0, quote.named.1) == place);
                match quote {
                    Some(quote) => format!("{}:{}", inputs[quote.named.0 - 1].name, quote.line),
                    None => {
                        wrong.get_or_insert_with(|| place.to_string());
                        String::new()
                    },
                }
            })
            .collect();
        format!("[{}]", places.join(", "))
    });
    if let Some(place) = wrong {
        return Err(format!(
            "the answer is refused: it rests on `{place}`, a place it quotes nothing of"
        ));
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
    out.push_str(&answer);
    Ok(out)
}

/// What stands between double quotes in `answer`, straight or curled, white space at its ends left
/// out.
///
/// # Errors
/// One is opened and not closed, so what it holds cannot be told.
fn between_quotes(answer: &str) -> Result<Vec<&str>, String> {
    let pieces: Vec<&str> = answer.split(['"', '\u{201c}', '\u{201d}']).collect();
    if pieces.len().is_multiple_of(2) {
        return Err(
            "the answer is refused: it opens a double quote and does not close it".to_string(),
        );
    }
    Ok(pieces
        .into_iter()
        .skip(1)
        .step_by(2)
        .map(str::trim)
        .filter(|quote| !quote.is_empty())
        .collect())
}
