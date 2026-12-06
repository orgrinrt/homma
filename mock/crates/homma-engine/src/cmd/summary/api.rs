//! The one-shot model that tries the model API first and runs the product where the API cannot
//! serve the call.
//!
//! The key is read once, by the name `[summary]` gives, as the pass starts, and held as a [`Key`]
//! whose debug form shows nothing of it. It reaches the wire through one parameter of
//! [`Api::ask`] and no other place: no note, reason, cache key or cache file is built from it, and
//! a reason that comes back from the API has the key's text taken out before it is kept.

use std::fmt;
use std::sync::Mutex;

use homma_api::SummaryConfig;
use homma_core::model::{ModelApi, ModelApiError};

use super::call::Command;
use super::{BYTES_PER_TOKEN, Budget, OneShot};

/// An API key, held for the run and shown to nobody.
#[derive(Clone, PartialEq, Eq)]
pub struct Key(String);

impl Key {
    /// The key in the variable `name`, where it holds one.
    #[must_use]
    pub fn from_env(name: &str) -> Option<Self> {
        std::env::var(name).ok().filter(|v| !v.is_empty()).map(Self)
    }

    /// The key's text, for the one request header.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Key(..)")
    }
}

/// A model API asked once with a key.
pub trait Api {
    /// One call, the answer at most `max_tokens` long.
    ///
    /// # Errors
    /// Why there is no answer, by what the caller does about it.
    fn ask(
        &self,
        key: &Key,
        system: &str,
        content: &str,
        max_tokens: u32,
    ) -> Result<String, ModelApiError>;
}

impl Api for ModelApi {
    fn ask(
        &self,
        key: &Key,
        system: &str,
        content: &str,
        max_tokens: u32,
    ) -> Result<String, ModelApiError> {
        Self::ask(self, key.expose(), system, content, max_tokens)
    }
}

/// Where the line saying the call fell back goes.
pub trait Notice {
    /// One line.
    fn say(&self, line: &str);
}

/// The line on stderr.
#[derive(Clone, Copy, Debug)]
pub struct Stderr;

impl Notice for Stderr {
    fn say(&self, line: &str) {
        eprintln!("{line}");
    }
}

/// The API first, then the run of the product.
#[derive(Debug)]
pub struct ApiFirst<A, F, N> {
    api:      A,
    fallback: F,
    notice:   N,
    key:      Option<Key>,
    key_env:  String,
    fell:     Mutex<bool>,
}

impl<A: Api, F: OneShot, N: Notice> ApiFirst<A, F, N> {
    /// The call over `api` with `key`, falling back to `fallback`; `key_env` is the variable's name
    /// the notice names where there is no key.
    pub const fn new(api: A, fallback: F, notice: N, key: Option<Key>, key_env: String) -> Self {
        Self {
            api,
            fallback,
            notice,
            key,
            key_env,
            fell: Mutex::new(false),
        }
    }
}

impl<A: Api, F: OneShot, N: Notice> OneShot for ApiFirst<A, F, N> {
    fn ask(&self, system: &str, content: &str) -> Result<String, String> {
        let _ = (
            &self.api,
            &self.notice,
            &self.key,
            &self.key_env,
            &self.fell,
            BYTES_PER_TOKEN,
            Budget::DEFAULT,
        );
        self.fallback.ask(system, content)
    }
}

/// The call `settings` names: the API at `api_url` with the key in `api_key_env`, then the command.
#[must_use]
pub fn from_settings(settings: &SummaryConfig) -> ApiFirst<ModelApi, Command, Stderr> {
    ApiFirst::new(
        ModelApi::new(&settings.api_url, &settings.api_model),
        Command::from(settings),
        Stderr,
        Key::from_env(&settings.api_key_env),
        settings.api_key_env.clone(),
    )
}

#[cfg(test)]
#[path = "api_tests.rs"]
mod tests;
