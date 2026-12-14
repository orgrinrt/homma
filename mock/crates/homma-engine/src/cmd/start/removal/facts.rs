//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The facts a removal's child reads at the run and hands the one function of what is protected:
//! the files it guards by device and inode, the engine's own executable, the directory the launcher
//! builds the engine in, the launcher's own executable and the floor programs, each resolved
//! through the search path as the session resolves it; and the mount points the mount table names.

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};

use homma_org::seats::{FileId, Guard, Guarded};

/// The program a floor always holds, whatever `[start] floor_programs` says.
const GIT: &str = "git";

/// The name the launcher is run by.
const LAUNCHER: &str = "homma";

/// How many links a resolution follows before it gives up on a name.
const HOPS: usize = 40;

/// The file `meta` describes, by its device and inode.
fn id_of(meta: &std::fs::Metadata) -> FileId {
    FileId::new(meta.dev(), meta.ino())
}

/// The name `name` resolved as the search path `search` resolves it: the first executable file of
/// that name in the order of its directories, each link on the way followed to the file it ends at.
/// The file and every link passed, none where no directory holds one.
pub(super) fn resolved(name: &str, search: &OsStr) -> Vec<FileId> {
    for dir in std::env::split_paths(search).filter(|d| !d.as_os_str().is_empty()) {
        let mut at = dir.join(name);
        let mut passed = Vec::new();
        for _ in 0 .. HOPS {
            let Ok(meta) = std::fs::symlink_metadata(&at) else {
                break;
            };
            if meta.file_type().is_symlink() {
                passed.push(id_of(&meta));
                let Ok(target) = std::fs::read_link(&at) else {
                    break;
                };
                at = at.parent().map_or(target.clone(), |p| p.join(&target));
                continue;
            }
            if meta.is_file() && meta.permissions().mode() & 0o111 != 0 {
                passed.push(id_of(&meta));
                return passed;
            }
            break;
        }
    }
    Vec::new()
}

/// What the run guards by device and inode: the engine's own executable, the directory the launcher
/// builds the engine in where it is there, the launcher's own executable, and `git` and each
/// program `floor` names, each resolved through `search` with the links passed.
pub(super) fn guarded(floor: &[String], search: Option<&OsStr>, built: Option<&Path>) -> Guarded {
    let mut guarded = Guarded::new();
    if let Ok(meta) = std::env::current_exe().and_then(std::fs::metadata) {
        guarded.guard(id_of(&meta), Guard::Engine);
    }
    if let Some(meta) = built.and_then(|b| std::fs::metadata(b).ok()) {
        guarded.guard(id_of(&meta), Guard::Built);
    }
    let Some(search) = search else {
        return guarded;
    };
    for file in resolved(LAUNCHER, search) {
        guarded.guard(file, Guard::Launcher);
    }
    let names = std::iter::once(GIT).chain(floor.iter().map(String::as_str));
    for name in names {
        for file in resolved(name, search) {
            guarded.guard(file, Guard::Floor);
        }
    }
    guarded
}

/// The mount points the mount table the system gives this process names, by path; none where it
/// does not read.
pub(super) fn mounts() -> BTreeSet<PathBuf> {
    let Ok(text) = std::fs::read_to_string("/proc/self/mountinfo") else {
        return BTreeSet::new();
    };
    text.lines()
        .filter_map(|line| line.split(' ').nth(4))
        .map(|point| PathBuf::from(unescaped(point)))
        .collect()
}

/// A field of the mount table, which writes a space, a tab, a newline and a backslash as three octal
/// digits after a backslash.
fn unescaped(field: &str) -> String {
    let bytes = field.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let octal = (bytes[i] == b'\\' && i + 4 <= bytes.len())
            .then(|| std::str::from_utf8(&bytes[i + 1 .. i + 4]).ok())
            .flatten()
            .and_then(|digits| u8::from_str_radix(digits, 8).ok());
        match octal {
            Some(value) => {
                out.push(value);
                i += 4;
            },
            None => {
                out.push(bytes[i]);
                i += 1;
            },
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::unescaped;

    // Fails where an escaped space of the mount table is read as its four characters.
    #[test]
    fn removal_mount_table_fields_are_unescaped() {
        assert_eq!(unescaped(r"/mnt/a\040b"), "/mnt/a b");
        assert_eq!(unescaped("/plain"), "/plain");
    }
}

/// Every mount point among `mounts` as a set of paths, for the walk to ask by path.
pub(super) type Mounts = BTreeSet<PathBuf>;
