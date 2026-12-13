//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The faults a rehearsal plants over the live rows, in its own memory: for each rule, the variable
//! of the first row the rule takes, and the environment that differs from the real one in that
//! variable alone. Nothing is written anywhere.

use std::path::Path;

use anyhow::Result;
use homma_api::surface_keys::{ByHand, Form, Miss};
use homma_core::Config;
use homma_org::surface_keys::{KeyRow, SurfaceValue};

use super::drift::id_of;
use super::env::Env;
use super::{Printer, rows};
use crate::cli::LineFormat;

/// What a planted fault is, by the rule of the row it is planted over.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Rule {
    /// A variable of a variable row changed to another text.
    Drift,
    /// A by-hand variable of a `stop` row taken out.
    Stop,
    /// A by-hand variable of a `report` row taken out.
    Report,
}

impl Rule {
    /// The rules, in the order they are planted.
    pub(crate) const ALL: [Self; 3] = [Self::Drift, Self::Stop, Self::Report];

    /// The word the rule goes by in a planted fault's word.
    pub(crate) const fn word(self) -> &'static str {
        match self {
            Self::Drift => "drift",
            Self::Stop => "stop",
            Self::Report => "report",
        }
    }
}

/// One fault to plant: its rule, the id of the row it is over, and the environment to run the check
/// over, which differs from the call's in the row's variable alone.
pub(crate) struct Planted {
    /// The rule of the row.
    pub(crate) rule: Rule,
    /// The row's id, as the check names it.
    pub(crate) id:   String,
    /// The environment the fault lives in.
    pub(crate) env:  Env,
}

impl Planted {
    /// The word the fault goes by: its rule and its row.
    pub(crate) fn word(&self) -> String {
        format!("{}:{}", self.rule.word(), self.id)
    }
}

/// The faults the live rows allow, one for each rule that a row takes, and the rules no row takes.
/// Rows that do not read give none and say so by `None`.
pub(crate) fn planted(cfg: &Config, manifest: &Path) -> Result<Option<(Vec<Planted>, Vec<Rule>)>> {
    let mut sink = Printer::new(LineFormat::Text);
    let Some(rows) = rows(cfg, manifest, &mut sink)? else {
        return Ok(None);
    };
    let by_hand = |r: &&KeyRow| {
        r.form() == Form::Variable
            && r.by_hand().contains(&ByHand::EnvDialog)
            && !r.key().as_slice().is_empty()
    };
    let mut made = Vec::new();
    let mut lacking = Vec::new();
    for rule in Rule::ALL {
        let row = rows.keys().values().filter(by_hand).find(|r| {
            match rule {
                Rule::Drift => matches!(r.value(), Some(SurfaceValue::Text(_))),
                Rule::Stop => matches!(r.miss(), Some(Miss::Stop(_))),
                Rule::Report => r.miss() == Some(Miss::Report),
            }
        });
        let Some(row) = row else {
            lacking.push(rule);
            continue;
        };
        let name = row.key().as_slice()[0].as_str();
        let env = match rule {
            Rule::Drift => Env::process().with(name, Some("planted-by-the-rehearsal")),
            Rule::Stop | Rule::Report => Env::process().with(name, None),
        };
        made.push(Planted {
            rule,
            id: id_of(row.key().as_slice()),
            env,
        });
    }
    Ok(Some((made, lacking)))
}
