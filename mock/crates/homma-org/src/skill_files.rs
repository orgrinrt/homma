//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What copying a skill's files beside its manifest carries across: a symlink
//! as the link it is, and a file's permissions.

use std::fs;
#[cfg(not(unix))]
use std::io;
use std::path::Path;

use crate::skills::SkillsError;

/// Recreate a symlink rather than following it.
///
/// The link's own text is copied, so a relative one keeps pointing at the same
/// place: the authored and generated trees sit at the same depth under the
/// workspace root, which is what makes that true and is worth knowing before
/// either moves.
#[cfg(unix)]
pub(crate) fn copy_link(src: &Path, dst: &Path) -> Result<(), SkillsError> {
    let target = fs::read_link(src).map_err(|cause| {
        SkillsError::Unreadable {
            path: src.to_path_buf(),
            cause,
        }
    })?;
    std::os::unix::fs::symlink(&target, dst).map_err(|cause| {
        SkillsError::Write {
            path: dst.to_path_buf(),
            cause,
        }
    })
}

/// Where symlinks are not available, the link is skipped and said so.
#[cfg(not(unix))]
pub(crate) fn copy_link(src: &Path, _dst: &Path) -> Result<(), SkillsError> {
    Err(SkillsError::Write {
        path:  src.to_path_buf(),
        cause: io::Error::new(
            io::ErrorKind::Unsupported,
            "a skill carries a symlink and this platform cannot recreate one",
        ),
    })
}

/// Carry a file's permissions across a copy.
#[cfg(unix)]
pub(crate) fn copy_mode(src: &Path, dst: &Path) -> Result<(), SkillsError> {
    use std::os::unix::fs::PermissionsExt;

    let mode = fs::metadata(src)
        .map_err(|cause| {
            SkillsError::Unreadable {
                path: src.to_path_buf(),
                cause,
            }
        })?
        .permissions()
        .mode();
    fs::set_permissions(dst, fs::Permissions::from_mode(mode)).map_err(|cause| {
        SkillsError::Write {
            path: dst.to_path_buf(),
            cause,
        }
    })
}

/// Nothing to carry where the platform has no mode bits.
#[cfg(not(unix))]
pub(crate) fn copy_mode(_src: &Path, _dst: &Path) -> Result<(), SkillsError> {
    Ok(())
}
