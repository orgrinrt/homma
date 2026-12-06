//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface`: the verbs over the surface of a seat. Every line they
//! print is a line of the printer.

use anyhow::Result;
use homma_core::Config;
use homma_org::surface_keys::{Guarded, Shown};

use crate::cmd::Outcome;

/// The guard of `cfg`: homma's guarded list and the entries `[surface]
/// guarded` adds.
fn guard(cfg: &Config) -> Guarded {
    Guarded::shipped().with_added(&cfg.surface.guarded)
}

/// `homma surface guarded`: the host version homma's list was taken at, then
/// every entry, one a line, homma's first and the added ones after.
pub fn guarded(cfg: &Config) -> Result<Outcome> {
    let guarded = guard(cfg);
    println!(
        "{}",
        Shown::line()
            .said("taken from the vendor's published list at host version")
            .said(guarded.host_version())
    );
    for entry in guarded.entries() {
        println!("{}", Shown::line().levels(entry.levels()));
    }
    Ok(Outcome::Ok)
}
