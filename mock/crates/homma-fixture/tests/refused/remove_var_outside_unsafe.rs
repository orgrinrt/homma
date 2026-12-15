//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A removal from the environment through an `OwnProcess` with no `unsafe` around it, which
//! leaves unsaid that no other thread reads or writes the environment meanwhile.

fn take(own: &homma_fixture::OwnProcess) {
    own.remove_var("A");
}

fn main() {
    let _ = take;
}
