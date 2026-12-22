//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What an answer of the API means.

use std::io::Write;

use homma_api::CANNOT_SERVE;
use serde::Deserialize;

/// The codes of an error that says a limit on spending is reached, the one of the account's tier and
/// the one of its contract, which have the status of a request made too soon.
const SPENT: [&str; 2] = ["enforced_spend_limit_reached", "contract_spend_limit_reached"];

/// What came of a question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reply {
    /// The model's answer, whole.
    Answer(String),
    /// Nothing answers on this key now, and why: another may be asked.
    CannotServe(String),
    /// Something is wrong that asking another would hide, and what.
    Fault(String),
}

impl Reply {
    /// The line the reply says and the status it exits with: an answer as one line of JSON, or why
    /// there is none in one line, a break in what it repeats as a space.
    #[must_use]
    pub fn line(&self) -> (String, u8) {
        let one_line = |why: &str| why.replace(['\n', '\r'], " ");
        match self {
            Self::Answer(text) => {
                let line = serde_json::json!({"is_error": false, "result": text});
                (line.to_string(), 0)
            },
            Self::CannotServe(why) => (one_line(why), CANNOT_SERVE),
            Self::Fault(why) => (one_line(why), 1),
        }
    }

    /// Says [`Self::line`], an answer's on standard output and any other's on standard error, and
    /// gives the status to exit with.
    #[must_use]
    pub fn say(&self) -> u8 {
        let (line, status) = self.line();
        if status == 0 {
            // An answer that reached nobody is none.
            return u8::from(writeln!(std::io::stdout(), "{line}").is_err());
        }
        eprintln!("{line}");
        status
    }
}

/// The parts of an error's body read.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Failure {
    error: ErrorBody,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct ErrorBody {
    message: String,
    details: Option<Details>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Details {
    error_code: Option<String>,
}

/// The parts of a message read.
#[derive(Deserialize)]
struct Message {
    stop_reason: Option<String>,
    content:     Vec<Block>,
}

#[derive(Deserialize)]
struct Block {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    text: String,
}

/// What the answer of `status` and `body` means. An error is read by its status and its code; its
/// message is said and never read, since the API may change it.
#[must_use]
pub fn read(status: u16, body: &str) -> Reply {
    if status == 200 {
        return message(body);
    }
    let error = serde_json::from_str::<Failure>(body)
        .unwrap_or_default()
        .error;
    let code = error.details.and_then(|d| d.error_code);
    meaning(
        status,
        code.as_deref(),
        format!("the API answered {status}: {}", error.message),
    )
}

/// What the answer of `status` means whose body was cut off, as `how` says.
pub(crate) fn cut_off(status: u16, how: &std::io::Error) -> Reply {
    meaning(
        status,
        None,
        format!("the API's answer of {status} was cut off: {how}"),
    )
}

/// What an answer that is no whole message means by its status and its code, said as `why`.
fn meaning(status: u16, code: Option<&str>, why: String) -> Reply {
    match status {
        // A spend limit the account set is a 400 like a request the API cannot take, and only the
        // message, which is said, tells them apart.
        400 | 402 => Reply::CannotServe(why),
        429 if code.is_some_and(|c| SPENT.contains(&c)) => Reply::CannotServe(why),
        _ => Reply::Fault(why),
    }
}

/// The text of a reply that ended its turn. One that stopped for any other reason is cut or refused.
fn message(body: &str) -> Reply {
    let message: Message = match serde_json::from_str(body) {
        Ok(m) => m,
        Err(e) => return Reply::Fault(format!("the API's answer does not read: {e}")),
    };
    if message.stop_reason.as_deref() != Some("end_turn") {
        return Reply::Fault(format!(
            "the model stopped before its answer ended: {}",
            message.stop_reason.as_deref().unwrap_or("no reason given")
        ));
    }
    let text: String = message
        .content
        .into_iter()
        .filter(|b| b.kind == "text")
        .map(|b| b.text)
        .collect();
    if text.trim().is_empty() {
        return Reply::Fault("the model's answer holds no text".to_string());
    }
    Reply::Answer(text)
}
