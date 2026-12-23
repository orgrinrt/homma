//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A list of at least one is not given none.

#[path = "tool/mod.rs"]
mod tool;

use tool::*;

fn main() {
    let _ = Line::<Read, set![Tool]>::new().operands([]).typed();
}
