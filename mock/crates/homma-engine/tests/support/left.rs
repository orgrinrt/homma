//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a program of a step leaves running: the process ids it wrote into a file with the start
//! time of each, whether each is still the process written and alive, and a guard that ends them
//! when a test ends, so a test that fails leaves nothing of what its own steps started running.
//!
//! A number whose process has ended may be given to any other process of the machine. The guard
//! signals a number only while it is still the process that was written: it holds the process by a
//! descriptor of its own, compares its start time with the one written beside the number, and sends
//! the signal through that descriptor, which reaches that process or none.

use std::os::fd::{AsFd, BorrowedFd};
use std::path::Path;

use rustix::process::{Pid, PidfdFlags, Signal, pidfd_open, pidfd_send_signal};

/// A process a program of a step wrote into a file: its number, and the time it started as the
/// system counts it, read in the same line of the program that wrote the number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Left {
    /// The process id.
    pub pid:     String,
    /// The start time, in clock ticks since boot.
    pub started: String,
}

/// The words of a shell program that write the process id `pid`, a shell expression such as `$!`
/// or `$$`, and the start time of its process on a line of `file`.
pub fn noted(pid: &str, file: &str) -> String {
    format!(
        "left_pid={pid}; echo $left_pid $(sed 's/.*) //' /proc/$left_pid/stat | cut -d' ' -f20) >> {file};"
    )
}

/// The fields of `/proc/<pid>/stat` after the program's name, the state first.
fn stat(pid: &str) -> Option<Vec<String>> {
    let text = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let rest = text.rsplit(')').next()?;
    Some(rest.split_whitespace().map(str::to_string).collect())
}

/// The start time of the process of `pid` now, none where no process has the number.
fn started(pid: &str) -> Option<String> {
    stat(pid)?.get(19).cloned()
}

/// Whether the process written is there and not yet a zombie: a process of its number started at
/// the time written beside it.
pub fn alive(left: &Left) -> bool {
    stat(&left.pid).is_some_and(|fields| {
        fields.first().is_some_and(|state| state != "Z") && fields.get(19) == Some(&left.started)
    })
}

/// The words a program wrote into `file` under `root`, split at whitespace.
pub fn written(root: &Path, file: &str) -> Vec<String> {
    std::fs::read_to_string(root.join(file))
        .map(|t| t.split_whitespace().map(str::to_string).collect())
        .unwrap_or_default()
}

/// The processes a program of a step wrote into `file` under `root` with [`noted`], one a line.
pub fn left(root: &Path, file: &str) -> Vec<Left> {
    std::fs::read_to_string(root.join(file))
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            match line.split_whitespace().collect::<Vec<_>>()[..] {
                [pid, started] => {
                    Some(Left {
                        pid:     pid.to_string(),
                        started: started.to_string(),
                    })
                },
                _ => None,
            }
        })
        .collect()
}

/// Each process written into `file` under `root` that is still the process written, given to
/// `send` with a descriptor that names that process alone. A number no process has, or one a
/// process started at another time has, is given to nothing.
pub fn still_written(root: &Path, file: &str, mut send: impl FnMut(BorrowedFd<'_>, &Left)) {
    for left in left(root, file) {
        let Some(pid) = left.pid.parse().ok().and_then(Pid::from_raw) else {
            continue;
        };
        // The descriptor holds whatever process has the number as it is opened. A start time read
        // after it that is the one written says that process is the one written, and a signal sent
        // through the descriptor reaches it or, once it has ended, nothing.
        let Ok(process) = pidfd_open(pid, PidfdFlags::empty()) else {
            continue;
        };
        if started(&left.pid).as_ref() == Some(&left.started) {
            send(process.as_fd(), &left);
        }
    }
}

/// Ends, when dropped, each process written into `file` under `root` that is still the process
/// written.
pub struct Reaper<'a>(pub &'a Path, pub &'a str);

impl Drop for Reaper<'_> {
    fn drop(&mut self) {
        still_written(self.0, self.1, |process, _| {
            let _ = pidfd_send_signal(process, Signal::KILL);
        });
    }
}
