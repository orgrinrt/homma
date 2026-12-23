//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A command with a counted flag has no line.

#[path = "tool/mod.rs"]
mod tool;

use tool::*;

fn main() {
    let _ = Line::<Counted, set![Tool]>::new().typed();
}
