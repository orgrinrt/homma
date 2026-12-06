//! The model API call against a stand-in server on the loopback, so what goes over the wire is
//! what is asserted. No key here is real and no request leaves the machine.

use std::io::Write;
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

use super::*;
use crate::forge::wire_stub::read_request;

/// A made-up key no real one looks like, searched for in every text the calls make.
const SENTINEL: &str = "sk-test-sentinel-7f3a9c1e5b2d";

/// A server answering every request with `status` and `body`, and what it was sent, whole, in
/// the order it came.
fn stub(status: &str, body: &str) -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&seen);
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    std::thread::spawn(move || {
        for sock in listener.incoming() {
            let Ok(mut sock) = sock else { return };
            kept.lock().unwrap().push(read_request(&sock).text());
            let _ = sock.write_all(response.as_bytes());
            let _ = sock.flush();
        }
    });
    (url, seen)
}

fn answer(text: &str) -> String {
    format!(r#"{{"content":[{{"type":"text","text":"{text}"}}],"stop_reason":"end_turn"}}"#)
}

fn error(kind: &str, message: &str) -> String {
    format!(r#"{{"type":"error","error":{{"type":"{kind}","message":"{message}"}}}}"#)
}

#[test]
fn a_call_sends_the_key_the_model_and_the_content_and_gives_the_text() {
    let body = r#"{"content":[{"type":"text","text":"- line 1: a"},{"type":"text","text":"\n- line 2: b"}]}"#;
    let (url, seen) = stub("200 OK", body);
    let got = ModelApi::new(&url, "the-model")
        .ask(SENTINEL, "the system", "the content", 123)
        .unwrap();
    assert_eq!(got, "- line 1: a\n- line 2: b");
    let sent = seen.lock().unwrap()[0].clone();
    assert!(sent.starts_with("POST /v1/messages HTTP/1.1"), "{sent}");
    assert!(
        sent.to_ascii_lowercase()
            .contains(&format!("x-api-key: {SENTINEL}")),
        "the key went in its header"
    );
    assert!(sent.to_ascii_lowercase().contains("anthropic-version: "));
    let json: serde_json::Value =
        serde_json::from_str(sent.split("\r\n\r\n").nth(1).unwrap()).unwrap();
    assert_eq!(json["model"], "the-model");
    assert_eq!(json["system"], "the system");
    assert_eq!(json["max_tokens"], 123);
    assert_eq!(json["messages"][0]["role"], "user");
    assert_eq!(json["messages"][0]["content"], "the content");
    // The control: the key is in the header and in no other part of the request.
    assert_eq!(sent.matches(SENTINEL).count(), 1, "{sent}");
}

/// What the author knows of the API's documented errors, one row each, to be checked against the
/// documentation. `true` is credits out.
const TABLE: &[(&str, &str, &str, bool)] = &[
    (
        "402 Payment Required",
        "billing_error",
        "There is an issue with your billing",
        true,
    ),
    (
        "400 Bad Request",
        "invalid_request_error",
        "Your credit balance is too low to access the Anthropic API.",
        true,
    ),
    (
        "400 Bad Request",
        "invalid_request_error",
        "messages: field required",
        false,
    ),
    (
        "401 Unauthorized",
        "authentication_error",
        "invalid x-api-key",
        false,
    ),
    ("403 Forbidden", "permission_error", "not allowed", false),
    ("404 Not Found", "not_found_error", "no such model", false),
    (
        "413 Payload Too Large",
        "request_too_large",
        "too large",
        false,
    ),
    (
        "429 Too Many Requests",
        "rate_limit_error",
        "slow down",
        false,
    ),
    (
        "500 Internal Server Error",
        "api_error",
        "unexpected",
        false,
    ),
    ("504 Gateway Timeout", "timeout_error", "timed out", false),
    ("529 Overloaded", "overloaded_error", "overloaded", false),
];

#[test]
fn each_answer_of_the_table_is_the_credits_out_or_a_fault() {
    for (status, kind, message, credits) in TABLE {
        let (url, _) = stub(status, &error(kind, message));
        let got = ModelApi::new(&url, "m").ask(SENTINEL, "s", "c", 10);
        match (credits, got) {
            (true, Err(ModelApiError::CreditsOut(why))) => {
                assert!(why.contains(message), "{status}: {why}");
            },
            (false, Err(ModelApiError::Fault(why))) => {
                assert!(why.contains(message), "{status}: {why}");
                assert!(
                    why.contains(&status[.. 3]),
                    "the status is in the reason: {why}"
                );
            },
            (_, other) => panic!("{status} {kind}: {other:?}"),
        }
    }
}

#[test]
fn an_answer_that_is_not_the_shape_is_a_fault() {
    let (url, _) = stub("200 OK", "this is not json");
    let got = ModelApi::new(&url, "m").ask(SENTINEL, "s", "c", 10);
    assert!(matches!(got, Err(ModelApiError::Fault(_))), "{got:?}");
    let (url, _) = stub("400 Bad Request", "credit balance is too low, but not json");
    let got = ModelApi::new(&url, "m").ask(SENTINEL, "s", "c", 10);
    assert!(
        matches!(got, Err(ModelApiError::Fault(_))),
        "a 400 with no JSON error is no sign of credits: {got:?}"
    );
    // The control: the same server shape with an answer in the shape is an answer.
    let (url, _) = stub("200 OK", &answer("- line 1: ok"));
    assert_eq!(
        ModelApi::new(&url, "m")
            .ask(SENTINEL, "s", "c", 10)
            .unwrap(),
        "- line 1: ok"
    );
}

#[test]
fn a_host_that_cannot_be_reached_is_unreachable_and_one_that_answers_is_not() {
    let gone = {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        format!("http://{}", l.local_addr().unwrap())
    };
    let got = ModelApi::new(&gone, "m").ask(SENTINEL, "s", "c", 10);
    assert!(matches!(got, Err(ModelApiError::Unreachable(_))), "{got:?}");
    let (url, _) = stub("200 OK", &answer("- line 1: ok"));
    assert!(ModelApi::new(&url, "m").ask(SENTINEL, "s", "c", 10).is_ok());
}

#[test]
fn the_key_is_in_no_reason_even_where_the_api_or_the_address_echoes_it() {
    let echo = format!("invalid x-api-key: {SENTINEL}");
    for status in ["401 Unauthorized", "400 Bad Request", "402 Payment Required"] {
        let message = format!("{echo} credit balance is too low");
        let (url, _) = stub(status, &error("authentication_error", &message));
        let got = ModelApi::new(&url, "m")
            .ask(SENTINEL, "s", "c", 10)
            .unwrap_err()
            .to_string();
        assert!(!got.contains(SENTINEL), "{status}: {got}");
        assert!(
            got.contains("invalid x-api-key"),
            "the reason keeps the rest: {got}"
        );
    }
    let gone = {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        format!("http://{}/{SENTINEL}", l.local_addr().unwrap())
    };
    let got = ModelApi::new(&gone, "m")
        .ask(SENTINEL, "s", "c", 10)
        .unwrap_err()
        .to_string();
    assert!(!got.contains(SENTINEL), "{got}");
    assert!(!got.is_empty());
}

#[test]
fn a_redirect_is_not_followed_so_the_key_goes_to_no_other_host() {
    let (elsewhere, seen) = stub("200 OK", &answer("- line 1: elsewhere"));
    let (url, _) = stub(
        &format!("307 Temporary Redirect\r\nLocation: {elsewhere}/v1/messages"),
        "",
    );
    let got = ModelApi::new(&url, "m").ask(SENTINEL, "s", "c", 10);
    assert!(
        seen.lock().unwrap().is_empty(),
        "the second host was sent a request: {:?}",
        seen.lock().unwrap()
    );
    assert!(matches!(got, Err(ModelApiError::Fault(_))), "{got:?}");
    // The control: asked directly, the second host answers.
    assert!(
        ModelApi::new(&elsewhere, "m")
            .ask(SENTINEL, "s", "c", 10)
            .is_ok()
    );
    assert_eq!(seen.lock().unwrap().len(), 1);
}

#[test]
fn scrub_takes_every_occurrence_and_an_empty_key_takes_nothing() {
    assert_eq!(scrub("a K b K", "K"), "a [key] b [key]");
    assert_eq!(scrub("a b", ""), "a b");
    assert_eq!(scrub("a b", "z"), "a b");
}

#[test]
fn a_reason_is_cut_to_a_line_of_bounded_length() {
    let long = "x".repeat(5000);
    let (url, _) = stub("500 Internal Server Error", &error("api_error", &long));
    let got = ModelApi::new(&url, "m")
        .ask(SENTINEL, "s", "c", 10)
        .unwrap_err()
        .to_string();
    assert!(got.contains("api_error") && got.contains("xxx"), "{got}");
    assert!(
        got.chars().count() <= REASON + 40,
        "{}",
        got.chars().count()
    );
    assert!(!got.contains('\n'));
}
