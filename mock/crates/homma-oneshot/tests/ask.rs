//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The request and its answer over the loopback address: what is sent, that no redirect takes the key
//! on, and that the key is in no line said. Every key is made up.

use std::io::Write;
use std::net::TcpListener;
use std::thread::JoinHandle;

use homma_fixture::wire::{read_request, respond};
use homma_oneshot::{ADDRESS, Key, Question, Reply, ask};

const MADE_UP: &str = "made-up-key-value";

/// A server that answers one request with `status`, `headers` and `body`: its address, and the
/// request as text once joined.
fn answering(
    status: &'static str,
    headers: Vec<String>,
    body: String,
) -> (String, JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let served = std::thread::spawn(move || {
        let (mut sock, _) = listener.accept().unwrap();
        let request = read_request(&sock);
        let headers: Vec<&str> = headers.iter().map(String::as_str).collect();
        respond(&mut sock, status, &headers, &body);
        request.text()
    });
    (address, served)
}

fn question() -> Question {
    Question {
        model:   "a-model".into(),
        system:  "the rules".into(),
        content: "a \"line\"\n".into(),
    }
}

fn key() -> Key {
    Key::of(MADE_UP).unwrap()
}

// Mutation: a value with a line break taken as a key is quoted by the client library's refusal of
// the header, up to the break; one taken as unset goes on to the next command in silence; one with a
// quotation mark or a backslash is written in another form by an error that quotes an answer.
#[test]
fn a_value_that_is_no_header_is_no_key_and_is_not_repeated() {
    for inside in ["\n", "\r\n", "\t", " ", "\u{7f}", "\u{e9}", "\"", "\\"] {
        let got = Key::of(&format!("made-up-first{inside}made-up-second"));
        let Err(Reply::Fault(why)) = got else {
            panic!("{inside:?}: {got:?}");
        };
        assert!(!why.contains("made-up"), "{inside:?}: {why}");
    }
}

// Mutation: a header or a field left out, or one more setting sent, fails the comparison.
#[test]
fn the_request_carries_the_key_once_and_the_question_and_nothing_else() {
    let body = r#"{"stop_reason":"end_turn","content":[{"type":"text","text":"- line 1: a"}]}"#;
    let (address, served) = answering("200 OK", vec![], body.into());
    assert_eq!(
        ask(&address, &key(), &question()),
        Reply::Answer("- line 1: a".into())
    );
    let sent = served.join().unwrap();
    assert!(sent.starts_with("POST /v1/messages HTTP/1.1\r\n"), "{sent}");
    let lower = sent.to_ascii_lowercase();
    for header in [
        format!("x-api-key: {MADE_UP}\r\n"),
        "anthropic-version: 2026-10-21\r\n".into(),
        "content-type: application/json\r\n".into(),
    ] {
        assert!(lower.contains(&header), "{header} in {sent}");
    }
    assert_eq!(sent.matches(MADE_UP).count(), 1, "the key is sent once");
    let (_, body) = sent.split_once("\r\n\r\n").unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(body).unwrap(),
        serde_json::json!({
            "model": "a-model",
            "max_tokens": 16_000,
            "system": "the rules",
            "messages": [{"role": "user", "content": "a \"line\"\n"}],
        })
    );
}

// Mutation: a client that follows any redirect reaches the second server, whose listener then has a
// connection waiting. Each status is asked, since the library follows some of them and not others.
#[test]
fn no_redirect_is_followed_whatever_its_status() {
    for status in ["301 Moved", "302 Found", "303 See Other", "307 Temporary", "308 Permanent"] {
        let elsewhere = TcpListener::bind("127.0.0.1:0").unwrap();
        elsewhere.set_nonblocking(true).unwrap();
        let to = format!(
            "Location: http://{}/v1/messages",
            elsewhere.local_addr().unwrap()
        );
        let (address, served) = answering(status, vec![to], String::new());
        let got = ask(&address, &key(), &question());
        served.join().unwrap();
        assert!(matches!(got, Reply::Fault(_)), "{status}: {got:?}");
        assert!(
            elsewhere.accept().is_err(),
            "{status}: the redirect was followed"
        );
    }
}

// Mutation: an address nothing listens at read as a fault leaves the caller with no answer.
#[test]
fn an_address_that_does_not_answer_cannot_serve() {
    let closed = {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        format!("http://{}", listener.local_addr().unwrap())
    };
    let got = ask(&closed, &key(), &question());
    assert!(matches!(got, Reply::CannotServe(_)), "{got:?}");
}

// Mutation: an answer cut off read as an API that is not reached goes to the next command; an error
// cut off read as a fault, whatever its status, keeps the next command from a spent account.
#[test]
fn an_answer_that_is_cut_off_is_a_fault_and_an_error_means_what_its_status_means() {
    for (status, fault) in [("200 OK", true), ("401 x", true), ("429 x", true), ("402 x", false)] {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let served = std::thread::spawn(move || {
            let (mut sock, _) = listener.accept().unwrap();
            read_request(&sock);
            write!(
                sock,
                "HTTP/1.1 {status}\r\nContent-Length: 500\r\n\r\n{{\"stop"
            )
            .unwrap();
        });
        let got = ask(&address, &key(), &question());
        served.join().unwrap();
        let (is_fault, why) = match &got {
            Reply::Fault(why) => (true, why),
            Reply::CannotServe(why) => (false, why),
            Reply::Answer(text) => panic!("{status}: {text}"),
        };
        assert_eq!(is_fault, fault, "{status}: {why}");
        assert!(why.contains("cut off"), "{status}: {why}");
    }
}

// Mutation: another host, or one asked with no encryption, is handed the key.
#[test]
fn the_address_is_the_apis_own_and_encrypted() {
    assert_eq!(ADDRESS, "https://api.anthropic.com");
}

// Mutation: a line cut to its length before the key is taken out keeps the front of a key that lies
// across the cut; a debug form that prints the value fails the last assertion.
#[test]
fn the_key_is_in_no_line_said_even_where_the_answer_repeats_it() {
    for before in [0, 150, 160, 170, 180, 190, 199] {
        let message = format!("{}{MADE_UP} is spent", "x".repeat(before));
        let body = format!(
            "{{\"type\":\"error\",\"error\":{{\"type\":\"billing_error\",\"message\":\"{message}\"}}}}"
        );
        let (address, served) = answering("402 Payment Required", vec![], body);
        let Reply::CannotServe(why) = ask(&address, &key(), &question()) else {
            panic!("402 cannot serve");
        };
        served.join().unwrap();
        for front in 6 ..= MADE_UP.len() {
            assert!(!why.contains(&MADE_UP[.. front]), "{before}: {why}");
        }
        assert!(
            why.chars().count() <= 200 && why.lines().count() == 1,
            "{why}"
        );
    }
    // a second line of an answer is never said, and the first has no part of the key either
    let body = format!("{{\"error\":{{\"message\":\"spent {MADE_UP}\\n{MADE_UP}\"}}}}");
    let (address, served) = answering("402 x", vec![], body.clone());
    let got = ask(&address, &key(), &question());
    served.join().unwrap();
    assert_eq!(
        got,
        Reply::CannotServe("the API answered 402: spent [key]".into())
    );
    // nor has the line of a fault
    let (address, served) = answering("401 Unauthorized", vec![], body);
    let got = ask(&address, &key(), &question());
    served.join().unwrap();
    assert_eq!(
        got,
        Reply::Fault("the API answered 401: spent [key]".into())
    );
    assert_eq!(format!("{:?}", key()), "Key(..)");
}

// Mutation: a value of only spaces taken as a key is sent; one kept with the newline a file ends in
// is no header.
#[test]
fn a_key_is_the_value_without_the_space_around_it_and_an_empty_one_is_none() {
    for empty in ["", " \n"] {
        assert!(
            matches!(Key::of(empty), Err(Reply::CannotServe(_))),
            "{empty:?}"
        );
    }
    let (address, served) = answering("402 x", vec![], String::new());
    let _ = ask(
        &address,
        &Key::of(&format!("{MADE_UP}\n")).unwrap(),
        &question(),
    );
    assert!(served.join().unwrap().contains(&format!("{MADE_UP}\r\n")));
}
