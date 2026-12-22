//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The one request, and the key it carries.

use std::fmt;
use std::time::Duration;

use homma_api::{ONESHOT_KEY_VAR, SUMMARY_LIMIT};
use homma_tls::agent_builder;
use serde_json::json;

use crate::reply::cut_off;
use crate::{Reply, read};

/// Where the API answers. No option, variable or file has the key sent elsewhere.
pub const ADDRESS: &str = "https://api.anthropic.com";

/// The version of the API the request is written for.
const VERSION: &str = "2026-10-21";

/// The most tokens of an answer, with room for a model that thinks before it answers.
const MAX_TOKENS: u32 = 16_000;

/// How long the API is given, a minute under what the pass gives a first command.
const LIMIT: Duration = Duration::from_secs(SUMMARY_LIMIT.as_secs() - 60);

const _: () = assert!(
    LIMIT.as_secs() < SUMMARY_LIMIT.as_secs(),
    "the pass ends the command before it can say that the API did not answer"
);

/// How many characters of a line said are kept.
const LINE: usize = 200;

/// The key. It prints itself as `Key(..)` and is read by the one request alone.
pub struct Key(String);

impl Key {
    /// The key `value` holds without the space around it.
    ///
    /// # Errors
    /// What to reply where it holds none: that the question cannot be served where it is empty, and
    /// a fault where it holds what no header may, in a line that repeats nothing of it.
    pub fn of(value: &str) -> Result<Self, Reply> {
        let value = value.trim();
        if value.is_empty() {
            return Err(Reply::CannotServe(format!(
                "no key is set in {ONESHOT_KEY_VAR}"
            )));
        }
        // The client library refuses a header of any other by a text that quotes it, and an error that
        // quotes an answer writes these two in another form, in which the key is not found.
        if !value
            .bytes()
            .all(|b| b.is_ascii_graphic() && !matches!(b, b'"' | b'\\'))
        {
            return Err(Reply::Fault(format!(
                "the value of {ONESHOT_KEY_VAR} is no key: it holds a character no key has"
            )));
        }
        Ok(Self(value.to_string()))
    }

    /// `why` without the key, then its first line, then that cut to its length: a cut made first
    /// could leave the front of a key.
    fn kept_out_of(&self, why: &str) -> String {
        let without = why.replace(&self.0, "[key]");
        let line = without.lines().next().unwrap_or_default();
        line.chars().take(LINE).collect()
    }
}

impl fmt::Debug for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Key(..)")
    }
}

/// What is asked, and of which model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    /// The model's full id.
    pub model:   String,
    /// The whole system prompt.
    pub system:  String,
    /// The one user message.
    pub content: String,
}

/// Asks `question` once of the API at `address`, following no redirect.
#[must_use]
pub fn ask(address: &str, key: &Key, question: &Question) -> Reply {
    let agent = agent_builder().redirects(0).timeout(LIMIT).build();
    // The library writes this header to a logger at its debug level: the process this runs in may
    // hold none.
    let sent = agent
        .post(&format!("{address}/v1/messages"))
        .set("x-api-key", &key.0)
        .set("anthropic-version", VERSION)
        .send_json(json!({
            "model": question.model,
            "max_tokens": MAX_TOKENS,
            "system": question.system,
            "messages": [{"role": "user", "content": question.content}],
        }));
    let reply = match sent {
        Ok(answer) | Err(ureq::Error::Status(_, answer)) => {
            let status = answer.status();
            match answer.into_string() {
                Ok(body) => read(status, &body),
                Err(e) => cut_off(status, &e),
            }
        },
        Err(ureq::Error::Transport(e)) => {
            Reply::CannotServe(format!("the API did not answer: {e}"))
        },
    };
    match reply {
        Reply::Answer(text) => Reply::Answer(text),
        Reply::CannotServe(why) => Reply::CannotServe(key.kept_out_of(&why)),
        Reply::Fault(why) => Reply::Fault(key.kept_out_of(&why)),
    }
}
