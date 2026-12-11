//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface unlisted <list> [--host <version>]`: the vendor's published
//! list of keys and variables, a file of the content repository read by
//! `homma-org` under the workspace's root, against the rows. Each key it holds
//! that no row names and no guarded entry covers is named by the levels the
//! list's read gives; then every row whose key the list does not hold, a row
//! marked `own` passed over. A key is matched by its levels joined by a dot,
//! so a level holding a dot matches the two the list's line gives. With
//! `--host`, a host newer than the version homma's guarded list was taken at
//! is said once, the two compared number by number at their dots, and a host
//! version with a part that is no number is refused in one line that does
//! not print it.

use std::path::Path;

use anyhow::{Context, Result};
use homma_api::AbsPath;
use homma_core::Config;
use homma_org::surface_keys::{Said, Shown, VendorList};

use super::{Printer, guard, rows};
use crate::cmd::{Outcome, agent};

/// `homma surface unlisted <list> [--host <version>]`.
pub fn unlisted(
    cfg: &Config,
    manifest: &Path,
    list: &Path,
    host: Option<&str>,
    out: &mut Printer,
) -> Result<Outcome> {
    let host = match host.map(version) {
        Some(None) => {
            out.line(Shown::line().said(Said::HOST_VERSION_IS_NO_VERSION));
            return Ok(Outcome::Exit(1));
        },
        Some(Some(v)) => Some(v),
        None => None,
    };
    let Some(rows) = rows(cfg, manifest, out)? else {
        return Ok(Outcome::Exit(1));
    };
    let ws = AbsPath::new(std::path::absolute(&cfg.workspace.path)?)?;
    let root = homma_api::Root::new(&ws, agent::denied_for_aggregating(cfg, &ws)?)?;
    let file = root
        .contain(&ws.join(list))
        .with_context(|| format!("the list {} lies outside the workspace", list.display()))?;
    let listed = match VendorList::read(&file) {
        Ok(listed) => listed,
        Err(unread) if unread.lacks_version() => {
            out.refusal(unread.line());
            return Ok(Outcome::Exit(1));
        },
        Err(unread) => return Err(anyhow::Error::msg(unread.line().to_string())),
    };
    let Some(taken_at) = version(listed.host_version()) else {
        out.refusal(&format!(
            "{file} names no host version that is a number at each of its dots on its first line"
        ));
        return Ok(Outcome::Exit(1));
    };
    let guarded = guard(cfg);
    if let Some(line) = host.as_deref().and_then(|h| newer(cfg, h)) {
        out.line(line);
    }
    if host.as_deref().is_some_and(|h| h > taken_at.as_slice()) {
        out.line(Shown::line().said(Said::HOST_IS_NEWER_THAN_THE_LIST_FILE));
    }
    let joined = |levels: &[String]| levels.join(".");
    for key in listed.keys() {
        let named = rows
            .keys()
            .values()
            .any(|r| joined(r.key().as_slice()) == joined(key.as_slice()));
        let covered = guarded
            .entries()
            .iter()
            .any(|e| key.starts_with(e.levels()));
        if !named && !covered {
            out.line(Shown::line().levels(key).said(Said::UNNAMED_AND_UNCOVERED));
        }
    }
    for row in rows.keys().values() {
        if row.own() || listed.holds(row.key()) {
            continue;
        }
        out.line(Shown::line().levels(row.key()).said(Said::NOT_IN_THE_LIST));
    }
    Ok(Outcome::Ok)
}

/// The line saying `host` is newer than the version homma's guarded list was taken at, where it
/// is.
fn newer(cfg: &Config, host: &[u64]) -> Option<Shown> {
    let taken = version(guard(cfg).host_version()).unwrap_or_default();
    (host > taken.as_slice()).then(|| {
        Shown::line()
            .said(Said::HOST_IS_NEWER)
            .said(Said::TAKEN_AT_HOST_VERSION)
            .said(Said::host_version())
    })
}

/// What a start hands the check of the vendor's keys of the host's version `host`: the line saying
/// the host is newer than the guarded list where it is, or the one line a version with a part
/// that is no number is refused with, which does not print it.
pub(crate) fn note_host(cfg: &Config, host: &str) -> Option<Shown> {
    match version(host) {
        Some(v) => newer(cfg, &v),
        None => Some(Shown::line().said(Said::HOST_VERSION_IS_NO_VERSION)),
    }
}

/// The version `v` as its numbers at its dots, compared number by number, with
/// its trailing zero parts dropped so `2.0` and `2.0.0` are one version; none
/// where a part is no number, digits alone with no sign.
fn version(v: &str) -> Option<Vec<u64>> {
    let mut parts = v
        .split('.')
        .map(|p| {
            p.bytes()
                .all(|b| b.is_ascii_digit())
                .then(|| p.parse::<u64>().ok())
                .flatten()
        })
        .collect::<Option<Vec<u64>>>()?;
    while parts.last() == Some(&0) {
        parts.pop();
    }
    Some(parts)
}
