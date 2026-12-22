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
//! the signal through that descriptor, which reaches that process or none. [`held`] is that hold
//! for any process a test chose by what `/proc` gave of it.

use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::path::{Path, PathBuf};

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

/// What `/proc` gives of a process at one reading: its executable, its group, its session and its
/// start time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seen {
    /// The file it runs, none where the link does not read, as for a process that has ended.
    pub exe:     Option<PathBuf>,
    /// Its process group.
    pub group:   i32,
    /// Its session.
    pub session: i32,
    /// Its start time, in clock ticks since boot.
    pub started: String,
}

/// What `/proc` gives of the process `pid` now, none where no process has the number.
pub fn seen(pid: i32) -> Option<Seen> {
    let fields = stat(&pid.to_string())?;
    Some(Seen {
        exe:     std::fs::read_link(format!("/proc/{pid}/exe")).ok(),
        group:   fields.get(2)?.parse().ok()?,
        session: fields.get(3)?.parse().ok()?,
        started: fields.get(19)?.clone(),
    })
}

/// The process of `pid` held by a descriptor that names it alone, where what `/proc` gives of the
/// number, read after the descriptor is taken, answers `still`; none otherwise. The descriptor holds
/// whatever process has the number as it is opened, and a number given to another process before
/// then is read after it as that other process, so `still` is asked of the process the descriptor
/// holds or of one later still, and a signal sent through the descriptor reaches that process or,
/// once it has ended, nothing.
pub fn held(pid: i32, still: impl FnOnce(&Seen) -> bool) -> Option<OwnedFd> {
    let process = pidfd_open(Pid::from_raw(pid)?, PidfdFlags::empty()).ok()?;
    seen(pid).filter(|now| still(now)).map(|_| process)
}

/// Each process written into `file` under `root` that is still the process written, given to
/// `send` with a descriptor that names that process alone. A number no process has, or one a
/// process started at another time has, is given to nothing.
pub fn still_written(root: &Path, file: &str, mut send: impl FnMut(BorrowedFd<'_>, &Left)) {
    for left in left(root, file) {
        let Ok(pid) = left.pid.parse() else {
            continue;
        };
        if let Some(process) = held(pid, |now| now.started == left.started) {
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
