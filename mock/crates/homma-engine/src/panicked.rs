//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The panic hook: a panic prints where it happened and a fixed sentence, and
//! never its payload, which can carry a value homma holds.

use std::io::Write;
use std::panic::PanicHookInfo;

/// The sentence a panic prints after its location.
pub(crate) const SAID: &str = "homma stopped on a fault of its own; its message is not printed";

/// Write the location of the panic `info` and the fixed sentence to `out`.
pub(crate) fn report(info: &PanicHookInfo<'_>, out: &mut dyn Write) {
    let _ = match info.location() {
        Some(at) => writeln!(out, "panicked at {}:{}: {SAID}", at.file(), at.line()),
        None => writeln!(out, "panicked: {SAID}"),
    };
}

/// Set the hook for the run.
pub(crate) fn install() {
    std::panic::set_hook(Box::new(|info| report(info, &mut std::io::stderr())));
}
