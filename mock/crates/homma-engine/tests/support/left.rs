//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a program of a step leaves running: the process ids it wrote into a file, whether each is
//! alive, and a guard that ends them when a test ends, so a test that fails leaves nothing of what
//! its own steps started running.

use std::path::Path;

/// Whether a process of `pid` is there and not yet a zombie.
pub fn alive(pid: &str) -> bool {
    std::fs::read_to_string(format!("/proc/{pid}/stat"))
        .ok()
        .and_then(|s| s.rsplit(')').next().map(|r| r.trim_start().to_string()))
        .is_some_and(|rest| !rest.starts_with('Z'))
}

/// The process ids a program of a step wrote into `file` under `root`, one a line.
pub fn written(root: &Path, file: &str) -> Vec<String> {
    std::fs::read_to_string(root.join(file))
        .map(|t| t.split_whitespace().map(str::to_string).collect())
        .unwrap_or_default()
}

/// Ends the process of each id in `file` under `root` when dropped.
pub struct Reaper<'a>(pub &'a Path, pub &'a str);

impl Drop for Reaper<'_> {
    fn drop(&mut self) {
        for pid in written(self.0, self.1) {
            let _ = std::process::Command::new("kill")
                .args(["-KILL", &pid])
                .status();
        }
    }
}
