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
        self.say_on(std::io::stdout(), std::io::stderr())
    }

    /// [`Self::say`] on `out` and `err`. An answer that `out` does not take is a fault.
    fn say_on(&self, mut out: impl Write, mut err: impl Write) -> u8 {
        let (line, status) = self.line();
        if status != 0 {
            // A line that cannot be said leaves the status to say it.
            let _ = writeln!(err, "{line}");
            return status;
        }
        match writeln!(out, "{line}").and_then(|()| out.flush()) {
            Ok(()) => 0,
            Err(e) => Self::Fault(format!("the answer could not be written: {e}")).say_on(out, err),
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A writer that fails at once, or that takes every byte and fails to pass them on.
    enum Closed {
        AtTheWrite,
        AtTheFlush,
    }

    impl Write for Closed {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            match self {
                Self::AtTheWrite => Err(std::io::ErrorKind::BrokenPipe.into()),
                Self::AtTheFlush => Ok(bytes.len()),
            }
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Err(std::io::ErrorKind::BrokenPipe.into())
        }
    }

    /// The status of `reply` said, and what each stream took.
    fn said(reply: &Reply) -> (u8, String, String) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let status = reply.say_on(&mut out, &mut err);
        let text = |bytes| String::from_utf8(bytes).unwrap();
        (status, text(out), text(err))
    }

    // Mutation: an answer on standard error, or a status of its own, is no answer to the pass; a line
    // of a failure on standard output is read as one.
    #[test]
    fn an_answer_is_on_standard_output_with_0_and_any_other_on_standard_error() {
        let answer = Reply::Answer("- line 1: \"a\"\n- line 2".into());
        let line = "{\"is_error\":false,\"result\":\"- line 1: \\\"a\\\"\\n- line 2\"}\n";
        assert_eq!(said(&answer), (0, line.into(), String::new()));
        assert_eq!(
            said(&Reply::CannotServe("no\r\nkey".into())),
            (69, String::new(), "no  key\n".into())
        );
        assert_eq!(
            said(&Reply::Fault("a\nfault".into())),
            (1, String::new(), "a fault\n".into())
        );
    }

    // Mutation: an answer that reached nobody exiting 0, or 1 with nothing said; one written and never
    // flushed taken as said.
    #[test]
    fn an_answer_that_cannot_be_written_is_a_fault_that_says_so() {
        for closed in [Closed::AtTheWrite, Closed::AtTheFlush] {
            let mut err = Vec::new();
            assert_eq!(Reply::Answer("a".into()).say_on(closed, &mut err), 1);
            let err = String::from_utf8(err).unwrap();
            assert!(
                err.starts_with("the answer could not be written: ") && err.lines().count() == 1,
                "{err}"
            );
        }
    }
}
