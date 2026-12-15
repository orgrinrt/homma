//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A denial's reason is given by the rows a read gave, never made from a text: neither the tuple
//! form nor the row's own constructor is open to another crate.

use homma_org::surface_keys::{DenialReason, Shown};

fn from_a_text() -> Shown {
    let by_hand = DenialReason("SENTINEL".to_string());
    let by_the_row = DenialReason::of_row("SENTINEL");
    Shown::line().reason(&by_hand).reason(&by_the_row)
}

fn main() {
    let _ = from_a_text;
}
