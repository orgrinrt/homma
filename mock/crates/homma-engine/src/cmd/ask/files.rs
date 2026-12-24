//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma ask --of <path>`: a question answered over files and kept rests by quotes, each checked
//! against its input before anything of the answer is printed.

use std::path::Path;

use super::cache::{self, Asker, Cache};
use crate::cmd::more::store::Store;
use crate::cmd::read::text_of;
use crate::cmd::summary::{BYTES_PER_TOKEN, Budget, OneShot, parts, version_of};

#[path = "check.rs"]
mod check;
use check::{Quote, held, printed};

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
it rests on as `[<input>:<line>]`, that way alone: never write the name of a text with a line of it, \
never the number of such a line in words, and never two numbers, or a file and a number, with a colon \
between them in brackets for anything else. Put between double \
quotes only what a text says word for word, on one line of it and with no double quote inside, each \
letter as it is there and the full stop or comma of your own sentence after the mark that closes them, and \
use double quotes for nothing else, an inch or a title among them. Write no list of quotes after the answer. \
Where the texts do not answer the question write no quote and \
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

/// The version of the check below. A kept answer was checked when it was made and is printed as it is, so
/// one is of the key of each: a check that refuses more is another.
const CHECK: &str = "4";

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

/// An answer, and whether it was kept from before.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answered {
    pub text:     String,
    pub kept:     bool,
    /// Why it could not be kept.
    pub not_kept: Option<String>,
}

fn rules_version() -> String {
    version_of(&[QUOTES, ANSWER, ANSWER_ENDS, PART, CHECK])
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
        if !said.trim_end_matches('.').eq_ignore_ascii_case("none") {
            quotes.extend(held(said, inputs)?);
        }
    }
    Ok(quotes)
}
