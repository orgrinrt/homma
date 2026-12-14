//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma seat ...`: the seat a session runs on.
//!
//! `bind` reads the role, composes the seat from the checked-out head and
//! writes the binding record, `homma/seat.toml` under the clone's common git
//! directory, so a sub-agent working in a worktree of the same clone finds its
//! session's record. Every verb that answers for a session after its start
//! answers from that record.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use homma_core::release::git;
use homma_org::seats::Rows;

use crate::cmd::Outcome;

mod against;
mod bind;
mod bound;
mod compose;
mod denied;
mod given;
mod identity;
mod lines;
mod offered;
mod record;
mod source;

pub(crate) use against::contained;
pub use bind::bind;
pub(crate) use bind::bind_written;
pub use bound::may_dispatch;
pub(crate) use bound::{OTHERWISE, RecordUnread, bound_record, otherwise, read_record, rows_now};
pub use compose::check;
pub(crate) use compose::{Composing, composed, composing, named, of_role, role_ids};
pub use denied::denied;
pub use given::given;
pub use identity::identity;
pub(crate) use offered::of_seat;
pub use offered::offered;
pub(crate) use record::{Recorded, RecordedRepository, RecordedStep};
pub(crate) use source::{content, layer_files, source, with_host};

/// Where the binding record lies under the common git directory.
const RECORD: &str = "homma/seat.toml";

/// The word the record holds for a seat a role's classes form.
pub(crate) const FORMED: &str = "formed";

/// Print each refusal, one a line.
fn say<R: std::fmt::Display>(refused: &[R]) -> Outcome {
    for r in refused {
        println!("{r}");
    }
    Outcome::Exit(1)
}

/// Where the binding record of the clone at `root` lies.
pub(crate) fn record_path(root: &Path) -> Result<PathBuf> {
    Ok(git::common_dir(root)?.join(RECORD))
}

/// Every row file of homma's kinds the rows were read from, by its path under the content root.
pub(crate) fn row_files(rows: &Rows) -> BTreeSet<&str> {
    rows.seats()
        .values()
        .map(|r| r.file.as_str())
        .chain(rows.classes().values().map(|r| r.file.as_str()))
        .chain(rows.roles().values().map(|r| r.file.as_str()))
        .chain(rows.keys().values().map(|r| r.place().file()))
        .chain(rows.values().values().map(|r| r.place().file()))
        .collect()
}

/// A digest of the bytes of every row file of homma's kinds the rows were
/// read from and of every list file `[surface] lists` names, each with its
/// path, in the order of their paths.
fn digest(root: &Path, rows: &Rows, lists: &[String]) -> Result<String> {
    let mut files = row_files(rows);
    files.extend(lists.iter().map(String::as_str));
    let mut hash = blake3::Hasher::new();
    for f in files {
        let bytes = std::fs::read(root.join(f)).with_context(|| format!("reading {f}"))?;
        hash.update(f.as_bytes());
        hash.update(&[0]);
        hash.update(&bytes);
        hash.update(&[0]);
    }
    Ok(hash.finalize().to_hex().to_string())
}
