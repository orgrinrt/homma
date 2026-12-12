//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A remote that asks for a credential, on the loopback address of this machine: a server the test
//! starts and ends itself, which answers a request that carries no credential with a refusal that
//! asks for a basic one. One server refuses every request so; the other serves the repositories of
//! a directory through git's own `http-backend` to a request that carries one. Nothing leaves the
//! machine.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::Duration;

/// The server, ended when it is dropped.
pub struct Asking {
    /// The address a `repository` row names it by.
    pub url: String,
    stop:    Arc<AtomicBool>,
    thread:  Option<JoinHandle<()>>,
}

/// The refusal that asks for a basic credential.
const ASKS: &[u8] = b"HTTP/1.1 401 Unauthorized\r\nWWW-Authenticate: Basic realm=\"fixture\"\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";

/// A server on a port of the loopback address the system gives it, each connection handed to
/// `answer` in turn.
fn serve(answer: impl Fn(TcpStream) + Send + 'static) -> Asking {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a loopback port");
    listener
        .set_nonblocking(true)
        .expect("a listener that polls");
    let port = listener.local_addr().unwrap().port();
    let stop = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&stop);
    let thread = std::thread::spawn(move || {
        while !flag.load(Ordering::Relaxed) {
            let Ok((stream, _)) = listener.accept() else {
                std::thread::sleep(Duration::from_millis(10));
                continue;
            };
            let _ = stream.set_nonblocking(false);
            let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
            answer(stream);
        }
    });
    Asking {
        url: format!("http://127.0.0.1:{port}/lib.git"),
        stop,
        thread: Some(thread),
    }
}

/// The server answering every request with the refusal that asks for a credential.
pub fn asking() -> Asking {
    serve(|mut stream| {
        let mut seen = Vec::new();
        let mut chunk = [0_u8; 1024];
        while !seen.windows(4).any(|w| w == b"\r\n\r\n") {
            match stream.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => seen.extend_from_slice(&chunk[.. n]),
            }
        }
        let _ = stream.write_all(ASKS);
    })
}

/// Where the machine's git keeps its `http-backend`, none where it has none.
pub fn backend() -> Option<PathBuf> {
    let out = super::git().arg("--exec-path").output().ok()?;
    let dir = String::from_utf8(out.stdout).ok()?;
    let path = Path::new(dir.trim()).join("git-http-backend");
    path.is_file().then_some(path)
}

/// One request as the server reads it.
struct Request {
    method:  String,
    target:  String,
    headers: Vec<(String, String)>,
    body:    Vec<u8>,
}

impl Request {
    /// The value of the header `name`, its case aside.
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

/// The request on `reader`: its line, its headers and its body, whole or sent in chunks.
fn request(reader: &mut BufReader<TcpStream>) -> Option<Request> {
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    let mut words = line.split_whitespace();
    let method = words.next()?.to_string();
    let target = words.next()?.to_string();
    let mut headers = Vec::new();
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).ok()?;
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        let (name, value) = line.split_once(':')?;
        headers.push((name.trim().to_string(), value.trim().to_string()));
    }
    let mut req = Request {
        method,
        target,
        headers,
        body: Vec::new(),
    };
    if req
        .header("Transfer-Encoding")
        .is_some_and(|v| v.eq_ignore_ascii_case("chunked"))
    {
        loop {
            let mut size = String::new();
            reader.read_line(&mut size).ok()?;
            let size = usize::from_str_radix(size.trim(), 16).ok()?;
            let mut chunk = vec![0_u8; size + 2];
            reader.read_exact(&mut chunk).ok()?;
            if size == 0 {
                break;
            }
            req.body.extend_from_slice(&chunk[.. size]);
        }
    } else if let Some(length) = req.header("Content-Length") {
        let mut body = vec![0_u8; length.parse().ok()?];
        reader.read_exact(&mut body).ok()?;
        req.body = body;
    }
    Some(req)
}

/// The answer of `http-backend` at `program` to `req`, the repositories under `root` served.
fn backed(program: &Path, root: &Path, req: &Request) -> Vec<u8> {
    let (path, query) = req.target.split_once('?').unwrap_or((&req.target, ""));
    let mut cgi = Command::new(program);
    cgi.env("GIT_PROJECT_ROOT", root)
        .env("GIT_HTTP_EXPORT_ALL", "1")
        .env("REQUEST_METHOD", &req.method)
        .env("PATH_INFO", path)
        .env("QUERY_STRING", query)
        .env("CONTENT_LENGTH", req.body.len().to_string())
        .env("REMOTE_USER", "fixture")
        .env("REMOTE_ADDR", "127.0.0.1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    for (header, var) in [
        ("Content-Type", "CONTENT_TYPE"),
        ("Content-Encoding", "HTTP_CONTENT_ENCODING"),
        ("Git-Protocol", "GIT_PROTOCOL"),
    ] {
        if let Some(value) = req.header(header) {
            cgi.env(var, value);
        }
    }
    let Ok(mut child) = cgi.spawn() else {
        return b"HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            .to_vec();
    };
    let body = req.body.clone();
    let mut input = child.stdin.take().unwrap();
    let writer = std::thread::spawn(move || {
        let _ = input.write_all(&body);
    });
    let out = child
        .wait_with_output()
        .map(|o| o.stdout)
        .unwrap_or_default();
    let _ = writer.join();
    let split = out
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .map(|at| (at, 4))
        .or_else(|| out.windows(2).position(|w| w == b"\n\n").map(|at| (at, 2)));
    let Some((at, gap)) = split else {
        return b"HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            .to_vec();
    };
    let head = String::from_utf8_lossy(&out[.. at]).into_owned();
    let body = &out[at + gap ..];
    let mut status = "200 OK".to_string();
    let mut answer = Vec::new();
    for line in head.lines() {
        match line.split_once(':') {
            Some((name, value)) if name.eq_ignore_ascii_case("Status") => {
                status = value.trim().to_string();
            },
            _ => {
                answer.extend_from_slice(line.as_bytes());
                answer.extend_from_slice(b"\r\n");
            },
        }
    }
    let mut whole = format!("HTTP/1.1 {status}\r\n").into_bytes();
    whole.extend_from_slice(&answer);
    whole.extend_from_slice(
        format!(
            "Content-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        )
        .as_bytes(),
    );
    whole.extend_from_slice(body);
    whole
}

/// The server asking for a credential where a request carries none, and serving the repositories
/// under `root` through `http-backend` at `program` where it carries one.
pub fn answering(program: &Path, root: &Path) -> Asking {
    let (program, root) = (program.to_path_buf(), root.to_path_buf());
    serve(move |stream| {
        let Ok(mut out) = stream.try_clone() else {
            return;
        };
        let mut reader = BufReader::new(stream);
        let Some(req) = request(&mut reader) else {
            return;
        };
        let answer = if req.header("Authorization").is_some() {
            backed(&program, &root, &req)
        } else {
            ASKS.to_vec()
        };
        let _ = out.write_all(&answer);
    })
}

impl Drop for Asking {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
