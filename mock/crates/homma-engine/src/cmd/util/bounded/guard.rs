//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What ends a child's group when homma ends before it does, by whatever signal.
//!
//! A child that leads a group of its own is out of reach of a signal sent to homma, and the kill no
//! program handles leaves homma no moment to pass it on. So a process joins the group and waits at the
//! end of a pipe whose other end only this process holds. The system closes that however homma ends,
//! and the guard then kills the group it is in, itself with it.

use std::process::Child;

/// A guard over the group a child leads, itself ended when it is dropped.
#[derive(Debug, Default)]
pub(crate) struct Guard {
    #[cfg(unix)]
    held: Option<(Child, std::io::PipeWriter)>,
}

impl Guard {
    /// A guard in the group `leader` leads, or none where the platform has no groups or the guard did
    /// not start: the call then runs as it would with none.
    #[cfg(unix)]
    pub(crate) fn over(leader: &Child) -> Self {
        use std::os::unix::process::CommandExt;
        use std::process::{Command, Stdio};

        let held = (|| -> std::io::Result<_> {
            let group = i32::try_from(leader.id()).map_err(std::io::Error::other)?;
            let (reader, writer) = std::io::pipe()?;
            // A signal sent to the whole group is the command's to heed and none of the guard's. `read` and
            // `kill` are the shell's own, so nothing is looked up on the path, and `0` is
            // the group the shell is in.
            let guard = Command::new("/bin/sh")
                .args([
                    "-c",
                    "trap '' HUP INT QUIT PIPE ALRM TERM USR1 USR2; read -r _ || kill -KILL 0",
                ])
                .stdin(reader)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .process_group(group)
                .spawn()?;
            Ok((guard, writer))
        })();
        Self {
            held: held.ok(),
        }
    }

    #[cfg(not(unix))]
    pub(crate) fn over(_: &Child) -> Self {
        Self::default()
    }
}

#[cfg(unix)]
impl Drop for Guard {
    fn drop(&mut self) {
        if let Some((mut guard, writer)) = self.held.take() {
            // Ended before the pipe is closed, so it ends nothing; and by a kill, which one stopped by a
            // signal takes and a word on its pipe would wait for.
            let _ = guard.kill();
            let _ = guard.wait();
            drop(writer);
        }
    }
}
