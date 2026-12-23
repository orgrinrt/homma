//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A process as it is waited on.
//!
//! By its number alone two things go wrong: the number may be another process's by the next look, and
//! one that ended and that its parent has not collected still answers to it. Linux gives a handle on
//! the process itself, which has neither fault and wakes the waiter when the process ends. Elsewhere,
//! and under a kernel that gives none, the number is asked.

use std::time::Duration;

use anyhow::{Result, bail};
use rustix::io::Errno;
use rustix::process::{Pid, test_kill_process};

/// A process that may still run.
pub enum Process {
    /// The process itself.
    #[cfg(target_os = "linux")]
    Held(std::os::fd::OwnedFd),
    /// Whatever has the number when it is asked.
    Numbered(Pid),
}

impl Process {
    /// The process of the number `pid`, none where there is none.
    ///
    /// # Errors
    /// The number is a thread's, or the system does not answer for it.
    pub fn of(pid: Pid) -> Result<Option<Self>> {
        #[cfg(target_os = "linux")]
        {
            use rustix::process::{PidfdFlags, pidfd_open};
            match pidfd_open(pid, PidfdFlags::empty()) {
                Ok(handle) => return Ok(Some(Self::Held(handle))),
                Err(Errno::SRCH) => return Ok(None),
                // what a kernel says of a number that is a thread's, the older ones the second, which
                // they say too of a process that ended while others of its group run on
                Err(Errno::NOENT | Errno::INVAL) => {
                    if runs(pid)? {
                        bail!("{pid} is the number of a thread and of no process")
                    }
                    return Ok(None);
                },
                // a kernel without the call, or a container that is not let make it
                Err(_) => {},
            }
        }
        Self::numbered(pid)
    }

    /// The process of the number `pid` as the number alone gives it.
    fn numbered(pid: Pid) -> Result<Option<Self>> {
        Ok(runs(pid)?.then_some(Self::Numbered(pid)))
    }

    /// Whether it has ended, waited on for at most `left`, or for one `poll` where its number is all
    /// there is to ask.
    pub fn ended_within(&self, left: Duration, poll: Duration) -> Result<bool> {
        match self {
            #[cfg(target_os = "linux")]
            Self::Held(handle) => {
                use rustix::event::{self, PollFd, PollFlags, Timespec};
                let limit = Timespec {
                    tv_sec:  i64::try_from(left.as_secs()).unwrap_or(i64::MAX),
                    tv_nsec: left.subsec_nanos().into(),
                };
                match event::poll(&mut [PollFd::new(handle, PollFlags::IN)], Some(&limit)) {
                    Ok(ready) => Ok(ready > 0),
                    // a signal to the waiter is no end of the wait
                    Err(Errno::INTR) => Ok(false),
                    Err(e) => Err(e.into()),
                }
            },
            Self::Numbered(pid) => {
                std::thread::sleep(poll.min(left));
                Ok(!runs(*pid)?)
            },
        }
    }
}

/// Whether a process has the number `pid`.
fn runs(pid: Pid) -> Result<bool> {
    match runs_by(test_kill_process(pid)) {
        Ok(runs) => Ok(runs),
        Err(e) => bail!("asking whether {pid} runs: {e}"),
    }
}

/// Whether a process runs, by what the system said to a signal that is none. One that may not be
/// signalled refuses it, and runs.
const fn runs_by(said: Result<(), Errno>) -> Result<bool, Errno> {
    match said {
        Ok(()) | Err(Errno::PERM) => Ok(true),
        Err(Errno::SRCH) => Ok(false),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOOK: Duration = Duration::from_millis(20);

    fn pid(of: &std::process::Child) -> Pid {
        Pid::from_child(of)
    }

    // Mutation that fails it: the number asked once and never again.
    #[test]
    fn a_process_asked_by_its_number_runs_until_nothing_has_the_number() {
        let mut child = std::process::Command::new("sleep")
            .arg("60")
            .spawn()
            .unwrap();
        let process = Process::numbered(pid(&child)).unwrap().unwrap();
        assert!(!process.ended_within(LOOK, LOOK).unwrap());
        child.kill().unwrap();
        let of = pid(&child);
        child.wait().unwrap();
        assert!(process.ended_within(LOOK, LOOK).unwrap());
        assert!(Process::numbered(of).unwrap().is_none());
    }

    // Mutation that fails it: a refusal to signal read as an end, or any other failure as one.
    #[test]
    fn only_no_such_process_is_an_end() {
        assert_eq!(runs_by(Ok(())), Ok(true));
        assert_eq!(runs_by(Err(Errno::PERM)), Ok(true));
        assert_eq!(runs_by(Err(Errno::SRCH)), Ok(false));
        assert_eq!(runs_by(Err(Errno::INVAL)), Err(Errno::INVAL));
    }

    // Mutation that fails it, under a kernel that says of it what it says of a thread: that taken as
    // a thread's number.
    #[test]
    fn a_process_that_ended_while_its_group_runs_on_is_none() {
        use std::os::unix::process::CommandExt as _;
        let leader = std::process::Command::new("sh")
            .args(["-c", "sleep 60 > /dev/null 2>&1 & echo $!"])
            .process_group(0)
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let ended = pid(&leader);
        let out = leader.wait_with_output().unwrap();
        let left = std::str::from_utf8(&out.stdout).unwrap().trim();
        let left = Pid::from_raw(left.parse().unwrap()).unwrap();
        let none = Process::of(ended).map(|process| process.is_none());
        rustix::process::kill_process(left, rustix::process::Signal::KILL).unwrap();
        assert!(none.unwrap());
    }

    // Mutation that fails it: a thread's number read as no process, which would end a wait at once.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_thread_s_number_is_refused() {
        let (say, hear) = std::sync::mpsc::channel();
        let (end, ends) = std::sync::mpsc::channel::<()>();
        let thread = std::thread::spawn(move || {
            // `<process>/task/<thread>`
            let own = std::fs::read_link("/proc/thread-self").unwrap();
            let number = own.file_name().unwrap().to_str().unwrap();
            say.send(Pid::from_raw(number.parse().unwrap()).unwrap())
                .unwrap();
            let _ = ends.recv();
        });
        let refused = Process::of(hear.recv().unwrap()).err().unwrap();
        assert!(refused.to_string().contains("of a thread"), "{refused}");
        drop(end);
        thread.join().unwrap();
    }
}
