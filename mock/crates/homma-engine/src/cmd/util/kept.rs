//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Small files a verb keeps in the clone by key, each stamped when it is read and written beside its
//! place and renamed over it, so a reader never meets half of one.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::{KeptFile, sweep_kept};

/// The text at `path`, its modification time stamped now as the moment it was last read, which is
/// what the sweep expires and orders by. A stamp that fails leaves the hit a hit.
pub(crate) fn read(path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    if let Ok(f) = std::fs::File::options().append(true).open(path) {
        let _ = f.set_modified(SystemTime::now());
    }
    Some(text)
}

/// Keep `text` under `key` in `dir`, which is made where it is missing.
///
/// # Errors
/// Why it could not be written.
pub(crate) fn write(dir: &Path, key: &str, text: &str) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let tmp = dir.join(format!(".{key}.{}", std::process::id()));
    std::fs::write(&tmp, text).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, dir.join(key)).map_err(|e| format!("{}: {e}", dir.display()))
}

/// Take out of `dirs` every file last read more than `expire` before `now`, then the least recently
/// read until the whole is at most `max_bytes`.
///
/// Silent: a file that cannot be read or removed is left where it is. A dot file is a write, in
/// flight or left behind by a run that stopped: never counted, and removed only once past the
/// expiry.
pub(crate) fn sweep(
    dirs: impl IntoIterator<Item = PathBuf>,
    now: SystemTime,
    expire: Duration,
    max_bytes: u64,
) {
    let mut files = Vec::new();
    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        for e in entries.flatten() {
            let Ok(meta) = e.metadata() else { continue };
            if !meta.is_file() {
                continue;
            }
            let Ok(read) = meta.modified() else { continue };
            files.push(KeptFile {
                stamped: read,
                key:     (meta.len(), e.path()),
                bytes:   meta.len(),
                path:    e.path(),
                counted: !e.file_name().as_encoded_bytes().starts_with(b"."),
            });
        }
    }
    sweep_kept(files, now, expire, max_bytes);
}
