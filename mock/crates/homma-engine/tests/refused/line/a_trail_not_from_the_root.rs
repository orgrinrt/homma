//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A line begins with the root, whose name is the program's.

#[path = "tool/mod.rs"]
mod tool;

use tool::*;

fn main() {
    let _ = Line::<Leaf, set![Group]>::new().typed();
}
