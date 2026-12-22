//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The messages of the commits a release carries, held to what the workspace
//! declares and to no token shape. A finding names a commit and never quotes it.

use std::collections::BTreeSet;
use std::path::Path;

use homma_api::{CheckSeverity, CommitId, CommitTexts, Finding};

use super::git::{self, GitError};
use super::hygiene::SECRET_PATTERN;

/// The id every finding over a commit's message carries.
pub const ID: &str = "hist.text";

/// The findings over the commits of `from..trunk`, or of everything `trunk` reaches with no
/// `from`, newest first: an error each, and a warning for a commit `texts` keeps.
///
/// # Errors
/// git could not read the commits, `trunk` naming none among the reasons.
pub fn findings(
    root: &Path,
    repo: &str,
    texts: &CommitTexts,
    from: Option<&str>,
    trunk: &str,
) -> Result<Vec<Finding>, GitError> {
    let range = from.map_or_else(|| trunk.to_string(), |f| format!("{f}..{trunk}"));
    let shaped = holding_a_token_shape(root, &range)?;
    let rows: Vec<_> = texts.rows.iter().filter(|r| r.is_for(repo)).collect();
    // a message holds no NUL, so four fields a commit are read off one stream
    let out = git::trimmed(root, &[
        "log",
        "-z",
        "--format=%H%x00%P%x00%s%x00%B",
        &range,
        "--",
    ])?;
    let fields: Vec<&str> = out.split('\0').collect();
    let mut found = Vec::new();
    for commit in fields.chunks_exact(4) {
        let [sha, parents, subject, message] = commit else { continue };
        let merge = parents.contains(' ');
        let severity = if texts.kept.iter().map(CommitId::as_str).any(|k| k == *sha) {
            CheckSeverity::Warn
        } else {
            CheckSeverity::Error
        };
        let mut say = |why: &str| {
            let short = &sha[.. 8.min(sha.len())];
            found.push(Finding::new(ID, severity, format!("`{short}`: {why}")));
        };
        if shaped.contains(*sha) {
            say("the message holds a token-shaped string");
        }
        for row in rows
            .iter()
            .filter(|r| r.is_broken_by(subject, message, merge))
        {
            say(row.why());
        }
    }
    Ok(found)
}

/// The commits of `range` whose message holds a token shape, read by git with the one pattern
/// tracked files are read with.
fn holding_a_token_shape(root: &Path, range: &str) -> Result<BTreeSet<String>, GitError> {
    let grep = format!("--grep={SECRET_PATTERN}");
    let out = git::trimmed(root, &["log", "-E", &grep, "--format=%H", range, "--"])?;
    Ok(out.lines().map(str::to_string).collect())
}

#[cfg(test)]
#[path = "texts_tests.rs"]
mod tests;
