//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface write`: the rows and the values the bound seat's classes
//! give, written to both places the generator reaches. A session with no
//! binding is refused before any row is read: nothing is written to either
//! place or either record, and one line says so.

use anyhow::{Result, anyhow};
use homma_core::Config;

use super::{Printer, bound};
use crate::cmd::Outcome;

/// `homma surface write`.
pub fn write(cfg: &Config, out: &mut Printer) -> Result<Outcome> {
    if bound(cfg, out)?.is_none() {
        return Ok(Outcome::Ok);
    }
    Err(anyhow!(
        "the write of a bound seat is not built yet, so nothing is written"
    ))
}
