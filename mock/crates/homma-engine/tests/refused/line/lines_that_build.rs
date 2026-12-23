//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Each line the build refuses in the fixtures beside this one, put right in the one thing.

#[path = "tool/mod.rs"]
mod tool;

use tool::*;

fn main() {
    // a flag the command declares
    let _ = Line::<Plain, set![Tool]>::new().with::<Loud, _>().typed();
    // a command under the root
    let _ = Line::<Plain, set![Tool]>::new().typed();
    // a flag with a value given one, of its own type, once, and a switch given bare
    let _ = Line::<Plain, set![Tool]>::new()
        .with_value::<Limit, _>(number("3"))
        .typed();
    // what must be given, given
    let _ = Line::<Owing, set![Tool]>::new()
        .with_value::<Brief, _>(text("b"))
        .typed();
    // the operands the command takes, the last of which it may leave out
    let _ = Line::<Copy, set![Tool]>::new().operand(text("a")).typed();
    let _ = Line::<Copy, set![Tool]>::new()
        .operand(text("a"))
        .operand(text("b"))
        .typed();
    // a command through the group that holds it, from the root
    let _ = Line::<Leaf, set![Group, Tool]>::new().typed();
    // a flag read with a value written onto it, one of many left out, and a tail of none
    let _ = Line::<Say, set![Tool]>::new()
        .with_value::<Kind, _>(text("k"))
        .typed();
    // one value of a flag given many times, and the words of a list
    let _ = Line::<Say, set![Tool]>::new()
        .with_one_of::<Many, _>(text("a"))
        .operands(vec![text("a"), text("b")])
        .unwrap()
        .typed();
}
