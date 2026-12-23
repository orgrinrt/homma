//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A line without a flag that must be given is not written out.

#[path = "tool/mod.rs"]
mod tool;

use tool::*;

fn main() {
    let _ = Line::<Owing, set![Tool]>::new().typed();
}
