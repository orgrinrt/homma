//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The rows of the files a release built: what a repository that pins the tool takes under
//! `[<pin_key>.<target>]`, made at step 6 from the file, the commit the tag names and the address
//! the file will have on the forge release, written into the tag's message after the tag's name,
//! and printed last. Each field is spelt through the kind the launcher library's crate of
//! contracts holds for it, so no row here has a field that library would not read. [`read`] is the
//! reader of what is written here, beside it.

use super::built_build::{BuildError, BuiltFile};
use super::plan::Plan;
use super::run::{ReleaseError, Setup};
use crate::forge::url;

/// The rows of a tag's message read back, the one reader of them.
#[cfg(unix)]
pub(crate) mod read;
/// The launcher library's manifest store, the reader of rows and the verb that writes them take
/// their text through.
#[cfg(unix)]
pub(crate) mod store;

/// The kinds a row's fields are spelt through, where the launcher library is built.
#[cfg(unix)]
mod kinds {
    use renki_config::{Address, Commit, Sha256, Target};
    use renki_manifest::write_key;

    pub(super) fn commit(text: &str) -> Result<String, String> {
        Result::from(Commit::parse(text))
            .map(|v| v.to_string())
            .map_err(|e| e.to_string())
    }

    pub(super) fn target(text: &str) -> Result<String, String> {
        Result::from(Target::parse(text))
            .map(|v| v.to_string())
            .map_err(|e| e.to_string())
    }

    pub(super) fn address(text: &str) -> Result<String, String> {
        Result::from(Address::parse(text))
            .map(|v| v.to_string())
            .map_err(|e| e.to_string())
    }

    pub(super) fn sha256(text: &str) -> Result<String, String> {
        Result::from(Sha256::parse(text))
            .map(|v| v.to_string())
            .map_err(|e| e.to_string())
    }

    pub(super) fn is_local(text: &str) -> bool {
        Result::from(Address::parse(text)).is_ok_and(|a| a.is_local())
    }

    /// Whether the manifest store writes `segment` as it is in a key, bare.
    pub(super) fn bare(segment: &str) -> bool {
        let mut written = String::new();
        write_key(segment, &mut written).is_ok() && written == segment
    }

    /// The header of the row of `target` under `pin_key`, as the manifest store writes its key.
    pub(super) fn header(pin_key: &str, target: &str) -> Result<String, String> {
        Ok(format!("[{}]", super::store::row_key(pin_key, target)))
    }
}

/// Where the launcher library is not built no field has a kind to be spelt through, so no row is
/// written and a file whose rows would be is refused at its build.
#[cfg(not(unix))]
mod kinds {
    const NOT_BUILT: &str = "the launcher library is not built for this target, so a row cannot \
                             be written through its kinds";

    pub(super) fn commit(_: &str) -> Result<String, String> {
        Err(NOT_BUILT.to_owned())
    }

    pub(super) fn target(_: &str) -> Result<String, String> {
        Err(NOT_BUILT.to_owned())
    }

    pub(super) fn address(_: &str) -> Result<String, String> {
        Err(NOT_BUILT.to_owned())
    }

    pub(super) fn sha256(_: &str) -> Result<String, String> {
        Err(NOT_BUILT.to_owned())
    }

    pub(super) fn bare(_: &str) -> bool {
        false
    }

    pub(super) fn header(_: &str, _: &str) -> Result<String, String> {
        Err(NOT_BUILT.to_owned())
    }
}

/// One file's row, under the key the declaration names and the target the file runs on. A row
/// holds only fields its kinds read, and where it has no `url` it is no whole row of the
/// launcher library's type and every reader of a manifest refuses it until its `url` is added.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pin_key: String,
    target:  String,
    header:  String,
    rev:     String,
    url:     Option<String>,
    sha256:  String,
}

impl Row {
    /// The row of these fields, each spelt through its kind, or the refusal in the kind's words.
    pub fn new(
        pin_key: &str,
        target: &str,
        rev: &str,
        url: Option<&str>,
        sha256: &str,
    ) -> Result<Row, String> {
        let (pin_key, target) = keys(pin_key, target)?;
        Ok(Row {
            header: kinds::header(&pin_key, &target)?,
            pin_key,
            target,
            rev: kinds::commit(rev)?,
            url: url.map(kinds::address).transpose()?,
            sha256: kinds::sha256(sha256)?,
        })
    }

    /// The key the repository takes the row under.
    pub fn pin_key(&self) -> &str {
        &self.pin_key
    }

    /// The target the file runs on.
    pub fn target(&self) -> &str {
        &self.target
    }

    /// The commit the file was built from.
    pub fn rev(&self) -> &str {
        &self.rev
    }

    /// Where the file is on the forge release, where the run wrote it.
    pub fn url(&self) -> Option<&str> {
        self.url.as_deref()
    }

    /// The digest of the file's bytes.
    pub fn sha256(&self) -> &str {
        &self.sha256
    }

    /// Whether the address is a `file:` one, which names a path on one machine.
    #[cfg(unix)]
    pub(crate) fn is_local(&self) -> bool {
        self.url.as_deref().is_some_and(kinds::is_local)
    }

    /// The row as a TOML table, one line each: its header, `rev`, `url` where there is one, and
    /// `sha256`. The header is the key the manifest store writes for the row, so a target whose
    /// name holds a dot is one quoted segment of it.
    pub fn lines(&self) -> Vec<String> {
        let mut lines = vec![self.header.clone()];
        lines.push(format!("rev = \"{}\"", self.rev));
        lines.extend(self.url.iter().map(|u| format!("url = \"{}\"", escaped(u))));
        lines.push(format!("sha256 = \"{}\"", self.sha256));
        lines
    }
}

/// `text` as the inside of a basic string.
fn escaped(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

/// The key and the target of a row, as a header can hold them: the target through its kind, the
/// key as dotted segments each of which the manifest store writes bare.
pub(super) fn keys(pin_key: &str, target: &str) -> Result<(String, String), String> {
    let target = kinds::target(target)?;
    if pin_key.is_empty() || !pin_key.split('.').all(kinds::bare) {
        return Err(format!(
            "`{pin_key}` is no key a table header holds: dotted segments of letters, digits, `_` \
             and `-`"
        ));
    }
    Ok((pin_key.to_owned(), target))
}

/// Step 4's refusal of a file whose row could not be written, before anything is merged: the file
/// named `bin`, keyed `pin_key`, built for `target`.
pub(super) fn refuse_unwritable(bin: &str, pin_key: &str, target: &str) -> Result<(), BuildError> {
    keys(pin_key, target).map(|_| ()).map_err(|why| {
        BuildError::Refused {
            bin: bin.to_string(),
            why: format!("its row cannot be written: {why}"),
        }
    })
}

/// The rows of `files`, built from the commit `rev` the tag names, in the order the files were
/// declared. A row has a `url` where the run attaches and the forge's address of a file on a
/// release is one the address kind reads, and has none otherwise.
pub fn rows(
    setup: &Setup<'_>,
    plan: &Plan,
    files: &[BuiltFile],
    rev: &str,
) -> Result<Vec<Row>, ReleaseError> {
    files
        .iter()
        .map(|f| {
            let address = setup
                .attach
                .then(|| {
                    url::release_download(
                        setup.profile,
                        setup.owner,
                        setup.repo,
                        &plan.tag,
                        &f.name,
                    )
                })
                .flatten()
                .filter(|u| kinds::address(u).is_ok());
            Row::new(&f.pin_key, &f.target, rev, address.as_deref(), &f.sha256).map_err(|why| {
                ReleaseError::Built(BuildError::Refused {
                    bin: f.bin.clone(),
                    why: format!("its row cannot be written: {why}"),
                })
            })
        })
        .collect()
}

/// The rows as the tag's message holds them after its name and as the run prints them last, a
/// table to each row and a line to each field.
pub fn text(rows: &[Row]) -> String {
    rows.iter().flat_map(Row::lines).map(|l| l + "\n").collect()
}

/// The message of the annotated tag `tag`: the tag's name, then the rows where there are any.
pub fn message(tag: &str, rows: &[Row]) -> String {
    if rows.is_empty() {
        return tag.to_string();
    }
    format!("{tag}\n\n{}", text(rows))
}

/// What `message` of a tag holds after its first line, the name: the rows, where there are any.
pub(crate) fn after_name(message: &str) -> &str {
    message.split_once('\n').map_or("", |(_, rest)| rest)
}

/// Off unix no row can be made, so there is nothing for these tests to hold.
#[cfg(all(test, unix))]
#[path = "built_rows_tests.rs"]
mod tests;
