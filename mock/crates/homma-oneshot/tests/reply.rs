//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What each answer of the API means: the status, the error's type and its code, and never its
//! message.

use homma_oneshot::{Reply, read};

fn error(kind: &str, code: Option<&str>, message: &str) -> String {
    let details = code.map_or(String::new(), |c| {
        format!(",\"details\":{{\"error_code\":\"{c}\"}}")
    });
    format!(
        "{{\"type\":\"error\",\"error\":{{\"type\":\"{kind}\",\"message\":\"{message}\"{details}}}}}"
    )
}

/// The three answers by their names, for a table to compare.
fn named(reply: &Reply) -> &'static str {
    match reply {
        Reply::Answer(_) => "answer",
        Reply::CannotServe(_) => "cannot serve",
        Reply::Fault(_) => "fault",
    }
}

// Mutation: a row moved to another meaning, or one read from the message: each message here is of
// the other meaning than its row's.
#[test]
fn each_error_means_what_its_status_and_code_say_and_not_its_message() {
    const SPENT: &str = "enforced_spend_limit_reached";
    const LOW: &str = "Your credit balance is too low";
    for (status, kind, code, message, means) in [
        (
            402,
            "billing_error",
            None,
            "too many requests",
            "cannot serve",
        ),
        (
            400,
            "invalid_request_error",
            None,
            "too many requests",
            "cannot serve",
        ),
        (
            429,
            "rate_limit_error",
            Some(SPENT),
            "slow down",
            "cannot serve",
        ),
        (
            429,
            "rate_limit_error",
            Some("contract_spend_limit_reached"),
            "slow down",
            "cannot serve",
        ),
        (429, "rate_limit_error", None, LOW, "fault"),
        (429, "rate_limit_error", Some("another_code"), LOW, "fault"),
        (401, "authentication_error", None, LOW, "fault"),
        (403, "permission_error", None, LOW, "fault"),
        (404, "not_found_error", None, LOW, "fault"),
        (413, "request_too_large", None, LOW, "fault"),
        (500, "api_error", Some(SPENT), LOW, "fault"),
        (504, "timeout_error", None, LOW, "fault"),
        (529, "overloaded_error", None, LOW, "fault"),
        (302, "", None, LOW, "fault"),
    ] {
        let got = read(status, &error(kind, code, message));
        assert_eq!(named(&got), means, "{status} {code:?}: {got:?}");
        let (Reply::CannotServe(why) | Reply::Fault(why) | Reply::Answer(why)) = &got;
        assert!(
            why.contains(message) && why.contains(&status.to_string()),
            "{why}"
        );
    }
    // a body that is no JSON still means what its status says
    assert_eq!(named(&read(402, "<html>")), "cannot serve");
    assert_eq!(named(&read(502, "<html>")), "fault");
}

// Mutation: the first block alone read as the answer gives the thinking's or half the text; a stop
// reason not looked at takes a cut answer as whole.
#[test]
fn an_answer_is_every_text_of_a_reply_that_ended_its_turn() {
    let ended = |stop: &str, content: &str| {
        read(
            200,
            &format!("{{\"stop_reason\":{stop},\"content\":{content}}}"),
        )
    };
    let text = r#"[{"type":"thinking","thinking":""},{"type":"text","text":"- a"},{"type":"text","text":"\n- b"}]"#;
    assert_eq!(
        ended("\"end_turn\"", text),
        Reply::Answer("- a\n- b".into())
    );
    for stop in ["\"max_tokens\"", "\"refusal\"", "\"pause_turn\"", "\"one_not_known\"", "null"] {
        let got = ended(stop, text);
        assert_eq!(named(&got), "fault", "{stop}: {got:?}");
    }
    for empty in [
        "[]",
        r#"[{"type":"text","text":" \n"}]"#,
        r#"[{"type":"thinking","thinking":"x"}]"#,
    ] {
        assert_eq!(named(&ended("\"end_turn\"", empty)), "fault", "{empty}");
    }
    assert_eq!(named(&read(200, "not json")), "fault");
}
