//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A word is made by its value type's reading and no other way.

#[path = "tool/mod.rs"]
mod tool;

use tool::*;

fn main() {
    let _ = Line::<Plain, set![Tool]>::new()
        .with_value::<Limit, _>(Word {
            text: "many".to_string(),
            of:   std::marker::PhantomData,
        })
        .typed();
}
