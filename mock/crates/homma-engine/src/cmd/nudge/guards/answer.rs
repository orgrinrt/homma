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
}

/// What a guard printed, as the host takes it.
pub(super) enum Output {
    /// Nothing, or anything that is not one object: it decides nothing.
    Text,
    /// One object, its fields to be read.
    Fields(serde_json::Value),
    /// What sets out to be an object and is none the host would take, with why.
    Broken(String),
}

/// The fields of a guard's object that hold text, by the level they are at.
const TEXTS: [(&str, &[&str]); 2] = [
    ("", &["stopReason", "decision", "reason"]),
    ("/hookSpecificOutput", &[
        "permissionDecision",
        "permissionDecisionReason",
        "additionalContext",
    ]),
];

/// The words a `permissionDecision` may be.
const DECISIONS: [&str; 4] = ["allow", "deny", "ask", "defer"];

impl Output {
    pub(super) fn of(out: &str) -> Output {
        let out = out.trim();
        if !(out.starts_with('{') && out.ends_with('}')) {
            return Output::Text;
        }
        match serde_json::from_str::<serde_json::Value>(out) {
            Err(e) => Output::Broken(format!("its output does not parse: {e}")),
            Ok(json) => {
                match misshapen(&json) {
                    Some(field) => {
                        Output::Broken(format!("its output holds a `{field}` of another kind"))
                    },
                    None => Output::Fields(json),
                }
            },
        }
    }
}

/// The first field [`read`] asks for that `json` holds as another kind than the host takes. Its other
/// fields are the host's to judge.
fn misshapen(json: &serde_json::Value) -> Option<&'static str> {
    if json.get("continue").is_some_and(|c| !c.is_boolean()) {
        return Some("continue");
    }
    if json
        .get("hookSpecificOutput")
        .is_some_and(|s| !s.is_object())
    {
        return Some("hookSpecificOutput");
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
    json.pointer("/hookSpecificOutput/permissionDecision")
        .and_then(|d| d.as_str())
        .filter(|d| !DECISIONS.contains(d))
        .map(|_| "permissionDecision")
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
