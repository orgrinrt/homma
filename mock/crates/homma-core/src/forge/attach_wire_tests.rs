//! A file put on the release of a tag, by both clients against a listener on
//! the loopback: no request leaves the machine, and what goes over the wire is
//! what is asserted.

use std::net::TcpListener;
use std::sync::{Arc, Mutex};

use homma_fixture::wire::{read_request, respond};

use super::{Forge, ForgeError, ForgejoClient, GitHubClient};

const FILE: &str = "eng-v1.2.3-x86_64-test";
const BYTES: &[u8] = b"\x7fELF not really, \x00\x01\xff and a boundary-looking --x";

/// What the stub saw of one request: its text, head and body, and its body's bytes.
type Seen = Arc<Mutex<Vec<(String, Vec<u8>)>>>;

/// A listener answering each request in turn from `answers`, a request line prefix, a status
/// and a body in which `{BASE}` stands for the listener's own address. Returns the base address
/// and what it saw.
fn scripted(answers: &[(&'static str, &'static str, &'static str)]) -> (String, Seen) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let seen: Seen = Arc::new(Mutex::new(Vec::new()));
    let (mine, answers, own) = (seen.clone(), answers.to_vec(), base.clone());
    std::thread::spawn(move || {
        for (prefix, status, body) in answers {
            let Ok((mut sock, _)) = listener.accept() else {
                return;
            };
            let request = read_request(&sock);
            let line = request.line().to_string();
            mine.lock()
                .unwrap()
                .push((request.text(), request.body().to_vec()));
            if line.starts_with(prefix) {
                respond(&mut sock, status, &[], &body.replace("{BASE}", &own));
            } else {
                respond(&mut sock, "418 I'm a teapot", &[], &line);
            }
        }
    });
    (base, seen)
}

#[test]
fn github_uploads_the_bytes_to_the_address_the_release_names() {
    // Mutation: sending the bytes anywhere but the release's own upload address, with another
    // name, another content type, no token or other bytes than the file's fails below.
    let (base, seen) = scripted(&[
        (
            "GET /repos/o/r/releases/tags/v1.2.3 ",
            "200 OK",
            "{\"id\":7,\"upload_url\":\"{BASE}/up/repos/o/r/releases/7/assets{?name,label}\",\"assets\":[{\"name\":\"other\"}]}",
        ),
        (
            "POST /up/repos/o/r/releases/7/assets?name=eng-v1.2.3-x86_64-test ",
            "201 Created",
            "{}",
        ),
    ]);
    GitHubClient::with_token(base, "t0k")
        .attach_asset("o", "r", "v1.2.3", FILE, BYTES)
        .unwrap();
    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 2);
    let (head, body) = &seen[1];
    let lower = head.to_ascii_lowercase();
    assert!(lower.contains("authorization: bearer t0k"), "{head}");
    assert!(
        lower.contains("content-type: application/octet-stream"),
        "{head}"
    );
    assert_eq!(body, BYTES);
}

#[test]
fn github_makes_a_file_the_release_already_holds_already() {
    // Mutation: uploading anyway makes a second request the stub does not answer, and the
    // call fails.
    let (base, seen) = scripted(&[(
        "GET /repos/o/r/releases/tags/v1.2.3 ",
        "200 OK",
        "{\"id\":7,\"upload_url\":\"{BASE}/up{?name,label}\",\"assets\":[{\"name\":\"eng-v1.2.3-x86_64-test\"}]}",
    )]);
    GitHubClient::with_token(base, "t0k")
        .attach_asset("o", "r", "v1.2.3", FILE, BYTES)
        .unwrap();
    assert_eq!(seen.lock().unwrap().len(), 1);
}

#[test]
fn github_refuses_where_the_release_is_missing_or_the_upload_fails() {
    // Mutation: treating either as done fails here.
    let (base, _) = scripted(&[(
        "GET /repos/o/r/releases/tags/v1.2.3 ",
        "404 Not Found",
        "{}",
    )]);
    let gone = GitHubClient::with_token(base, "t").attach_asset("o", "r", "v1.2.3", FILE, BYTES);
    assert!(gone.is_err());
    let (base, _) = scripted(&[
        (
            "GET /repos/o/r/releases/tags/v1.2.3 ",
            "200 OK",
            "{\"id\":7,\"upload_url\":\"{BASE}/up{?name,label}\",\"assets\":[]}",
        ),
        ("POST /up?name=", "500 Internal Server Error", "{}"),
    ]);
    let failed = GitHubClient::with_token(base, "t").attach_asset("o", "r", "v1.2.3", FILE, BYTES);
    assert!(
        matches!(failed, Err(ForgeError::UnexpectedStatus { .. })),
        "{failed:?}"
    );
}

#[test]
fn forgejo_uploads_the_bytes_as_a_multipart_attachment_of_the_release() {
    // Mutation: another field name, no file name, a body that is not the multipart form, other
    // bytes than the file's, or no token fails below.
    let (base, seen) = scripted(&[
        (
            "GET /repos/o/r/releases/tags/v1.2.3 ",
            "200 OK",
            "{\"id\":9,\"assets\":[]}",
        ),
        (
            "POST /repos/o/r/releases/9/assets?name=eng-v1.2.3-x86_64-test ",
            "201 Created",
            "{}",
        ),
    ]);
    ForgejoClient::with_token(base, "t0k")
        .attach_asset("o", "r", "v1.2.3", FILE, BYTES)
        .unwrap();
    let seen = seen.lock().unwrap();
    let (head, body) = &seen[1];
    let lower = head.to_ascii_lowercase();
    assert!(lower.contains("authorization: token t0k"), "{head}");
    let boundary = lower
        .split("content-type: multipart/form-data; boundary=")
        .nth(1)
        .and_then(|rest| rest.lines().next())
        .expect("a multipart content type")
        .trim()
        .to_string();
    let boundary = head
        .to_ascii_lowercase()
        .find(&boundary)
        .map(|at| head[at .. at + boundary.len()].to_string())
        .unwrap();
    let text = String::from_utf8_lossy(body);
    assert!(text.starts_with(&format!("--{boundary}\r\n")), "{text}");
    assert!(
        text.contains(&format!("name=\"attachment\"; filename=\"{FILE}\"\r\n")),
        "{text}"
    );
    assert!(text.ends_with(&format!("\r\n--{boundary}--\r\n")), "{text}");
    let at = body
        .windows(BYTES.len())
        .position(|w| w == BYTES)
        .expect("the bytes are in it");
    assert_eq!(&body[at .. at + BYTES.len()], BYTES);
}

#[test]
fn forgejo_makes_a_file_the_release_already_holds_already() {
    // Mutation: uploading anyway makes a second request the stub does not answer.
    let (base, seen) = scripted(&[(
        "GET /repos/o/r/releases/tags/v1.2.3 ",
        "200 OK",
        "{\"id\":9,\"assets\":[{\"name\":\"eng-v1.2.3-x86_64-test\"}]}",
    )]);
    ForgejoClient::with_token(base, "t")
        .attach_asset("o", "r", "v1.2.3", FILE, BYTES)
        .unwrap();
    assert_eq!(seen.lock().unwrap().len(), 1);
}

#[test]
fn forgejo_refuses_where_the_release_is_missing() {
    let (base, _) = scripted(&[(
        "GET /repos/o/r/releases/tags/v1.2.3 ",
        "404 Not Found",
        "{}",
    )]);
    assert!(
        ForgejoClient::with_token(base, "t")
            .attach_asset("o", "r", "v1.2.3", FILE, BYTES)
            .is_err()
    );
}

#[test]
fn github_names_the_files_a_release_holds_and_a_missing_release_as_none() {
    // Mutation: a release with no files answered as none, a missing release answered as an
    // error or as a release with no files, a name read from another field, or a server's refusal
    // taken for a missing release fails here.
    let (base, _) = scripted(&[(
        "GET /repos/o/r/releases/tags/v1.2.3 ",
        "200 OK",
        "{\"id\":7,\"upload_url\":\"{BASE}/up{?name,label}\",\"assets\":[{\"name\":\"a\"},{\"name\":\"b\"}]}",
    )]);
    let held = GitHubClient::with_token(base, "t").release_files("o", "r", "v1.2.3");
    assert_eq!(held.unwrap(), Some(vec!["a".to_string(), "b".to_string()]));
    let (base, _) = scripted(&[(
        "GET /repos/o/r/releases/tags/v1.2.3 ",
        "200 OK",
        "{\"id\":7,\"assets\":[]}",
    )]);
    let held = GitHubClient::with_token(base, "t").release_files("o", "r", "v1.2.3");
    assert_eq!(held.unwrap(), Some(Vec::new()));
    let (base, _) = scripted(&[(
        "GET /repos/o/r/releases/tags/v1.2.3 ",
        "404 Not Found",
        "{}",
    )]);
    let gone = GitHubClient::with_token(base, "t").release_files("o", "r", "v1.2.3");
    assert_eq!(gone.unwrap(), None);
    let (base, _) = scripted(&[(
        "GET /repos/o/r/releases/tags/v1.2.3 ",
        "500 Internal Server Error",
        "{}",
    )]);
    let failed = GitHubClient::with_token(base, "t").release_files("o", "r", "v1.2.3");
    assert!(failed.is_err(), "{failed:?}");
}

#[test]
fn forgejo_names_the_files_a_release_holds_and_a_missing_release_as_none() {
    // Mutation: as for the other forge.
    let (base, _) = scripted(&[(
        "GET /repos/o/r/releases/tags/v1.2.3 ",
        "200 OK",
        "{\"id\":9,\"assets\":[{\"name\":\"a\"},{\"name\":\"b\"}]}",
    )]);
    let held = ForgejoClient::with_token(base, "t").release_files("o", "r", "v1.2.3");
    assert_eq!(held.unwrap(), Some(vec!["a".to_string(), "b".to_string()]));
    let (base, _) = scripted(&[(
        "GET /repos/o/r/releases/tags/v1.2.3 ",
        "404 Not Found",
        "{}",
    )]);
    let gone = ForgejoClient::with_token(base, "t").release_files("o", "r", "v1.2.3");
    assert_eq!(gone.unwrap(), None);
    let (base, _) = scripted(&[(
        "GET /repos/o/r/releases/tags/v1.2.3 ",
        "500 Internal Server Error",
        "{}",
    )]);
    let failed = ForgejoClient::with_token(base, "t").release_files("o", "r", "v1.2.3");
    assert!(failed.is_err(), "{failed:?}");
}
