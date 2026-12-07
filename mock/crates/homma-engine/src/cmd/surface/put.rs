//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface put <id>`: the value of a `produced` row of the bound seat,
//! handed in as JSON on standard input and written to both places the
//! generator reaches. A session with no binding is refused before any row or
//! the value is read: nothing is written, and one line says so.

use anyhow::{Result, anyhow};
use homma_core::Config;

use super::{Printer, bound};
use crate::cmd::Outcome;

/// `homma surface put <id>`.
pub fn put(cfg: &Config, _id: &str, out: &mut Printer) -> Result<Outcome> {
    if bound(cfg, out)?.is_none() {
        return Ok(Outcome::Ok);
    }
    Err(anyhow!(
        "the put of a bound seat is not built yet, so nothing is written"
    ))
}
