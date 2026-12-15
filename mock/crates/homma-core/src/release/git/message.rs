//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What an annotated tag says, read apart from the signature a signed one carries after it.

use std::path::Path;

use super::{GitError, trimmed};

/// The message of the annotated tag `tag`, trimmed, with no signature block: a tag made where git
/// signs tags holds one after its message, and a reader of the message wants the text the
/// releaser wrote.
///
/// # Errors
/// What git says where `tag` is not there.
pub fn tag_message(cwd: &Path, tag: &str) -> Result<String, GitError> {
    let whole = trimmed(cwd, &["for-each-ref", "--format=%(contents)", tag])?;
    let signature = trimmed(cwd, &[
        "for-each-ref",
        "--format=%(contents:signature)",
        tag,
    ])?;
    Ok(whole
        .strip_suffix(signature.as_str())
        .unwrap_or(&whole)
        .trim_end()
        .to_owned())
}
