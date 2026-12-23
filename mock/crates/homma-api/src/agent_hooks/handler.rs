//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The host's own fields of a handler, as a hook row of either place carries
//! them onto its registration, and the failure rule among them.

use std::collections::BTreeMap;

use super::InvalidAgentHooks;

/// The host's own fields of a handler a row carries onto its registration as
/// they are.
pub const HANDLER_FIELDS: &[&str] = &["async", LIMIT, "asyncRewake", "rewakeSummary", FAILURE_RULE];

/// The field that says how many seconds the host gives a hook.
pub(super) const LIMIT: &str = "timeout";

/// The field that says what the host makes of a call whose hook failed.
pub const FAILURE_RULE: &str = "onFailure";

/// The two words the host takes for it: the call goes on, or it is refused.
pub const FAILURE_WORDS: [&str; 2] = ["continue", BLOCKS];

/// The word under which a hook that fails refuses the call.
pub(super) const BLOCKS: &str = "block";

/// The fields that have the host start a hook and not wait for it, under which it reads no failure.
const UNWAITED: [&str; 2] = ["async", "asyncRewake"];

/// The value of one handler field, as the row wrote it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum HandlerValue {
    /// A flag.
    Flag(bool),
    /// An integer.
    Number(i64),
    /// A text.
    Text(String),
}

/// The handler fields of one row. Built through [`Handler::new`] and nowhere
/// else, its read from a file among it, so a field the host does not have, a
/// limit that is none, or a failure rule it would not hold the row to, is in no
/// row.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
#[serde(transparent)]
pub struct Handler(BTreeMap<String, HandlerValue>);

impl Handler {
    /// The fields `fields`, or why no row can carry them.
    pub fn new(fields: BTreeMap<String, HandlerValue>) -> Result<Self, InvalidAgentHooks> {
        if let Some(f) = fields
            .keys()
            .find(|f| !HANDLER_FIELDS.contains(&f.as_str()))
        {
            return Err(InvalidAgentHooks::HandlerField(f.clone()));
        }
        if fields
            .get(LIMIT)
            .is_some_and(|limit| !matches!(limit, HandlerValue::Number(n) if *n > 0))
        {
            return Err(InvalidAgentHooks::NoLimit);
        }
        if let Some(rule) = fields.get(FAILURE_RULE) {
            if !matches!(rule, HandlerValue::Text(word) if FAILURE_WORDS.contains(&word.as_str())) {
                return Err(InvalidAgentHooks::FailureWord);
            }
        }
        let handler = Self(fields);
        if handler.blocks() {
            if let Some(field) = UNWAITED.into_iter().find(|f| {
                handler
                    .get(f)
                    .is_some_and(|v| *v != HandlerValue::Flag(false))
            }) {
                return Err(InvalidAgentHooks::BlocksUnwaited(field));
            }
        }
        Ok(handler)
    }

    /// Whether they say that a hook that fails refuses the call.
    pub fn blocks(&self) -> bool {
        matches!(self.get(FAILURE_RULE), Some(HandlerValue::Text(word)) if word == BLOCKS)
    }

    /// The value of the field `field`, where the row gives it.
    pub fn get(&self, field: &str) -> Option<&HandlerValue> {
        self.0.get(field)
    }

    /// Whether the row gives none.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Every field and its value, by name.
    pub const fn fields(&self) -> &BTreeMap<String, HandlerValue> {
        &self.0
    }
}

impl<'de> serde::Deserialize<'de> for Handler {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Self::new(BTreeMap::deserialize(d)?).map_err(serde::de::Error::custom)
    }
}
