//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What `homma oneshot` does with the two values its line gives.

use std::path::Path;

use homma_api::ONESHOT_KEY_VAR;

use crate::{ADDRESS, Key, Question, Reply, ask};

/// Asks the model `model` the content on standard input, under the system prompt in the file at
/// `prompt`, on the key of the environment.
///
/// The key is read after the question, so a question that does not read is said whether or not there is
/// one.
#[must_use]
pub fn answer(model: &str, prompt: &Path) -> Reply {
    question(model, prompt).map_or_else(Reply::Fault, |question| {
        let value = std::env::var_os(ONESHOT_KEY_VAR).unwrap_or_default();
        Key::of(&value.to_string_lossy())
            .map_or_else(|none| none, |key| ask(ADDRESS, &key, &question))
    })
}

/// The question the two values and standard input give, or why they give none.
fn question(model: &str, prompt: &Path) -> Result<Question, String> {
    let system =
        std::fs::read_to_string(prompt).map_err(|e| format!("`{}`: {e}", prompt.display()))?;
    let content = std::io::read_to_string(std::io::stdin())
        .map_err(|e| format!("standard input does not read: {e}"))?;
    if content.trim().is_empty() {
        return Err("standard input holds no content".to_string());
    }
    Ok(Question {
        model: model.to_string(),
        system,
        content,
    })
}
