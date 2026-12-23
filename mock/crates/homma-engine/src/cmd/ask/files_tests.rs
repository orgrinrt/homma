//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use std::cell::RefCell;

use super::*;

fn inputs() -> [Input; 2] {
    [("one", "alpha\n beta \nalpha again\n"), ("two", "gamma\n")].map(|(name, text)| {
        Input {
            name: name.to_string(),
            text: text.to_string(),
        }
    })
}

// Mutation that fails it: the first line that holds a quote taken whatever line was named.
#[test]
fn a_quote_is_at_the_nearest_line_that_holds_it() {
    let one = &inputs()[0];
    assert_eq!(one.holds(1, "alpha"), Some(1));
    assert_eq!(one.holds(3, "alpha"), Some(3));
    assert_eq!(one.holds(99, "alpha"), Some(3));
    assert_eq!(one.holds(1, "beta"), Some(2));
    assert_eq!(one.holds(1, "alpha\n beta"), None);
    assert_eq!(one.holds(1, "gamma"), None);
}

// Mutation that fails it: a double quote left open taken for the end of the text, so what follows it is
// checked by nobody.
#[test]
fn what_an_answer_puts_between_double_quotes_is_all_found() {
    assert_eq!(
        between_quotes("a \"b\" c \u{201c} d \u{201d}."),
        Ok(vec!["b", "d"])
    );
    assert_eq!(between_quotes("none"), Ok(vec![]));
    assert!(between_quotes("a \"b\" c \"d").is_err());
}

/// A model that quotes the first line of every part and answers from the first quote it is given.
struct Reader {
    /// What it says of a part in place of its first line.
    says:  Option<&'static str>,
    calls: RefCell<Vec<(bool, String)>>,
}

impl OneShot for Reader {
    fn ask(&self, system: &str, content: &str) -> Result<String, String> {
        let part = system.starts_with(PART);
        self.calls.borrow_mut().push((part, content.to_string()));
        if !part {
            let quote = content
                .lines()
                .find(|line| line.starts_with("- "))
                .unwrap_or("- 1:1: ?");
            let place = quote[2 ..]
                .splitn(3, ':')
                .take(2)
                .collect::<Vec<_>>()
                .join(":");
            return Ok(format!("{quote}\nAnswer: it is there [{place}]."));
        }
        if let Some(says) = self.says {
            return Ok(says.to_string());
        }
        let mut lines = content.lines();
        let input = lines.next().unwrap()["=== input ".len() ..]
            .split(':')
            .next()
            .unwrap();
        let (n, text) = lines.next().unwrap().split_once('\t').unwrap();
        Ok(format!("- {input}:{n}: {text}"))
    }
}

/// Two inputs of over one call together, each line its own.
fn long() -> [Input; 2] {
    ["one", "two"].map(|name| {
        Input {
            name: name.to_string(),
            text: (1 ..= 60).map(|i| format!("{name} line {i}\n")).collect(),
        }
    })
}

/// A budget whose calls take about a thousand bytes beside the rules.
fn small() -> Budget {
    let rules = ANSWER.len() + QUOTES.len() + ANSWER_ENDS.len();
    Budget {
        system:  15_000,
        request: (rules + 1000) / BYTES_PER_TOKEN,
        reserve: 0,
    }
}

// Mutation that fails it: a part left out, one asked for with the rules of an answer, or the last call
// given lines of the inputs.
#[test]
fn inputs_over_one_call_are_read_in_parts_and_answered_from_the_quotes_alone() {
    let reader = Reader {
        says:  None,
        calls: RefCell::default(),
    };
    let inputs = long();
    let said = made(&reader, &small(), "which", &inputs).unwrap();
    let calls = reader.calls.borrow();
    let (last, parts) = calls.split_last().unwrap();
    assert!(
        parts.len() > 1 && parts.iter().all(|(part, _)| *part),
        "{}",
        parts.len()
    );
    for input in &inputs {
        for line in input.text.lines() {
            assert_eq!(
                parts
                    .iter()
                    .filter(|(_, call)| call.contains(&format!("\t{line}\n")))
                    .count(),
                1
            );
        }
    }
    assert!(!last.0 && !last.1.contains('\t'), "{last:?}");
    assert_eq!(
        last.1.lines().filter(|line| line.starts_with("- ")).count(),
        parts.len()
    );
    assert_eq!(said, "- one:1: one line 1\n\nAnswer: it is there [one:1].");
}

// Mutation that fails it: what a part gives handed on unchecked.
#[test]
fn a_part_s_false_quote_refuses_the_ask_and_parts_that_hold_nothing_answer_it() {
    let asked = |says| {
        let reader = Reader {
            says:  Some(says),
            calls: RefCell::default(),
        };
        let said = made(&reader, &small(), "which", &long());
        let only_parts = reader.calls.take().iter().all(|(part, _)| *part);
        (said, only_parts)
    };
    let (said, only_parts) = asked("- 1:1: one line 99");
    assert!(said.unwrap_err().contains("`one line 99`") && only_parts);
    let (said, only_parts) = asked("none");
    assert!(said.unwrap().starts_with("Answer: not in the files") && only_parts);
    assert!(asked("").0.is_err());
    assert!(asked("nothing here").0.is_err());
}
