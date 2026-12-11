//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The shared settings file of a clone, a type of its own with no record,
//! which the writer only sweeps. The place it lies at is held here alone, so
//! the writer's own module reaches the file only through its read and its
//! sweep, and never through a write.

use anyhow::Result;
use homma_api::{AbsPath, Denied};
use homma_org::surface_keys::{SharedFile, SharedSweep};
use serde_json::{Map, Value};

use super::{Place, read};

/// The shared `.claude/settings.json` of a clone: a read and a sweep, and no
/// write.
pub(super) struct SharedPlace(Place);

impl SharedPlace {
    /// The shared `settings.json` in the clone's `.claude/` directory
    /// `claude`, which has no record.
    pub(super) fn new(claude: &AbsPath, denied: &Denied) -> Result<Self> {
        Ok(Self(Place::new(claude, "settings.json", None, denied)?))
    }

    /// The object the file holds now, an empty one where there is no file,
    /// or its refusal by path, line and column.
    pub(super) fn held(&self) -> Result<Map<String, Value>> {
        read(self.0.file.as_path())
    }

    /// The file's path, as a line names it.
    pub(super) fn name(&self) -> String {
        self.0.file.to_string()
    }

    /// The sweep of the shared file `file` names, a run of the writer like
    /// any other: under the lock on its directory, every registration of
    /// homma's `sweep` names taken away, nothing set, every other key left as
    /// it was, and the file replaced only where it differs. A sweep is run
    /// only by handing it the shared file's type, the one place it reaches.
    pub(super) fn sweep(&self, _file: SharedFile, sweep: &SharedSweep) -> Result<()> {
        let Self(at) = self;
        let _held = at.lock()?;
        let old = read(at.file.as_path())?;
        let mut new = old.clone();
        sweep.apply(&mut new);
        at.replace(&old, new)
    }
}
