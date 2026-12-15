//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The control of the refused case: the same write, its promise said, builds.

fn write(own: &homma_fixture::OwnProcess) {
    // SAFETY: a test that calls this has started no thread.
    unsafe { own.set_var("A", "1") };
}

fn main() {
    let _ = write;
}
