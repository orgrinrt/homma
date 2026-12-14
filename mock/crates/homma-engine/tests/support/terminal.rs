//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma start` run with a pseudo-terminal for its input, as a caller that makes one does: the
//! start's input is the terminal's far end, the test types on the near end, and what the start
//! prints is read as it comes, so a test can answer only after what it asked.

use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::Duration;

use rustix::fs::OFlags;
use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};

use super::bin;
use super::start::environment;

/// How long a test waits for a line the start owes it before it says the line did not come. A
/// bound on a failure, never a wait the passing case is held to.
const OWED: Duration = Duration::from_secs(60);

/// The end of input a terminal gives on an empty line: control-D.
pub const END_OF_INPUT: &[u8] = &[0x04];

/// What the leader of a controlled terminal's session runs: the start it is given, then the wait
/// for its steps, and the start's own exit as its own.
const HELD: &str =
    "\"$@\"; code=$?; \"$1\" --config \"$3\" start wait > /dev/null 2>&1; exit $code";

/// A start running with a terminal for its input.
pub struct Terminal {
    /// The near end, where the test types. Held open until the start has ended, since a terminal
    /// whose near end is closed gives its reader no input at all.
    near:  File,
    /// The far end, kept open here so the terminal stands after the start has ended.
    _far:  File,
    child: Child,
    lines: Receiver<String>,
    /// What the start printed so far, a line each.
    seen:  Vec<String>,
}

/// How a start ended: its exit and everything it printed.
pub struct Ended {
    pub code: Option<i32>,
    pub said: String,
}

impl Ended {
    /// Whether some line printed holds `part`.
    pub fn says(&self, part: &str) -> bool {
        self.said.lines().any(|l| l.contains(part))
    }
}

/// `homma start <args>` over `root` with a terminal for its input and `vars` in its environment.
pub fn begin(root: &Path, args: &[&str], vars: &[(&str, &str)]) -> Terminal {
    launch(root, args, vars, false)
}

/// The same, with the terminal the controlling terminal of a session of the start's own, as a
/// start a person runs at a shell has: a program of the start that opens the terminal finds it.
pub fn begin_controlled(root: &Path, args: &[&str], vars: &[(&str, &str)]) -> Terminal {
    launch(root, args, vars, true)
}

fn launch(root: &Path, args: &[&str], vars: &[(&str, &str)], controlling: bool) -> Terminal {
    std::fs::create_dir_all(super::surface::config(root)).unwrap();
    let near = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY).expect("a pseudo-terminal");
    grantpt(&near).expect("the far end granted");
    unlockpt(&near).expect("the far end unlocked");
    let name = ptsname(&near, Vec::new()).expect("the far end's name");
    let far = File::options()
        .read(true)
        .write(true)
        .custom_flags(OFlags::NOCTTY.bits().cast_signed())
        .open(std::ffi::OsStr::from_bytes(name.to_bytes()))
        .expect("the far end opens");
    let mut command = if controlling {
        // The session's leader stays until the steps have ended: a leader that ends takes its
        // terminal's hangup to the process group the steps' process starts in.
        let mut wrapped = Command::new("setsid");
        wrapped
            .args(["--ctty", "--wait", "sh", "-c", HELD, "sh"])
            .arg(bin().get_program());
        wrapped
    } else {
        Command::new(bin().get_program())
    };
    command
        .arg("--config")
        .arg(root.join("homma.toml"))
        .arg("start")
        .args(args)
        .current_dir(root)
        .env_remove("CLAUDE_PROJECT_DIR");
    for (name, value) in environment(root, vars) {
        match value {
            Some(value) => command.env(name, value),
            None => command.env_remove(name),
        };
    }
    let mut child = command
        .stdin(Stdio::from(far.try_clone().expect("the far end is shared")))
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("the engine starts");
    let out = child.stdout.take().expect("its output");
    let (send, lines) = channel();
    std::thread::spawn(move || {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            if send.send(line).is_err() {
                return;
            }
        }
    });
    Terminal {
        near: File::from(near),
        _far: far,
        child,
        lines,
        seen: Vec::new(),
    }
}

impl Terminal {
    /// The lines the start has printed, read until `wanted` holds of them all.
    ///
    /// # Panics
    /// The start ended or went quiet for [`OWED`] before `wanted` held.
    pub fn until(&mut self, wanted: impl Fn(&[String]) -> bool) -> Vec<String> {
        while !wanted(&self.seen) {
            match self.lines.recv_timeout(OWED) {
                Ok(line) => self.seen.push(line),
                Err(RecvTimeoutError::Timeout) => {
                    panic!(
                        "the start printed no more for a minute; it printed {:?}",
                        self.seen
                    )
                },
                Err(RecvTimeoutError::Disconnected) => {
                    panic!(
                        "the start ended before it printed what was owed; it printed {:?}",
                        self.seen
                    )
                },
            }
        }
        self.seen.clone()
    }

    /// `bytes` typed at the terminal.
    pub fn type_in(&mut self, bytes: &[u8]) {
        self.near
            .write_all(bytes)
            .expect("the terminal takes input");
    }

    /// A line `text` typed at the terminal and sent.
    pub fn line(&mut self, text: &str) {
        self.type_in(format!("{text}\n").as_bytes());
    }

    /// The start waited for until it ends, with all it printed.
    ///
    /// # Panics
    /// The start printed nothing for [`OWED`] and did not end, or did not end within [`OWED`] of
    /// its last line; it is killed first.
    pub fn end(mut self) -> Ended {
        loop {
            match self.lines.recv_timeout(OWED) {
                Ok(line) => self.seen.push(line),
                Err(RecvTimeoutError::Disconnected) => break,
                Err(RecvTimeoutError::Timeout) => {
                    self.child.kill().ok();
                    panic!(
                        "the start did not end within a minute; it printed {:?}",
                        self.seen
                    )
                },
            }
        }
        let waited = std::time::Instant::now();
        let code = loop {
            if let Some(status) = self
                .child
                .try_wait()
                .expect("the start is asked for its end")
            {
                break status.code();
            }
            if waited.elapsed() >= OWED {
                self.child.kill().ok();
                panic!(
                    "the start closed its output and did not end within a minute; it printed {:?}",
                    self.seen
                );
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        };
        Ended {
            code,
            said: self.seen.join("\n"),
        }
    }
}
