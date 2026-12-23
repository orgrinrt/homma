//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma wait`.

use kolli::{Switch, Value, command, flag};

use crate::cli::values::{FilePath, ProcessNumber, Seconds};

flag! {
    /// The lock homma itself takes, which is what the shell's `flock` takes. A record lock of `fcntl`
    /// is not seen on Linux. It is asked about at each look and not kept.
    pub Lock: Value<FilePath> = "lock", "Until no process holds the system's lock on this file or directory"
}
flag! { pub Pid: Value<ProcessNumber> = "pid", "Until the process of this number has ended" }
flag! {
    /// There is not whole: for what a command writes, wait on the command, or on a name it renames
    /// into place.
    pub File: Value<FilePath> = "file", "Until this file is there, or, with `--gone`, nothing has its name"
}
flag! { pub Gone: Switch = "gone", "Wait for `--file` to be gone" }
flag! {
    /// A host cuts a call that runs longer than it was given, and a wait cut so says nothing. The
    /// default is under what a call gets that is given no time of its own.
    pub Limit: Value<Seconds> = "limit",
    "The most seconds to wait, `limit_seconds` under `[wait]` where not given; 0 looks once"
}

command! {
    /// One of a lock, a process and a file is waited on, and nothing by a name or a command line, so
    /// a waiter never waits on itself. One line says it came and after how long, or that it was never
    /// there. Exit 1 with one line where it had not come at the limit.
    pub Wait = "wait", "Until a lock is free, a process has ended or a file is there, for at most a time" {
        flags: [Lock, Pid, File, Gone, Limit],
        operands: [],
        sub: [],
    }
}
