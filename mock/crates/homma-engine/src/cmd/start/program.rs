//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A program a start runs: its first item a bare name looked up on the session's path, or a path,
//! an absolute one as it is and any other from the content repository's root, run from that root
//! with the session's environment. Never a line handed to a shell.

use std::path::Path;
use std::process::Command;

/// The command for `argv` at `root`, none for an empty list.
pub(crate) fn command(root: &Path, argv: &[String]) -> Option<Command> {
    let (first, rest) = argv.split_first()?;
    let program = if first.contains('/') {
        root.join(first)
    } else {
        Path::new(first).to_path_buf()
    };
    let mut command = Command::new(program);
    command.args(rest).current_dir(root);
    Some(command)
}
