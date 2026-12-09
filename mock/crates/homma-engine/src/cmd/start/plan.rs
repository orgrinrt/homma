//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma start plan [<seat or role>]`: the order a seat's start runs where every step passes,
//! one step a line by its id. It writes nothing.

use std::path::Path;

use anyhow::Result;
use homma_api::Workspace;
use homma_core::Config;
use homma_org::seats::{self, SeatOf};

use crate::cmd::{Outcome, seat};

/// The plan of the seat or role `name`, or of the bound seat where none is named.
///
/// # Errors
/// The rows or the binding record cannot be read.
pub fn plan(cfg: &Config, manifest: &Path, ws: &Workspace, name: Option<&str>) -> Result<Outcome> {
    let ids: Vec<String> = match name {
        None => {
            let Some(bound) = seat::bound_record(&cfg.workspace.path)? else {
                println!("no seat is bound, so there is no plan: name a seat or a role");
                return Ok(Outcome::Exit(1));
            };
            bound.composed.plan.iter().map(|s| s.id.clone()).collect()
        },
        Some(name) => {
            let src = seat::source(cfg, manifest)?;
            let rows = match seats::load(&src.content) {
                Ok(rows) => rows,
                Err(refused) => {
                    for r in &refused {
                        println!("{r}");
                    }
                    return Ok(Outcome::Exit(1));
                },
            };
            let composed = if rows.roles().contains_key(name) {
                seat::of_role(&rows, ws, name)
            } else if rows.seats().contains_key(name) {
                seats::check(&rows, ws, &[name.to_string()])
                    .map_err(|refused| refused.iter().map(ToString::to_string).collect())
                    .and_then(|seats| {
                        seats
                            .into_iter()
                            .find(|s| *s.of() == SeatOf::Seat(name.to_string()))
                            .ok_or_else(|| vec![format!("no seat is composed for `{name}`")])
                    })
            } else {
                Err(vec![format!("no seat and no role is named `{name}`")])
            };
            match composed {
                Ok(composed) => composed.plan().iter().map(|s| s.id.clone()).collect(),
                Err(lines) => {
                    for l in &lines {
                        println!("{l}");
                    }
                    return Ok(Outcome::Exit(1));
                },
            }
        },
    };
    for id in ids {
        println!("{id}");
    }
    Ok(Outcome::Ok)
}
