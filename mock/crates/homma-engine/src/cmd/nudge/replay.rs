//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The stopped call made in the place of its marker call.

use super::guards::{self, Guarded};
use super::{Call, Ctx, log};

/// The stopped call made in the place of its marker call, once the session's
/// other guards have let it through: the stopped input returned for the host
/// to run, and no decision, so the host's own rules still judge it.
pub(super) fn replay(
    ctx: &Ctx<'_>,
    event: &str,
    row: &str,
    call: &Call,
    input: serde_json::Value,
    mut said: Vec<String>,
) -> String {
    let refused = |what: &str, why: &str| {
        log(ctx, &call.session, row, "swap-refused", &call.text, why);
        serde_json::json!({
            "hookSpecificOutput": {
                "hookEventName": event,
                "permissionDecision": "deny",
                "permissionDecisionReason": format!("The answer was taken. {what} {why}"),
            }
        })
        .to_string()
    };
    let mut out = serde_json::json!({
        "hookSpecificOutput": {
            "hookEventName": event,
            "updatedInput": input,
        }
    });
    match guards::run(ctx.settings, event, &call.tool, &call.payload) {
        Guarded::Unseen(why) => {
            return refused(
                "The stopped call was not made in this one's place, since not every guard of \
                 the session could be run on it: make it again, and it passes.",
                &why,
            );
        },
        Guarded::Refused(why) => {
            return refused(
                "A guard refused the stopped call in this one's place:",
                &why,
            );
        },
        Guarded::Ask(why) => {
            out["hookSpecificOutput"]["permissionDecision"] = "ask".into();
            out["hookSpecificOutput"]["permissionDecisionReason"] = why.into();
        },
        Guarded::Pass(added) => said.extend(added),
    }
    log(ctx, &call.session, row, "swapped", &call.text, "");
    said.insert(
        0,
        "The stopped call was made in the marker's place.".to_string(),
    );
    out["hookSpecificOutput"]["additionalContext"] = said.join("\n").into();
    out.to_string()
}
