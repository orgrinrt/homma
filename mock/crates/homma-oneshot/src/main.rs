//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma-oneshot --model <id> --system-prompt-file <path>`, the content on standard input.

use std::process::ExitCode;

use homma_api::ONESHOT_KEY_VAR;
use homma_oneshot::{ADDRESS, Key, Question, Reply, ask};

/// The exit status of a question that cannot be served: a service that is not available.
const CANNOT_SERVE: u8 = 69;

fn main() -> ExitCode {
    // `std::env::args` panics at one that is not text
    let args: Result<Vec<String>, _> = std::env::args_os()
        .skip(1)
        .map(|arg| {
            arg.into_string()
                .map_err(|arg| format!("`{}` is not text", arg.display()))
        })
        .collect();
    let reply = args
        .and_then(question)
        .map_or_else(Reply::Fault, |question| {
            let value = std::env::var_os(ONESHOT_KEY_VAR).unwrap_or_default();
            Key::of(&value.to_string_lossy())
                .map_or_else(|none| none, |key| ask(ADDRESS, &key, &question))
        });
    match reply {
        Reply::Answer(text) => {
            println!("{}", serde_json::json!({"is_error": false, "result": text}));
            ExitCode::SUCCESS
        },
        Reply::CannotServe(why) => {
            say(&why);
            ExitCode::from(CANNOT_SERVE)
        },
        Reply::Fault(why) => {
            say(&why);
            ExitCode::FAILURE
        },
    }
}

/// Says `why` on standard error in one line, a break in what it repeats as a space.
fn say(why: &str) {
    eprintln!("{}", why.replace(['\n', '\r'], " "));
}

/// The question the arguments and standard input give, or why they give none.
fn question(args: Vec<String>) -> Result<Question, String> {
    let mut args = args.into_iter();
    let (mut model, mut prompt) = (None, None);
    while let Some(arg) = args.next() {
        let taken = match arg.as_str() {
            "--model" => &mut model,
            "--system-prompt-file" => &mut prompt,
            _ => return Err(format!("`{arg}` is no argument of homma-oneshot")),
        };
        *taken = Some(
            args.next()
                .ok_or_else(|| format!("`{arg}` takes a value"))?,
        );
    }
    let model = model.ok_or("`--model` is not given")?;
    let prompt = prompt.ok_or("`--system-prompt-file` is not given")?;
    let system = std::fs::read_to_string(&prompt).map_err(|e| format!("`{prompt}`: {e}"))?;
    let content = std::io::read_to_string(std::io::stdin())
        .map_err(|e| format!("standard input does not read: {e}"))?;
    if content.trim().is_empty() {
        return Err("standard input holds no content".to_string());
    }
    Ok(Question {
        model,
        system,
        content,
    })
}
