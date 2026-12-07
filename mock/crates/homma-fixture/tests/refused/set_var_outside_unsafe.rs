//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A write of the environment through an `OwnProcess` with no `unsafe` around it, which
//! leaves unsaid that no other thread reads or writes the environment meanwhile.

fn write(own: &homma_fixture::OwnProcess) {
    own.set_var("A", "1");
}

fn main() {
    let _ = write;
}
