//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! One value of a flag given many times is given once.

#[path = "tool/mod.rs"]
mod tool;

use tool::*;

fn main() {
    let _ = Line::<Say, set![Tool]>::new()
        .with_one_of::<Many, _>(text("a"))
        .with_one_of::<Many, _>(text("b"))
        .typed();
}
