//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The control of the refused removal: the same call, its promise said, builds.

fn take(own: &homma_fixture::OwnProcess) {
    // SAFETY: a test that calls this has started no thread.
    unsafe { own.remove_var("A") };
}

fn main() {
    let _ = take;
}
