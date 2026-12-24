//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! Where a write to a path of a repository lands once every link on the way is followed, since that
//! file and not the link is what a commit has to hold.

use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};

/// git's own directory at the root of a repository, or the file a worktree has in its place.
const GIT: &str = ".git";

/// The file a write to `path` lands in, both from the root of the repository at `root`, whether it is
/// there yet or not; or why no commit of the repository can hold it.
pub fn end(root: &Path, path: &str) -> Result<Result<String, &'static str>, Error> {
    let root = root.canonicalize()?;
    let at = followed(root.join(path))?;
    let Ok(within) = at.strip_prefix(&root) else {
        return Ok(Err("it leads out of the repository"));
    };
    if within.components().any(|part| part.as_os_str() == GIT) {
        return Ok(Err("it leads into git's own directory"));
    }
    let mut above = at.ancestors().skip(1).take_while(|dir| *dir != root);
    if above.any(|dir| dir.join(GIT).exists()) {
        return Ok(Err("it leads into a repository of its own"));
    }
    if at.is_dir() {
        return Ok(Err("it leads to a directory"));
    }
    if !at.parent().is_some_and(Path::is_dir) {
        return Ok(Err("it leads into a directory that is not there"));
    }
    Ok(within
        .to_str()
        .map(str::to_string)
        .ok_or("it leads to a name that is not UTF-8"))
}

/// `at` with every link of it followed, one that names nothing yet among them.
fn followed(at: PathBuf) -> Result<PathBuf, Error> {
    let mut at = at;
    loop {
        match at.canonicalize() {
            Err(e) if e.kind() == ErrorKind::NotFound => {},
            // links that lead in a circle are an error here and never come back round
            whole => return whole,
        }
        let (Some(dir), Some(name)) = (at.parent(), at.file_name()) else {
            return Ok(at);
        };
        let dir = followed(dir.to_path_buf())?;
        let there = dir.join(name);
        match std::fs::read_link(&there) {
            // from the link's own directory, or whole where it is absolute
            Ok(to) => at = dir.join(to),
            Err(_) => return Ok(there),
        }
    }
}
