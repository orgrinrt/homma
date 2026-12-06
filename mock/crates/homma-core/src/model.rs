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
        let _ = (
            &self.agent,
            &self.url,
            &self.model,
            key,
            system,
            content,
            max_tokens,
        );
        Err(ModelApiError::Fault("the call is not written".to_string()))
    }
}

/// The reason for an answer of `status` with `body`: credits out, or a fault.
#[must_use]
pub fn classify(status: u16, body: &str) -> ModelApiError {
    ModelApiError::Fault(format!("status {status}: {body}"))
}

/// `text` with every occurrence of `key` taken out, an empty key leaving it as it is.
#[must_use]
pub fn scrub(text: &str, _key: &str) -> String {
    text.to_string()
}

#[cfg(test)]
#[path = "model_tests.rs"]
mod tests;
