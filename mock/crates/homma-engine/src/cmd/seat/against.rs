//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma seat given --against <file>`: the user settings a seat would be given, compared with a
//! settings file by the one comparer, each differing path printed with how it differs and no value.

use std::path::Path;

use anyhow::Result;
use homma_api::surface_keys::Reachable;
use homma_api::{AbsPath, ContainedPath, Root};
use homma_core::Config;
use homma_org::seats::Rows;
use homma_org::surface_keys::{
    Difference,
    Guarded,
    How,
    KeyLevels,
    Kinds,
    Said,
    Shown,
    Step,
    Word,
    compare,
};
use serde_json::{Map, Value};

use crate::cmd::surface::{Given, Printer, host_config, lay, read, settings_path};
use crate::cmd::{Outcome, agent};

/// Compare what `given` gives the user settings with the file `file`, which lies under the
/// workspace root or the host's config directory. One line a differing path that a key row or the
/// guard names whole: its levels, then `differs`, `missing` or `extra`, a set with the two counts of
/// its items; and one line each of the counts of the paths no line can name. Exit 1 where any
/// differs, and nothing printed and exit 0 where none does.
pub(super) fn compared(
    cfg: &Config,
    given: &Given,
    names: &Rows,
    guarded: &Guarded,
    file: &Path,
    out: &mut Printer,
) -> Result<Outcome> {
    let Some(file) = contained(cfg, file)? else {
        out.refusal(&format!(
            "{} lies under neither the workspace root nor the host's config directory",
            file.display()
        ));
        return Ok(Outcome::Exit(1));
    };
    if !file.as_path().is_file() {
        out.refusal(&format!("{file} is not a file"));
        return Ok(Outcome::Exit(1));
    }
    let held = Value::Object(read(file.as_path())?);
    let mut seat = Map::new();
    lay(&mut seat, &given.owned(Reachable::UserSettings), None);
    let kinds = Kinds::of(names);
    let differences = compare(&Value::Object(seat), &held, &kinds);
    let (mut only_file, mut no_line) = (0, 0);
    for difference in &differences {
        match named(difference, &given.rows, guarded) {
            Some(line) => out.line(line),
            None if difference.how == How::Extra => only_file += 1,
            None => no_line += 1,
        }
    }
    if only_file > 0 {
        out.line(
            Shown::line()
                .count(only_file)
                .said(Said::PATHS_ONLY_THE_FILE_HOLDS),
        );
    }
    if no_line > 0 {
        out.line(
            Shown::line()
                .count(no_line)
                .said(Said::PATHS_THAT_NO_LINE_CAN_NAME),
        );
    }
    Ok(if differences.is_empty() { Outcome::Ok } else { Outcome::Exit(1) })
}

/// The file under the workspace root or the host's config directory, whichever holds it.
fn contained(cfg: &Config, file: &Path) -> Result<Option<ContainedPath>> {
    let file = AbsPath::new(std::path::absolute(file)?)?;
    let clone = AbsPath::new(std::path::absolute(&cfg.workspace.path)?)?;
    let denied = agent::denied_for_aggregating(cfg, &clone)?;
    let mut roots = vec![clone];
    if let Ok(config) = host_config() {
        roots.push(AbsPath::new(std::path::absolute(config)?)?);
    }
    for dir in roots {
        let Ok(root) = Root::new(&dir, denied.clone().permitting(&dir)) else {
            continue;
        };
        if let Ok(contained) = root.contain(&file) {
            return Ok(Some(contained));
        }
    }
    Ok(None)
}

/// The line of `difference`, where its path is the whole levels of a key row or of a guarded entry,
/// or an entry's allowed or denied side, and none where no line can name it without naming a key
/// it is not at.
fn named(difference: &Difference, rows: &Rows, guarded: &Guarded) -> Option<Shown> {
    let path: Option<Vec<&str>> = difference
        .path
        .iter()
        .map(|s| {
            match s {
                Step::Key(k) => Some(k.as_str()),
                Step::At(_) => None,
            }
        })
        .collect();
    let path = path?;
    let is = |levels: &[String]| levels.iter().map(String::as_str).eq(path.iter().copied());
    let whole: Option<&KeyLevels> = rows
        .keys()
        .values()
        .find(|row| settings_path(row).is_some_and(|p| is(&p)))
        .map(|row| row.key())
        .or_else(|| {
            guarded
                .entries()
                .iter()
                .find(|e| is(e.as_slice()))
                .map(|e| e.levels())
        });
    let word = |line: Shown| {
        match difference.how {
            How::Differs => Some(line.word(Word::Differs)),
            How::Missing => Some(line.word(Word::Missing)),
            How::Extra => Some(line.word(Word::Extra)),
            How::Set {
                seat,
                file,
            } => Some(line.count(seat).count(file)),
        }
    };
    if let Some(levels) = whole {
        return word(Shown::line().levels(levels));
    }
    let (side, above) = path.split_last()?;
    let said = match *side {
        "allow" => Said::ALLOWED,
        "deny" => Said::DENIED,
        _ => return None,
    };
    let entry = guarded.entries().iter().find(|e| {
        e.as_slice()
            .iter()
            .map(String::as_str)
            .eq(above.iter().copied())
    })?;
    word(Shown::line().levels(entry.levels()).said(said))
}
