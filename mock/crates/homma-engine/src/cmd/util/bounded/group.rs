//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A process group the law runs a child in, as the system names it: the start time of the group's
//! leader and the boot the machine is in, which tell the leader from a process that took its number
//! later, and the one kill the law sends to a group.
//!
//! The system reports both on Linux, the start time in clock ticks since boot as field 22 of
//! `/proc/<pid>/stat` and the boot as `/proc/sys/kernel/random/boot_id`. Elsewhere neither is
//! reported here, so a group recorded there names no start time and is never ended by its record.

/// The start time of the process `pid` as the system reports it, none where there is no process of
/// that number or the system reports none. A process that ended and is not yet reaped still holds
/// its number and its start time.
#[cfg(target_os = "linux")]
#[must_use]
pub(crate) fn started(pid: i32) -> Option<u64> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    // The name in parentheses may hold spaces; the fields after its closing one begin at field 3,
    // so field 22 is the twentieth of them.
    let after = stat.rsplit_once(") ")?.1;
    after.split_whitespace().nth(19)?.parse().ok()
}

/// The start time of a process, which the system reports nowhere but on Linux here.
#[cfg(not(target_os = "linux"))]
#[must_use]
pub(crate) fn started(_pid: i32) -> Option<u64> {
    None
}

/// The boot id the system reports, none where it reports none.
#[cfg(target_os = "linux")]
#[must_use]
pub(crate) fn boot() -> Option<String> {
    let id = std::fs::read_to_string("/proc/sys/kernel/random/boot_id").ok()?;
    let id = id.trim();
    (!id.is_empty()).then(|| id.to_string())
}

/// The boot id, which the system reports nowhere but on Linux here.
#[cfg(not(target_os = "linux"))]
#[must_use]
pub(crate) fn boot() -> Option<String> {
    None
}

/// The kill sent to the group `number`, where the platform has groups. A group already gone has
/// nothing left to end, so the signal's failure says nothing.
pub(crate) fn end(number: i32) {
    #[cfg(unix)]
    {
        if let Some(pid) = rustix::process::Pid::from_raw(number) {
            let _ = rustix::process::kill_process_group(pid, rustix::process::Signal::KILL);
        }
    }
    #[cfg(not(unix))]
    let _ = number;
}
