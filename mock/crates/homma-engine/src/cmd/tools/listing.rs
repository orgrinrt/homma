//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma tools rows`: the tool rows of the content repository, one line each, with the lines a seat
//! is given for them.
//!
//! A line is made by [`homma_org::seats::tool_lines`] from the row and `[start] shell_tool`, the one
//! function that makes the line a seat is given, so it is never made twice here. Where the key is
//! unset the lines are left out and the print says so.

use std::io::Write;
use std::path::Path;

use anyhow::Result;
use homma_core::Config;
use homma_org::seats::{self, Rows, ToolRow};
use serde::Serialize;

use crate::cli::OutputFormat;
use crate::cmd::{Outcome, seat};
use crate::output::{HumanRender, emit};

/// One tool row as printed.
#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Printed {
    /// The row's id.
    pub id:         String,
    /// The words after `homma` that run it.
    pub verb:       String,
    /// `host` or `workspace`.
    pub reach:      String,
    /// The command the row runs.
    pub command:    String,
    /// The host's tools it stands in for.
    pub stands_for: Vec<String>,
    /// The lines a seat is given for it, none where `[start] shell_tool` is unset.
    pub line:       Option<Vec<String>>,
}

/// The rows as printed, in the order of their ids.
#[derive(Debug, Serialize)]
#[serde(transparent)]
pub struct Listing(pub Vec<Printed>);

impl Listing {
    /// Each tool row of `rows`, its lines made by the function that makes them for a seat.
    pub fn of(rows: &Rows) -> Self {
        let shell = rows.shell_tool();
        Self(rows.tools().values().map(|t| printed(shell, t)).collect())
    }
}

fn printed(shell: Option<&str>, t: &ToolRow) -> Printed {
    let verb = t.verb.join(" ");
    Printed {
        command: format!("homma {verb}"),
        id: t.id.clone(),
        line: shell.map(|s| seats::tool_lines(s, t)),
        reach: t.reach.as_str().to_string(),
        stands_for: t.stands_for.clone(),
        verb,
    }
}

impl HumanRender for Listing {
    /// One row a line, its six fields apart by a tab: id, verb, reach, command, what it stands in
    /// for and its lines, each list joined by `, `.
    fn render_human(&self, out: &mut dyn Write) -> std::io::Result<()> {
        for (i, p) in self.0.iter().enumerate() {
            if i > 0 {
                writeln!(out)?;
            }
            write!(
                out,
                "{}\t{}\t{}\t{}\t{}\t{}",
                p.id,
                p.verb,
                p.reach,
                p.command,
                p.stands_for.join(", "),
                p.line.as_ref().map(|l| l.join(", ")).unwrap_or_default()
            )?;
        }
        Ok(())
    }
}

/// `homma tools rows`: the tool rows printed, and a line on standard error where `[start]
/// shell_tool` is unset and their lines are left out.
///
/// # Errors
/// The rows do not read or the listing cannot be written.
pub fn run(cfg: &Config, manifest: &Path, format: OutputFormat) -> Result<Outcome> {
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
    let listing = Listing::of(&rows);
    if rows.shell_tool().is_none() && !listing.0.is_empty() {
        eprintln!("`[start] shell_tool` is unset, so the lines of the rows are left out");
    }
    emit(&listing, format)?;
    Ok(Outcome::Ok)
}
