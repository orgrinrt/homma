//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The wrapper the regen writes for each event the nudges name, beside the
//! declared ones and swept by the same rule.

use std::collections::BTreeSet;

use anyhow::{Context, Result, anyhow};
use homma_api::agent_hooks::EVERY_TOOL;
use homma_api::{ContainedPath, Nudges, Root, Strength};
use regex_syntax::hir::literal::{ExtractKind, Extractor};

use crate::cmd::aggregate::{self, HookEntry, MANAGED_MARK, sh_single_quote_escape};
use crate::cmd::declared::Declared;

/// The prefix of a nudge wrapper's file name, which no repository name can
/// produce, as the declared prefix cannot.
pub(crate) const NUDGES_PREFIX: &str = "_nudges--";

/// Write one wrapper per event the rows name into `hooks_dir`, add its
/// registration and its problems to `out`, and its name to `written`, so the
/// sweep that follows keeps it.
pub(crate) fn install_wrappers(
    root: &Root,
    hooks_dir: &ContainedPath,
    nudges: &Nudges,
    out: &mut Declared,
    written: &mut BTreeSet<String>,
) -> Result<()> {
    for event in nudges.events() {
        let name = format!("{NUDGES_PREFIX}{event}.sh");
        let target = root
            .contain_under(hooks_dir, &name)
            .map_err(|e| anyhow!("{e}"))?;
        if target.as_path().exists() && !aggregate::carries_the_mark(target.as_path()) {
            out.problems.push(format!(
                "`.claude/hooks/{name}` was not written by homma, so the nudges on `{event}` are \
                 not written over it; move that file aside or rename it"
            ));
            continue;
        }
        root.write(&target, wrapper(nudges, event))
            .with_context(|| format!("write {}", target.as_path().display()))?;
        #[cfg(unix)]
        root.set_executable(&target)?;
        out.entries.push(HookEntry {
            event:   event.to_string(),
            matcher: matcher(nudges, event),
            command: format!("\"${{CLAUDE_PROJECT_DIR}}\"/.claude/hooks/{name}"),
        });
        written.insert(name);
    }
    Ok(())
}

/// The rows' tools on `event` joined, every tool where any row names none.
pub(crate) fn matcher(nudges: &Nudges, event: &str) -> String {
    let mut seen: Vec<&str> = Vec::new();
    for row in nudges.of_event(event) {
        let m = row.matcher();
        if m == EVERY_TOOL {
            return EVERY_TOOL.to_string();
        }
        if !seen.contains(&m) {
            seen.push(m);
        }
    }
    seen.join("|")
}

/// The wrapper for one event. It finds the workspace from where it sits, and
/// where there is no `homma` to run there is nothing it could decide, so it
/// lets the call through. Where the rows on the event have words, it starts
/// the engine only for a payload holding one of them.
fn wrapper(nudges: &Nudges, event: &str) -> String {
    let event_q = sh_single_quote_escape(event);
    let head = format!(
        r##"#!/usr/bin/env bash
# The nudges under `[agent.nudges]` on `{event}`, written {MANAGED_MARK}.

set -u

WS=$(cd -- "$(dirname -- "${{BASH_SOURCE[0]}}")/../.." && pwd) || exit 0
command -v homma >/dev/null 2>&1 || exit 0
cd -- "$WS" || exit 0
"##
    );
    let Some(words) = words(nudges, event) else {
        return format!("{head}exec homma agent nudge '{event_q}'\n");
    };
    let patterns: Vec<String> = words.iter().map(|w| format!("*'{w}'*")).collect();
    format!(
        r##"{head}# A payload holding none of the rows' words is a call no row can act on.
IFS= read -r -d '' payload || :
case $payload in
{}) ;;
*) exit 0 ;;
esac
exec homma agent nudge '{event_q}' < <(printf '%s' "$payload")
"##,
        patterns.join("|")
    )
}

/// The most members a class may have and still be spelled out as literals, the
/// longest literal kept and the most literals kept, before the extractor gives
/// up on a pattern. Wide enough for a class such as `\s`, so a pattern built of
/// words and the separators around them keeps its words.
const LIMIT_CLASS: usize = 64;
const LIMIT_LITERAL_LEN: usize = 32;
const LIMIT_TOTAL: usize = 512;

/// The words of the rows on `event`, sorted and with any word holding another
/// left out, where every row has some: every call a row could act on has a
/// payload holding one of them. None where any row could act on a call holding
/// none: a reminder, whose due time only its record knows, a row with no
/// `matches`, and a pattern whose literals give no word. None too where the
/// rows give no word at all, since a pattern no text matches says nothing a
/// `case` could be written from.
fn words(nudges: &Nudges, event: &str) -> Option<BTreeSet<String>> {
    let mut all = BTreeSet::new();
    for row in nudges.of_event(event) {
        if row.strength() == Strength::Inform {
            return None;
        }
        all.extend(pattern_words(row.row().matches.as_deref()?)?);
        // the shell call carrying the marker is the answer whatever the pattern says of it
        if let Some(marker) = row.answer() {
            all.insert(word_of(marker.as_bytes())?);
        }
    }
    let minimal: BTreeSet<String> = all
        .iter()
        .filter(|w| !all.iter().any(|v| v != *w && w.contains(v.as_str())))
        .cloned()
        .collect();
    (!minimal.is_empty()).then_some(minimal)
}

/// A word for every literal that every match of `pattern` starts with, or
/// failing that ends with, with the pattern read as `Regex::new` reads it.
fn pattern_words(pattern: &str) -> Option<BTreeSet<String>> {
    let hir = regex_syntax::ParserBuilder::new()
        .build()
        .parse(pattern)
        .ok()?;
    [ExtractKind::Prefix, ExtractKind::Suffix]
        .into_iter()
        .find_map(|kind| {
            let mut ex = Extractor::new();
            ex.kind(kind)
                .limit_class(LIMIT_CLASS)
                .limit_literal_len(LIMIT_LITERAL_LEN)
                .limit_total(LIMIT_TOTAL);
            let seq = ex.extract(&hir);
            seq.literals()?
                .iter()
                .map(|l| word_of(l.as_bytes()))
                .collect()
        })
}

/// Whether a JSON string carries `b` as itself, and a word may hold it.
const fn worded(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'-' || b == b' '
}

/// What a number can be written with besides `+` and `.`.
const fn numeric(b: u8) -> bool {
    b.is_ascii_digit() || b == b'-' || b == b'e' || b == b'E'
}

/// The longest run in `literal` of characters a JSON string carries as
/// themselves that holds one no number holds, the first of the longest.
fn word_of(literal: &[u8]) -> Option<String> {
    literal
        .split(|b| !worded(*b))
        .filter(|run| run.iter().any(|b| !numeric(*b)))
        .fold(None, |best: Option<&[u8]>, run| {
            match best {
                Some(b) if b.len() >= run.len() => Some(b),
                _ => Some(run),
            }
        })
        .map(|run| String::from_utf8_lossy(run).into_owned())
}
