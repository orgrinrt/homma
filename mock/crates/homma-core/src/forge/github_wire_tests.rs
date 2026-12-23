//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The github client against a listener on the loopback, so what goes over
//! the wire is what is asserted: the redirect, the status post, the release.

use std::io::Write;
use std::net::TcpListener;

use homma_api::Version;
use homma_fixture::wire::{read_request, respond};

use super::*;
use crate::forge::{Forge, StatusState};

/// A stub of the one GitHub behaviour that matters here: a renamed repo
/// answers `301` to a new path, and that path is private, so it answers
/// `404` to anyone without credentials and `200` to anyone with them.
///
/// Returns the base url. The thread ends when the listener is dropped
/// after the last request, which is bounded because each test makes a
/// fixed number.
fn renamed_private_repo(requests: usize) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for _ in 0 .. requests {
            let Ok((mut sock, _)) = listener.accept() else {
                return;
            };
            let request = read_request(&sock);
            let request_line = request.line();
            let authorized = request.carries("authorization");
            if request_line.contains("/repos/o/renamed") {
                respond(
                    &mut sock,
                    "301 Moved Permanently",
                    &["Location: /repositories/123"],
                    "",
                );
            } else if request_line.contains("/repositories/123") && authorized {
                respond(&mut sock, "200 OK", &[], "{}");
            } else {
                respond(&mut sock, "404 Not Found", &[], "");
            }
        }
    });
    url
}

#[test]
fn a_renamed_private_repo_is_still_found_across_the_redirect() {
    // The failure this pins: ureq defaults to dropping `Authorization` on
    // any redirect, GitHub answers 301 for a renamed repo, and the
    // followed request then arrives anonymous. A private repo answers 404
    // to that, `repo_exists` maps 404 to `Ok(false)`, and `verify --forge`
    // reports a repo that exists as absent. A rename is the normal reason
    // an owner or name goes stale, which is the case the check exists for.
    let url = renamed_private_repo(2);
    let client = GitHubClient::with_token(&url, "t");
    assert!(
        client.repo_exists("o", "renamed").unwrap(),
        "the credential was dropped following the redirect, so a repo that \
         exists was reported absent"
    );
}

#[test]
fn the_stub_answers_absent_without_a_credential() {
    // The control. Without it the test above passes for a stub that says
    // 200 to everyone, which would prove nothing about the header at all.
    let url = renamed_private_repo(2);
    let client = GitHubClient::anonymous(&url);
    assert!(!client.repo_exists("o", "renamed").unwrap());
}

/// A stub that records one request whole and answers `201`, for checking
/// what a status post actually sends. Returns the base url and the slot the
/// request lands in.
fn recording_server() -> (String, std::sync::Arc<std::sync::Mutex<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let slot = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
    let seen = slot.clone();
    std::thread::spawn(move || {
        let Ok((mut sock, _)) = listener.accept() else {
            return;
        };
        *seen.lock().unwrap() = read_request(&sock).text();
        respond(&mut sock, "201 Created", &[], "{}");
    });
    (url, slot)
}

#[test]
fn a_commit_status_is_posted_to_the_statuses_endpoint_with_its_context_and_state() {
    let (url, seen) = recording_server();
    let client = GitHubClient::with_token(&url, "t");
    let status = CommitStatus {
        context:     "homma/gate".into(),
        state:       StatusState::Success,
        description: "green, 12 tests".into(),
        target_url:  None,
    };
    client
        .set_commit_status("o", "r", "abc123", &status)
        .unwrap();
    let text = seen.lock().unwrap().clone();
    assert!(
        text.starts_with("POST /repos/o/r/statuses/abc123 "),
        "{text}"
    );
    assert!(
        text.to_ascii_lowercase().contains("authorization:"),
        "{text}"
    );
    let body = text.rsplit("\r\n\r\n").next().unwrap();
    let json: serde_json::Value = serde_json::from_str(body).unwrap();
    assert_eq!(json["context"], "homma/gate");
    assert_eq!(json["state"], "success");
    assert_eq!(json["description"], "green, 12 tests");
    assert!(
        json.get("target_url").is_none(),
        "an absent url is not sent as null"
    );
}

#[test]
fn a_status_on_a_repo_the_forge_does_not_know_is_repo_not_found() {
    let url = renamed_private_repo(1);
    let client = GitHubClient::anonymous(&url);
    let status = CommitStatus {
        context:     "homma/gate".into(),
        state:       StatusState::Pending,
        description: String::new(),
        target_url:  None,
    };
    assert!(matches!(
        client.set_commit_status("o", "nope", "abc", &status),
        Err(ForgeError::RepoNotFound { .. })
    ));
}

#[test]
fn a_release_is_posted_to_the_releases_endpoint_with_its_tag_name_and_body() {
    let (url, seen) = recording_server();
    let client = GitHubClient::with_token(&url, "t");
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
    assert!(text.starts_with("POST /repos/o/r/releases "), "{text}");
    assert!(
        text.to_ascii_lowercase().contains("authorization:"),
        "{text}"
    );
    let body = text.rsplit("\r\n\r\n").next().unwrap();
    let json: serde_json::Value = serde_json::from_str(body).unwrap();
    assert_eq!(json["tag_name"], "v0.1.1");
    assert_eq!(json["name"], "v0.1.1", "the release is named for its tag");
    assert_eq!(
        json["body"], "## 0.1.1 (2026-09-02)\n\n- feat: the thing\n",
        "the block goes over verbatim"
    );
    assert_eq!(
        json.as_object().unwrap().len(),
        4,
        "nothing beyond the three fields and the kind: {body}"
    );
}

#[test]
fn a_candidate_is_posted_to_github_as_a_pre_release_and_a_stable_version_as_a_full_one() {
    // Mutation: the kind left out of what is sent, or sent the same for every version, fails here.
    for (tag, version, candidate) in [
        ("v0.2.0-rc.1", "0.2.0-rc.1", true),
        ("t-p-v0.0.1-d02", "0.0.1-d02", true),
        ("v0.2.0", "0.2.0", false),
        // the tag's own words are no part of the version
        ("x-rc-v0.2.0", "0.2.0", false),
    ] {
        let (url, seen) = recording_server();
        GitHubClient::with_token(&url, "t")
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

/// A stub answering each request with the status and body of the first route
/// whose path fragment the request line carries, `404` where none does, for
/// a fixed number of requests.
///
/// The whole request is read before the answer goes back, body included,
/// through the reader every stub shares; its module says why.
fn status_by_path(routes: &'static [(&'static str, u16, &'static str)], requests: usize) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for _ in 0 .. requests {
            let Ok((mut sock, _)) = listener.accept() else {
                return;
            };
            let request = read_request(&sock);
            let (status, body) = routes
                .iter()
                .find(|(path, ..)| request.line().contains(path))
                .map_or((404, "{}"), |(_, status, body)| (*status, *body));
            respond(&mut sock, &format!("{status} X"), &[], body);
        }
    });
    url
}

#[test]
fn a_422_on_create_is_already_exists_only_when_the_body_says_so() {
    // the one arm that moves the response out of the boxed error and reads
    // its body: the same status is two errors depending on what it says
    let url = status_by_path(
        &[
            (
                "/user/repos",
                422,
                r#"{"message":"Repository creation failed.","errors":[{"message":"name already exists on this account"}]}"#,
            ),
            ("/orgs/o/repos", 422, r#"{"message":"Validation Failed"}"#),
        ],
        2,
    );
    let client = GitHubClient::with_token(&url, "t");
    assert!(matches!(
        client.create_repo("o", &CreateRepoSpec::new("x")),
        Err(ForgeError::RepoAlreadyExists { .. })
    ));
    assert!(matches!(
        client.create_repo("o", &CreateRepoSpec::new("x").in_org()),
        Err(ForgeError::UnexpectedStatus {
            status: 422,
            ..
        })
    ));
}

#[test]
fn a_credential_is_rejected_on_401_and_recognised_on_403() {
    let url = status_by_path(&[("/user ", 401, "{}")], 1);
    assert!(
        !GitHubClient::with_token(&url, "t")
            .credential_works()
            .unwrap()
    );
    let url = status_by_path(&[("/user ", 403, "{}")], 1);
    assert!(
        GitHubClient::with_token(&url, "t")
            .credential_works()
            .unwrap()
    );
    // the control: anything else is neither answer
    let url = status_by_path(&[("/user ", 500, "{}")], 1);
    assert!(matches!(
        GitHubClient::with_token(&url, "t").credential_works(),
        Err(ForgeError::UnexpectedStatus {
            status: 500,
            ..
        })
    ));
}

#[test]
fn a_sha_github_has_not_received_is_unknown_and_a_repo_it_has_not_is_an_error() {
    // 422 is what GitHub answers for a sha it does not have, and is the
    // only status that means the commit is still on its way
    let url = status_by_path(
        &[("/repos/o/r/commits/aaa", 200, "{}"), ("/repos/o/r/commits/bbb", 422, "{}")],
        3,
    );
    let client = GitHubClient::anonymous(&url);
    assert!(client.commit_known("o", "r", "aaa").unwrap());
    assert!(!client.commit_known("o", "r", "bbb").unwrap());
    // 404 is the repository, and a poster waiting on it would wait for nothing
    assert!(matches!(
        client.commit_known("o", "gone", "aaa"),
        Err(ForgeError::RepoNotFound { .. })
    ));
}

/// The stub answers a request whose body is still arriving, rather than
/// closing on it.
///
/// Four mebibytes is past what the loopback buffers, so a stub that answered
/// after the headers would close with most of the body unsent and this write
/// would fail on every run rather than on some, which is what turned the create
/// tests above into a coin toss.
#[test]
fn the_stub_reads_a_large_body_before_it_answers() {
    use std::io::Read;
    let url = status_by_path(&[("/user/repos", 422, "{}")], 1);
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
        answer.starts_with("HTTP/1.1 422"),
        "the stub answered {answer:?}"
    );
}

/// What a client that keeps a connection alive may do with a stub: every
/// stub of this file, asked once, says its connection ends with the answer or
/// answers the next request sent on it.
#[test]
fn every_stub_says_its_connection_ends_or_answers_the_next_request_on_it() {
    use homma_fixture::wire::connection_ends_or_is_answered;
    connection_ends_or_is_answered(&renamed_private_repo(1));
    connection_ends_or_is_answered(&recording_server().0);
    connection_ends_or_is_answered(&status_by_path(&[("/x", 200, "{}")], 1));
}

/// A stub that answers the two creates of the `422` test on connections that
/// the test orders: it answers each request in a thread of its own, and the
/// first connection is closed either before the client sends its second request
/// (`close_first`, which the receiver says has happened) or only once that
/// request has arrived on it, so which comes first is the test's and no
/// thread's. Returns the base url.
fn creates_with_the_first_connection_closed(
    close_first: bool,
) -> (String, std::sync::mpsc::Receiver<()>) {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let (closed, told) = std::sync::mpsc::channel::<()>();
    let accepted = std::sync::Arc::new(AtomicUsize::new(0));
    std::thread::spawn(move || {
        while let Ok((mut sock, _)) = listener.accept() {
            let first = accepted.fetch_add(1, Ordering::SeqCst) == 0;
            let closed = closed.clone();
            std::thread::spawn(move || {
                let request = read_request(&sock);
                let body = if request.line().contains("/user/repos") {
                    r#"{"message":"Repository creation failed.","errors":[{"message":"name already exists on this account"}]}"#
                } else {
                    r#"{"message":"Validation Failed"}"#
                };
                respond(&mut sock, "422 X", &[], body);
                if first && !close_first {
                    // blocks until the next request is on this connection, or
                    // the client closes it
                    let _ = sock.peek(&mut [0u8; 1]);
                }
                drop(sock);
                if first {
                    let _ = closed.send(());
                }
            });
        }
    });
    (url, told)
}

fn both_creates(client: &GitHubClient) -> (Result<(), ForgeError>, Result<(), ForgeError>) {
    let user = client
        .create_repo("o", &CreateRepoSpec::new("x"))
        .map(|_| ());
    let org = client
        .create_repo("o", &CreateRepoSpec::new("x").in_org())
        .map(|_| ());
    (user, org)
}

fn the_creates_are_the_two_errors(user: &Result<(), ForgeError>, org: &Result<(), ForgeError>) {
    assert!(
        matches!(user, Err(ForgeError::RepoAlreadyExists { .. })),
        "{user:?}"
    );
    assert!(
        matches!(
            org,
            Err(ForgeError::UnexpectedStatus {
                status: 422,
                ..
            })
        ),
        "{org:?}"
    );
}

#[test]
fn a_second_create_after_the_stub_closed_the_first_connection_is_answered() {
    // the control: the stub's close came first, which the client survives by
    // asking on a connection of its own
    let (url, closed) = creates_with_the_first_connection_closed(true);
    let client = GitHubClient::with_token(&url, "t");
    let user = client
        .create_repo("o", &CreateRepoSpec::new("x"))
        .map(|_| ());
    closed.recv().unwrap();
    let org = client
        .create_repo("o", &CreateRepoSpec::new("x").in_org())
        .map(|_| ());
    the_creates_are_the_two_errors(&user, &org);
}

#[test]
fn a_second_create_sent_before_the_stub_closed_the_first_connection_is_answered() {
    // the stub closes the first connection only once the client's second
    // request has reached it, which is the order a loaded machine makes
    // happen at random: the client then gets a reset in place of an answer
    // unless the first answer said its connection ends
    let (url, _closed) = creates_with_the_first_connection_closed(false);
    let (user, org) = both_creates(&GitHubClient::with_token(&url, "t"));
    the_creates_are_the_two_errors(&user, &org);
}
