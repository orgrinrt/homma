//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What a guard's exit and output say, read as the host reads them.

/// What one guard said.
pub(super) enum Said {
    Nothing,
    Context(String),
    Ask(String),
    Refused(String),
    Rewrote,
    /// It failed as the host counts a failure, with why; its own rule says what follows.
    Failed(String),
    /// What it printed may say anything to the host and says nothing here, with why.
    Unread(String),
}

/// What a guard printed, as the host takes it.
pub(super) enum Output {
    /// Nothing, or anything that is not one object: it decides nothing.
    Text,
    /// One object, its fields to be read.
    Fields(serde_json::Value),
    /// One object of a shape the host does not take, with what is wrong with it.
    Misshapen(serde_json::Value, String),
    /// What sets out to be an object and does not parse here, with why. The host's reader takes
    /// some that this one does not, a text cut within a character among them.
    Unparsed(String),
}

/// The fields of a guard's object that hold text, by the level they are at.
const TEXTS: [(&str, &[&str]); 2] = [
    ("", &[
        "stopReason",
        "decision",
        "reason",
        "systemMessage",
        "terminalSequence",
    ]),
    ("/hookSpecificOutput", &[
        "hookEventName",
        "permissionDecision",
        "permissionDecisionReason",
        "additionalContext",
    ]),
];

/// The fields every event takes that hold true or false.
const FLAGS: [&str; 2] = ["continue", "suppressOutput"];

/// The words a field of a guard's object may be, by the field's place and its name.
const WORDS: [(&str, &str, &[&str]); 2] = [
    ("/decision", "decision", &["approve", "block"]),
    (
        "/hookSpecificOutput/permissionDecision",
        "permissionDecision",
        &["allow", "deny", "ask", "defer"],
    ),
];

impl Output {
    /// What `out`, printed by a guard of `event`, is.
    pub(super) fn of(out: &str, event: &str) -> Output {
        let out = out.trim();
        if !(out.starts_with('{') && out.ends_with('}')) {
            return Output::Text;
        }
        match serde_json::from_str::<serde_json::Value>(out) {
            Err(e) => Output::Unparsed(format!("its output does not parse: {e}")),
            Ok(json) => {
                match misshapen(&json, event) {
                    Some(field) => {
                        let why = format!("its output's `{field}` is not what the host takes");
                        Output::Misshapen(json, why)
                    },
                    None => Output::Fields(json),
                }
            },
        }
    }
}

/// The first field of `json` that the host's page says it does not take as it is, on `event`: the
/// fields every event takes and those [`read`] asks for. Its other fields are the host's to judge.
fn misshapen(json: &serde_json::Value, event: &str) -> Option<&'static str> {
    let flag = |f: &&&str| json.get(**f).is_some_and(|v| !v.is_boolean());
    if let Some(field) = FLAGS.iter().find(flag) {
        return Some(*field);
    }
    if let Some(specific) = json.get("hookSpecificOutput") {
        if !specific.is_object() {
            return Some("hookSpecificOutput");
        }
        if specific.get("hookEventName").and_then(|e| e.as_str()) != Some(event) {
            return Some("hookEventName");
        }
    }
    for (level, fields) in TEXTS {
        let Some(at) = json.pointer(level) else { continue };
        if let Some(field) = fields
            .iter()
            .find(|f| at.get(**f).is_some_and(|v| !v.is_string()))
        {
            return Some(*field);
        }
    }
    WORDS
        .iter()
        .find(|(at, _, words)| {
            json.pointer(at)
                .and_then(|w| w.as_str())
                .is_some_and(|w| !words.contains(&w))
        })
        .map(|(_, field, _)| *field)
}

/// The fields of a guard's object read as the host reads them.
pub(super) fn read(json: &serde_json::Value, named: impl Fn(&str) -> String) -> Said {
    let text =
        |v: Option<&serde_json::Value>| v.and_then(|t| t.as_str()).unwrap_or_default().to_string();
    if json.get("continue").and_then(serde_json::Value::as_bool) == Some(false) {
        return Said::Refused(named(&text(json.get("stopReason"))));
    }
    if matches!(
        json.get("decision").and_then(|d| d.as_str()),
        Some("block" | "deny")
    ) {
        return Said::Refused(named(&text(json.get("reason"))));
    }
    let Some(specific) = json.get("hookSpecificOutput") else {
        return Said::Nothing;
    };
    if specific.get("updatedInput").is_some() {
        return Said::Rewrote;
    }
    let reason = text(specific.get("permissionDecisionReason"));
    match specific.get("permissionDecision").and_then(|d| d.as_str()) {
        Some("deny" | "defer") => return Said::Refused(named(&reason)),
        Some("ask") => return Said::Ask(reason),
        _ => {},
    }
    match specific.get("additionalContext").and_then(|c| c.as_str()) {
        Some(c) if !c.trim().is_empty() => Said::Context(c.to_string()),
        _ => Said::Nothing,
    }
}
