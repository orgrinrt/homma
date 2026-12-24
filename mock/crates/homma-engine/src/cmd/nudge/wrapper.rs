//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The wrapper the regen writes for each event the nudges name, beside the
//! declared ones and swept by the same rule.

use std::collections::BTreeSet;

use anyhow::{Result, anyhow};
use homma_api::agent_hooks::EVERY_TOOL;
use homma_api::{ContainedPath, Handler, Nudges, Root};

use crate::cmd::aggregate::{
    self,
    HookEntry,
    MANAGED_MARK,
    NOTICES_IN_BASH_SH,
    sh_single_quote_escape,
};
use crate::cmd::declared::Declared;

/// The prefix of a nudge wrapper's file name, which no repository name can
/// produce, as the declared prefix cannot.
pub(crate) const NUDGES_PREFIX: &str = "_nudges--";

/// Write one wrapper per event the rows name into `hooks_dir`, add its
/// registration and its problems to `out`, and its name to `written`, so the
/// sweep that follows keeps it.
pub(crate) fn install_wrappers(
    root: &Root,
    variable: &str,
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
        let matcher = matcher(nudges, event);
        let script = aggregate::carrying(wrapper(nudges, event), [(
            event,
            matcher.as_str(),
            "",
            &Handler::default(),
        )]);
        crate::cmd::hold::write_executable(root, &target, script)?;
        out.entries.push(HookEntry {
            event: event.to_string(),
            matcher,
            command: aggregate::wrapper_command(variable, &name),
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

{NOTICES_IN_BASH_SH}set -u

WS=$(\builtin cd -- "$(dirname -- "${{BASH_SOURCE[0]}}")/../.." >/dev/null && pwd) || exit 0
command -v homma >/dev/null 2>&1 || exit 0
\builtin cd -- "$WS" >/dev/null || exit 0
"##
    );
    let Some(words) = words(nudges, event) else {
        return format!("{head}\\builtin exec homma agent nudge '{event_q}'\n");
    };
    let mut patterns: Vec<String> = words.iter().map(|w| format!("*'{w}'*")).collect();
    // JSON may write any character as `\uXXXX`, so a payload with an escape may
    // hold a word the case cannot see
    patterns.push(r"*'\u'*".to_string());
    format!(
        r##"{head}# A payload holding none of the rows' words, and no escape, is a call no row can act on.
payload=$(cat; printf x)
payload=${{payload%x}}
case $payload in
{}) ;;
*) exit 0 ;;
esac
printf '%s' "$payload" | \builtin exec homma agent nudge '{event_q}'
"##,
        patterns.join("|")
    )
}

/// The words of the rows on `event`, each row's from `Nudge::screen_words`,
/// sorted and with any word holding another left out, where every row has
/// some. None where any row has none, and where the rows give no word at all,
/// since a pattern no text matches says nothing a `case` could be written from.
fn words(nudges: &Nudges, event: &str) -> Option<BTreeSet<String>> {
    let mut all = BTreeSet::new();
    for row in nudges.of_event(event) {
        all.extend(row.screen_words()?);
    }
    let minimal: BTreeSet<String> = all
        .iter()
        .filter(|w| !all.iter().any(|v| v != *w && w.contains(v.as_str())))
        .cloned()
        .collect();
    (!minimal.is_empty()).then_some(minimal)
}
