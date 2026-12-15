//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use homma_api::{ContainedPath, Root};
use homma_org::surface_keys::{Blessing, Guarded, ListLine, UserRegistration};

fn lines(file: &ContainedPath) -> Result<Vec<ListLine>, String> {
    ListLine::read(file, Guarded::shipped())
}

fn registrations(root: &Root, layers: &[ContainedPath]) -> Result<Vec<UserRegistration>, String> {
    UserRegistration::read(root, layers)
}

fn blessing(layers: &[ContainedPath]) -> Result<Option<Blessing>, String> {
    Blessing::read(layers)
}

fn main() {
    let _ = (lines, registrations, blessing);
}
