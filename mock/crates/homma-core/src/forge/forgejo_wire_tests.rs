//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The forgejo client against a listener on the loopback, so what goes over
//! the wire is what is asserted: the status post and the release.

use std::io::Write;
use std::net::TcpListener;

use homma_api::Version;
use homma_fixture::wire::{read_request, respond};

use super::*;
use crate::forge::{Forge, StatusState};

/// A stub that records one request whole and answers `201`, or `404` where
/// the path names a repo it does not have. Returns the base url and the slot
/// the request lands in.
fn recording_server() -> (String, std::sync::Arc<std::sync::Mutex<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let slot = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
    let seen = slot.clone();
    std::thread::spawn(move || {
        let Ok((mut sock, _)) = listener.accept() else {
            return;
        };
        let text = read_request(&sock).text();
        let missing = text.contains("/repos/o/nope/");
        *seen.lock().unwrap() = text;
        if missing {
            respond(&mut sock, "404 Not Found", &[], "");
        } else {
            respond(&mut sock, "201 Created", &[], "{}");
        }
    });
    (url, slot)
}

#[test]
fn a_commit_status_is_posted_under_forgejo_s_repo_path_with_its_context_and_state() {
    let (url, seen) = recording_server();
    let client = ForgejoClient::with_token(&url, "t");
    let status = CommitStatus {
        context:     "homma/gate".into(),
        state:       StatusState::Failure,
        description: "red, failed tests".into(),
        target_url:  None,
    };
    client
        .set_commit_status("o", "r", "abc123", &status)
        .unwrap();
    let text = seen.lock().unwrap().clone();
    let request_line = text.lines().next().unwrap_or("");
    assert!(request_line.starts_with("POST "), "{text}");
    assert!(
        request_line.ends_with("/repos/o/r/statuses/abc123 HTTP/1.1"),
        "{text}"
    );
    assert!(
        text.to_ascii_lowercase().contains("authorization:"),
        "{text}"
    );
    let body = text.rsplit("\r\n\r\n").next().unwrap();
    let json: serde_json::Value = serde_json::from_str(body).unwrap();
    assert_eq!(json["context"], "homma/gate");
    assert_eq!(json["state"], "failure");
    assert_eq!(json["description"], "red, failed tests");
    assert!(
        json.get("target_url").is_none(),
        "an absent url is not sent as null"
    );
}

#[test]
fn a_release_is_posted_under_forgejo_s_repo_path_with_its_tag_name_and_body() {
    let (url, seen) = recording_server();
    let client = ForgejoClient::with_token(&url, "t");
    client
        .create_release(
            "o",
            "r",
            &ReleaseBody::new(
                "v0.1.1",
                &Version::new(0, 1, 1),
                "## 0.1.1 (2026-09-02)\n\n- feat: the thing\n",
            ),
        )
        .unwrap();
    let text = seen.lock().unwrap().clone();
    let request_line = text.lines().next().unwrap_or("");
    assert!(
        request_line.starts_with("POST ") && request_line.ends_with("/repos/o/r/releases HTTP/1.1"),
        "{text}"
    );
    assert!(
        text.to_ascii_lowercase().contains("authorization:"),
        "{text}"
    );
    let body = text.rsplit("\r\n\r\n").next().unwrap();
    let json: serde_json::Value = serde_json::from_str(body).unwrap();
    assert_eq!(json["tag_name"], "v0.1.1");
    assert_eq!(json["name"], "v0.1.1");
    assert_eq!(json["body"], "## 0.1.1 (2026-09-02)\n\n- feat: the thing\n");
    assert_eq!(json.as_object().unwrap().len(), 4, "{body}");
}

#[test]
fn a_candidate_is_posted_to_forgejo_as_a_pre_release_and_a_stable_version_as_a_full_one() {
    // Mutation: the kind left out of what is sent, or sent the same for every version, fails here.
    for (tag, version, candidate) in [
        ("v0.2.0-rc.1", "0.2.0-rc.1", true),
        ("t-p-v0.0.1-d02", "0.0.1-d02", true),
        ("v0.2.0", "0.2.0", false),
        // the tag's own words are no part of the version
        ("x-rc-v0.2.0", "0.2.0", false),
    ] {
        let (url, seen) = recording_server();
        ForgejoClient::with_token(&url, "t")
            .create_release(
                "o",
                "r",
                &ReleaseBody::new(tag, &version.parse().unwrap(), "b"),
            )
            .unwrap();
        let text = seen.lock().unwrap().clone();
        let body = text.rsplit("\r\n\r\n").next().unwrap();
        let json: serde_json::Value = serde_json::from_str(body).unwrap();
        assert_eq!(json["prerelease"], candidate, "{tag}: {body}");
        assert_eq!(json["tag_name"], tag);
    }
}

#[test]
fn a_write_to_a_repo_forgejo_does_not_have_is_repo_not_found() {
    let (url, _seen) = recording_server();
    let client = ForgejoClient::with_token(&url, "t");
    let status = CommitStatus {
        context:     "homma/gate".into(),
        state:       StatusState::Success,
        description: String::new(),
        target_url:  None,
    };
    assert!(matches!(
        client.set_commit_status("o", "nope", "abc", &status),
        Err(ForgeError::RepoNotFound { .. })
    ));
}

/// A stub answering each request with the status of the first route whose
/// path fragment the request line carries, `404` where none does, for a
/// fixed number of requests.
///
/// The whole request is read before the answer goes back, body included,
/// through the reader every stub shares; its module says why.
fn status_by_path(routes: &'static [(&'static str, u16)], requests: usize) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for _ in 0 .. requests {
            let Ok((mut sock, _)) = listener.accept() else {
                return;
            };
            let request = read_request(&sock);
            let status = routes
                .iter()
                .find(|(path, _)| request.line().contains(path))
                .map_or(404, |(_, status)| *status);
            respond(&mut sock, &format!("{status} X"), &[], "{}");
        }
    });
    url
}

#[test]
fn a_409_on_create_is_already_exists_whatever_the_body() {
    let url = status_by_path(&[("/user/repos", 409)], 1);
    let client = ForgejoClient::with_token(&url, "t");
    assert!(matches!(
        client.create_repo("o", &CreateRepoSpec::new("x")),
        Err(ForgeError::RepoAlreadyExists { .. })
    ));
}

#[test]
fn a_credential_is_rejected_on_401_and_recognised_on_403() {
    let url = status_by_path(&[("/user ", 401)], 1);
    assert!(
        !ForgejoClient::with_token(&url, "t")
            .credential_works()
            .unwrap()
    );
    let url = status_by_path(&[("/user ", 403)], 1);
    assert!(
        ForgejoClient::with_token(&url, "t")
            .credential_works()
            .unwrap()
    );
    // the control: anything else is neither answer
    let url = status_by_path(&[("/user ", 500)], 1);
    assert!(matches!(
        ForgejoClient::with_token(&url, "t").credential_works(),
        Err(ForgeError::UnexpectedStatus {
            status: 500,
            ..
        })
    ));
}

#[test]
fn a_forgejo_404_is_the_commit_when_the_repo_answers_and_the_repo_when_it_does_not() {
    // the repo answers, so a 404 on the commit is a sha still on its way:
    // one request for the commit and one asking after the repo
    let url = status_by_path(
        &[
            ("/repos/o/r/git/commits/aaa", 200),
            ("/repos/o/r/git/commits/", 404),
            ("/repos/o/r ", 200),
        ],
        5,
    );
    let client = ForgejoClient::anonymous(&url);
    assert!(client.commit_known("o", "r", "aaa").unwrap());
    assert!(!client.commit_known("o", "r", "bbb").unwrap());
    // nothing under `gone` answers, so the 404 is the repository
    assert!(matches!(
        client.commit_known("o", "gone", "aaa"),
        Err(ForgeError::RepoNotFound { .. })
    ));
}

/// What a client that keeps a connection alive may do with a stub: each stub
/// of this file, asked once, says its connection ends with the answer or
/// answers the next request sent on it.
#[test]
fn every_stub_says_its_connection_ends_or_answers_the_next_request_on_it() {
    use homma_fixture::wire::connection_ends_or_is_answered;
    connection_ends_or_is_answered(&recording_server().0);
    connection_ends_or_is_answered(&status_by_path(&[("/x", 200)], 1));
}

/// The stub answers a request whose body is still arriving, rather than
/// closing on it.
///
/// Four mebibytes is past what the loopback buffers, so a stub that answered
/// after the headers would close with most of the body unsent and this write
/// would fail on every run rather than on some, which is what turned the create
/// test above into a coin toss.
#[test]
fn the_stub_reads_a_large_body_before_it_answers() {
    use std::io::Read;
    let url = status_by_path(&[("/user/repos", 409)], 1);
    let mut sock = std::net::TcpStream::connect(url.trim_start_matches("http://")).unwrap();
    let body = vec![b'x'; 4 << 20];
    let head = format!(
        "POST /user/repos HTTP/1.1\r\nContent-Length: {}\r\n\r\n",
        body.len()
    );
    sock.write_all(head.as_bytes()).unwrap();
    sock.write_all(&body)
        .expect("the stub closed while the body was still being sent");
    let mut answer = String::new();
    sock.read_to_string(&mut answer).unwrap();
    assert!(
        answer.starts_with("HTTP/1.1 409"),
        "the stub answered {answer:?}"
    );
}
