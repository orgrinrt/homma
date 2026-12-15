//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The form allowed in the place of a denied call is given by the rows a read gave, never made
//! from a text: neither the tuple form nor the row's own constructor is open to another crate.

use homma_org::surface_keys::{AllowedForm, Shown};

fn from_a_text() -> Shown {
    let by_hand = AllowedForm("SENTINEL".to_string());
    let by_the_row = AllowedForm::of_row("SENTINEL");
    Shown::line().allowed(&by_hand).allowed(&by_the_row)
}

fn main() {
    let _ = from_a_text;
}
