//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! One call of a model API: a system prompt and a content in, the answer's text or why there is
//! none out, with the reasons told apart by what the caller does about them.
//!
//! The key is a parameter of the call and goes into one request header. Every reason this module
//! makes has the key's text taken out of it by [`scrub`] before it leaves, so a caller that prints
//! a reason prints no key.

use std::fmt;
use std::time::Duration;

use serde::Deserialize;

use crate::tls::Agent;

/// How long one call may take, the connection and the answer together.
pub const TIMEOUT: Duration = Duration::from_secs(300);

/// How many characters of the API's words a reason keeps.
pub const REASON: usize = 200;

/// Why a call has no answer, by what the caller does about it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModelApiError {
    /// The API says the credits are out: another place may serve the call.
    CreditsOut(String),
    /// The host could not be reached: another place may serve the call.
    Unreachable(String),
    /// Any other answer: a fault to report, which no other place is asked to cover.
    Fault(String),
}

impl fmt::Display for ModelApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CreditsOut(s) | Self::Unreachable(s) | Self::Fault(s) => f.write_str(s),
        }
    }
}

impl std::error::Error for ModelApiError {}

/// The model API at one address, asking one model.
#[derive(Clone, Debug)]
pub struct ModelApi {
    agent: Agent,
    url:   String,
    model: String,
}

impl ModelApi {
    /// The API at `url`, asked for `model`.
    #[must_use]
    pub fn new(url: &str, model: &str) -> Self {
        Self {
            agent: crate::tls::agent_builder().timeout(TIMEOUT).build(),
            url:   url.trim_end_matches('/').to_string(),
            model: model.to_string(),
        }
    }

    /// One call with `key`, the answer at most `max_tokens` long.
    ///
    /// # Errors
    /// Why there is no answer, by [`ModelApiError`].
    pub fn ask(
        &self,
        key: &str,
        system: &str,
        content: &str,
        max_tokens: u32,
    ) -> Result<String, ModelApiError> {
        let body = serde_json::json!({
            "model": self.model,
            "max_tokens": max_tokens,
            "system": system,
            "messages": [{"role": "user", "content": content}],
        });
        let sent = self
            .agent
            .post(&format!("{}/v1/messages", self.url))
            .set("x-api-key", key)
            .set("anthropic-version", VERSION)
            .send_json(body);
        let result = match sent {
            Ok(resp) => text_of(&resp.into_string().unwrap_or_default()),
            Err(ureq::Error::Status(code, resp)) => {
                Err(classify(code, &resp.into_string().unwrap_or_default()))
            },
            Err(ureq::Error::Transport(t)) => {
                Err(ModelApiError::Unreachable(format!(
                    "the API could not be reached: {t}"
                )))
            },
        };
        result.map_err(|e| e.without(key))
    }
}

/// The API version every request names.
const VERSION: &str = "2023-06-01";

/// The part of an answer read: its blocks.
#[derive(Deserialize)]
struct Reply {
    content: Vec<Block>,
}

#[derive(Deserialize)]
struct Block {
    #[serde(rename = "type")]
    kind: String,
    text: Option<String>,
}

/// The part of an error answer read: the kind and the words.
#[derive(Deserialize)]
struct Failure {
    error: Detail,
}

#[derive(Deserialize)]
struct Detail {
    #[serde(rename = "type")]
    kind:    String,
    message: String,
}

/// The text blocks of a good answer joined, or a fault where it is not of the shape.
fn text_of(body: &str) -> Result<String, ModelApiError> {
    let reply: Reply = serde_json::from_str(body).map_err(|_| {
        ModelApiError::Fault(format!(
            "the API's answer was not of the shape: {}",
            one_line(body)
        ))
    })?;
    Ok(reply
        .content
        .iter()
        .filter(|b| b.kind == "text")
        .filter_map(|b| b.text.as_deref())
        .collect())
}

/// The reason for an answer of `status` with `body`: credits out where the API says so, else a
/// fault. A 402 carrying a `billing_error` and a 400 whose message says the credit balance is too
/// low are the credits out; every other status is a fault.
#[must_use]
pub fn classify(status: u16, body: &str) -> ModelApiError {
    let Ok(Failure {
        error,
    }) = serde_json::from_str(body)
    else {
        return ModelApiError::Fault(format!("{status}: {}", one_line(body)));
    };
    let reason = format!("{status} {}: {}", error.kind, one_line(&error.message));
    let low = error.message.to_ascii_lowercase();
    if error.kind == "billing_error" || (status == 400 && low.contains("credit balance is too low"))
    {
        ModelApiError::CreditsOut(reason)
    } else {
        ModelApiError::Fault(reason)
    }
}

/// `text` as one line of at most [`REASON`] characters.
fn one_line(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(REASON)
        .collect()
}

/// `text` with every occurrence of `key` taken out, an empty key leaving it as it is.
#[must_use]
pub fn scrub(text: &str, key: &str) -> String {
    if key.is_empty() {
        return text.to_string();
    }
    text.replace(key, "[key]")
}

impl ModelApiError {
    /// The error with the key's text taken out of its reason.
    #[must_use]
    pub fn without(self, key: &str) -> Self {
        match self {
            Self::CreditsOut(s) => Self::CreditsOut(scrub(&s, key)),
            Self::Unreachable(s) => Self::Unreachable(scrub(&s, key)),
            Self::Fault(s) => Self::Fault(scrub(&s, key)),
        }
    }
}

#[cfg(test)]
#[path = "model_tests.rs"]
mod tests;
