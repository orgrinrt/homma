//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface`: the verbs over the surface of a seat. Every line they
//! print is a line of the printer, or a refusal of the rows, which names a
//! row by its kind, key, field and place and never by a value.

use std::path::Path;

use anyhow::Result;
use homma_api::surface_keys::KeyPlace;
use homma_core::Config;
use homma_org::seats::{self, Rows};
use homma_org::surface_keys::{Guarded, KeyRow, Mark, Said, Shown, SurfaceValue};

use crate::cli::LineFormat;
use crate::cmd::{Outcome, seat};

mod changes;
mod check;
mod drift;
mod env;
mod misses;
mod place;
#[cfg(test)]
mod place_tests;
mod plant;
mod put;
mod unlisted;
mod write;

pub use changes::changes;
pub use check::check;
pub(crate) use check::{Read, Reported, checked, checked_in, entry_of};
pub(crate) use drift::{Drift, SHARED_PLACE};
pub(crate) use place::{lay, read};
pub(crate) use plant::{Planted, Rule, planted};
pub use put::put;
pub(crate) use unlisted::note_host;
pub use unlisted::unlisted;
pub use write::write;
pub(crate) use write::{
    Given,
    home_moved,
    host_config,
    path as settings_path,
    register,
    write_recorded,
};

/// What a verb prints, gathered and printed once in the format asked for.
pub struct Printer {
    format:  LineFormat,
    lines:   Vec<Shown>,
    refused: Vec<String>,
}

impl Printer {
    /// A printer of `format` holding nothing yet.
    pub const fn new(format: LineFormat) -> Self {
        Self {
            format,
            lines: Vec::new(),
            refused: Vec::new(),
        }
    }

    /// Print `line`.
    pub fn line(&mut self, line: Shown) {
        self.lines.push(line);
    }

    /// Whether `line` is printed already.
    fn holds(&self, line: &Shown) -> bool {
        self.lines.contains(line)
    }

    /// Print the refusal `line`, a sentence naming a file by its path and holding none of its text.
    pub(crate) fn refusal(&mut self, line: &str) {
        self.refused.push(line.to_string());
    }

    /// What was gathered so far as text, one line each: the refusals first, then the lines.
    pub(crate) fn texts(&self) -> Vec<String> {
        self.refused
            .iter()
            .cloned()
            .chain(self.lines.iter().map(ToString::to_string))
            .collect()
    }

    /// Print every refusal of a read of the rows.
    fn refused(&mut self, refused: &[seats::Refusal]) {
        self.refused
            .extend(refused.iter().map(|r| r.line().to_string()));
    }

    /// Print what was gathered: one line each as text, or one JSON array of
    /// the printer's lines and nothing else, each refusal said beside it on the
    /// error stream.
    pub fn print(self) -> Result<()> {
        match self.format {
            LineFormat::Text => {
                for r in &self.refused {
                    println!("{r}");
                }
                for l in &self.lines {
                    println!("{l}");
                }
            },
            LineFormat::Json => {
                for r in &self.refused {
                    eprintln!("{r}");
                }
                println!("{}", serde_json::to_string(&self.lines)?);
            },
        }
        Ok(())
    }
}

/// The guard of `cfg`: homma's guarded list and the entries `[surface]
/// guarded` adds.
pub(crate) fn guard(cfg: &Config) -> Guarded {
    Guarded::shipped().with_added(&cfg.surface.guarded)
}

/// The rows of the content repository, or its refusals printed.
fn rows(cfg: &Config, manifest: &Path, out: &mut Printer) -> Result<Option<Rows>> {
    match seats::load(&seat::content(cfg, manifest)?) {
        Ok(rows) => Ok(Some(rows)),
        Err(refused) => {
            out.refused(&refused);
            Ok(None)
        },
    }
}

/// The binding record of the clone at `cfg`'s workspace root, or, where no
/// start bound one, none and the one line of a verb that writes a place for a
/// session with no binding, which reads nothing else and writes nothing.
fn bound(cfg: &Config, out: &mut Printer) -> Result<Option<seat::Recorded>> {
    let record = seat::bound_record(&cfg.workspace.path)?;
    if record.is_none() {
        out.line(Shown::line().said(Said::NO_SEAT_IS_BOUND_SO_NOTHING_IS_WRITTEN));
    }
    Ok(record)
}

/// `homma surface guarded`: the host version homma's list was taken at, then
/// every entry, one a line, homma's first and the added ones after, and last
/// the level under which every setting is refused.
pub fn guarded(cfg: &Config, out: &mut Printer) -> Result<Outcome> {
    let guarded = guard(cfg);
    out.line(
        Shown::line()
            .said(Said::TAKEN_AT_HOST_VERSION)
            .said(Said::host_version()),
    );
    for entry in guarded.entries() {
        out.line(Shown::line().levels(entry.levels()));
    }
    out.line(
        Shown::line()
            .said(Said::EVERY_SETTING_UNDER)
            .levels(guarded.env().levels())
            .said(Said::IS_REFUSED_FOR_A_VARIABLE_S_ROW),
    );
    Ok(Outcome::Ok)
}

/// `homma surface show [<id>]`: each row, or the row of one id, a line, its
/// places under it each with its writer and whether a probe saw the key read
/// there, and its miss rule.
pub fn show(cfg: &Config, manifest: &Path, id: Option<&str>, out: &mut Printer) -> Result<Outcome> {
    let Some(rows) = rows(cfg, manifest, out)? else {
        return Ok(Outcome::Exit(1));
    };
    let shown: Vec<&KeyRow> = rows
        .keys()
        .values()
        .filter(|r| id.is_none_or(|id| r.id().as_str() == id))
        .collect();
    if shown.is_empty() && id.is_some() {
        out.line(Shown::line().said(Said::NO_ROW_OF_THAT_ID));
        return Ok(Outcome::Exit(1));
    }
    for row in shown {
        let line = Shown::line()
            .levels(row.key())
            .open(Mark::OPEN_PAREN)
            .place(row.place())
            .close(Mark::CLOSE_PAREN_COLON)
            .form(row.form());
        out.line(match row.value() {
            Some(v @ (SurfaceValue::Number(_) | SurfaceValue::Flag(_))) => {
                line.said(Said::field(v)).value(v)
            },
            Some(v) => line.value(v),
            None => line.said(Said::GIVEN_BY_CLASSES),
        });
        for (place, homma) in row.writers() {
            let line = Shown::line()
                .said(Said::AT)
                .key_place(place)
                .said(if homma { Said::WRITTEN_BY_HOMMA } else { Said::WRITTEN_BY_HAND })
                .close(Mark::COMMA);
            out.line(if row.seen_read().contains(&place) {
                line.said(Said::SEEN_READ)
            } else {
                line.said(Said::NOT_SEEN_READ)
            });
        }
        match row.miss() {
            Some(homma_api::surface_keys::Miss::Stop(place)) => {
                out.line(
                    Shown::line()
                        .said(Said::MISS_STOP)
                        .key_place(KeyPlace::ByHand(place)),
                );
            },
            Some(homma_api::surface_keys::Miss::Report) => {
                out.line(Shown::line().said(Said::MISS_REPORT));
            },
            None => {},
        }
    }
    Ok(Outcome::Ok)
}

/// `homma surface by-hand`: every place of every row that a person writes,
/// with the key and the value where it is not text.
pub fn by_hand(cfg: &Config, manifest: &Path, out: &mut Printer) -> Result<Outcome> {
    let Some(rows) = rows(cfg, manifest, out)? else {
        return Ok(Outcome::Exit(1));
    };
    for row in rows.keys().values() {
        for (place, homma) in row.writers() {
            if homma {
                continue;
            }
            let line = Shown::line().levels(row.key()).key_place(place);
            out.line(match row.value() {
                Some(v) => line.value(v),
                None => line.said(Said::GIVEN_BY_CLASSES),
            });
        }
    }
    Ok(Outcome::Ok)
}
