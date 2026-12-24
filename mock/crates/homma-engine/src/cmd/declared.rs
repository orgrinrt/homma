//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The hooks a workspace declares for itself, under `[agent.hooks]` in the
//! manifest.
//!
//! Each row becomes a wrapper at `<workspace>/.claude/hooks/_declared--*.sh`,
//! carrying the same mark as every aggregated one, so the rows are kept and
//! removed by the same rule. A row naming repositories is narrowed to calls
//! landing in them, the way an aggregated hook is narrowed to its own; one
//! naming none sees every call.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use anyhow::{Context, Result, anyhow};
use homma_api::{AgentHook, AgentTable, Root};

use crate::cmd::aggregate::{
    self,
    HERE_SH,
    HookEntry,
    IN_BASH_SH,
    LANDS_IN_SH,
    MANAGED_MARK,
    MAY_LAND_IN_SH,
    sh_single_quote_escape,
};

/// The prefix every declared wrapper's file name starts with, which no
/// repository name can produce, since the aggregated ones start with a name
/// and `--`.
pub(crate) const DECLARED_PREFIX: &str = "_declared--";

/// Whether a file name under `.claude/hooks/` is a declared wrapper's.
fn is_declared_name(name: &str) -> bool {
    name.starts_with(DECLARED_PREFIX) || name.starts_with(crate::cmd::nudge::NUDGES_PREFIX)
}

/// What the rows produced: a registration for each wrapper written, and each
/// row that could not be carried, with why.
#[derive(Debug, Default)]
pub(crate) struct Declared {
    pub entries:  Vec<HookEntry>,
    pub problems: Vec<String>,
}

/// Write a wrapper for every row, remove the declared wrappers no row wants
/// any more, and return the registrations for [`aggregate::merge_settings`].
///
/// `repos` is the manifest's `(name, workspace-relative path)` pairs, the same
/// list the workspace gate is written from.
///
/// A row narrowed to a repository outside `scope` is skipped quietly; one narrowed to a name
/// that is neither in `repos` nor outside the scope is a problem.
pub(crate) fn install_declared(
    root: &Root,
    variable: &str,
    table: &AgentTable,
    repos: &[(String, String)],
    scope: &homma_core::scope::Scope,
) -> Result<Declared> {
    let hooks_dir = root
        .contain(&root.as_abs().join(".claude/hooks"))
        .map_err(|e| anyhow!("{e}"))?;
    crate::cmd::hold::create_dir_all(root, &hooks_dir);

    let mut out = Declared::default();
    let mut written: BTreeSet<String> = BTreeSet::new();
    let mut taken: BTreeMap<String, usize> = BTreeMap::new();

    'rows: for (event, row) in table.hooks.iter() {
        // A row of the user place has no wrapper; the place writer registers it
        // in the user settings.
        if row.place() == homma_api::HookPlace::User {
            continue;
        }
        let shown = format!("`[[agent.hooks.{event}]]` running `{}`", row.run());
        // A row whose failure refuses the call is a guard, and is kept through whatever stops it
        // from running: its wrapper fails, and the host refuses until the row runs again.
        let blocks = row.handler().blocks();
        let script = root.as_abs().join(row.run());
        let stopped = if !script.is_file() {
            Some("names no file under the workspace")
        } else if fs::metadata(&script).is_ok_and(|m| m.len() == 0) {
            Some("names an empty file, which a shell takes for a program that ended well")
        } else if !aggregate::is_executable(&script) {
            Some("names a file that is not executable, so the host could not run it")
        } else {
            None
        };
        if let (Some(why), false) = (stopped, blocks) {
            out.problems.push(format!("{shown} {why}; not registered"));
            continue;
        }
        let mut roots = Vec::new();
        let mut outside = 0usize;
        for r in row.repos() {
            match repos.iter().find(|(n, _)| n == r) {
                Some((_, p)) => roots.push(crate::cmd::util::relative_str(std::path::Path::new(p))),
                None => {
                    // a repository outside this clone's scope is left out without a word: it
                    // exists, the work is just not this clone's. The row keeps the names that
                    // are in scope.
                    if !scope.admits(r) {
                        outside += 1;
                        continue;
                    }
                    let then = if blocks {
                        "held to the others it names, and not registered where it names none"
                    } else {
                        "not registered"
                    };
                    out.problems.push(format!(
                        "{shown} is narrowed to `{r}`, which the workspace has no repository by; \
                         {then}"
                    ));
                    if blocks {
                        outside += 1;
                        continue;
                    }
                    continue 'rows;
                },
            }
        }
        // a row with no names reads as applying to every call, so one whose every name is
        // outside the scope or not there is dropped rather than widened
        let nowhere = outside > 0 && roots.is_empty();
        if let Some(why) = stopped {
            let then = if nowhere {
                "not registered"
            } else {
                "registered all the same, so each call it guards is refused until it runs"
            };
            out.problems.push(format!("{shown} {why}; {then}"));
        }
        if nowhere {
            continue;
        }

        let base = format!("{DECLARED_PREFIX}{event}--{}", slug(row.run()));
        let n = taken.entry(base.clone()).or_insert(0);
        *n += 1;
        let name = if *n == 1 { format!("{base}.sh") } else { format!("{base}--{n}.sh") };
        let target = root
            .contain_under(&hooks_dir, &name)
            .map_err(|e| anyhow!("{e}"))?;
        if target.as_path().exists() && !aggregate::carries_the_mark(target.as_path()) {
            out.problems.push(format!(
                "`.claude/hooks/{name}` was not written by homma, so {shown} is not written \
                 over it; move that file aside or rename it"
            ));
            continue;
        }
        let script = aggregate::carrying(declared_wrapper(event, row, &roots), [(
            event,
            row.matcher(),
            "",
            row.handler(),
        )]);
        crate::cmd::hold::write_executable(root, &target, script)?;
        out.entries.push(HookEntry {
            event:   event.to_string(),
            matcher: row.matcher().to_string(),
            command: aggregate::wrapper_command(variable, &name),
        });
        written.insert(name);
    }

    crate::cmd::nudge::install_wrappers(
        root,
        variable,
        &hooks_dir,
        &table.nudges,
        &mut out,
        &mut written,
    )?;

    // A declared wrapper no row wrote this time is one whose row is gone, and
    // is removed if it is homma's. One that is not keeps its place.
    // The directory is made when the held steps are done, so it may not be there yet, and then
    // nothing in it is stale.
    if !hooks_dir.as_path().is_dir() {
        return Ok(out);
    }
    for entry in fs::read_dir(hooks_dir.as_path())
        .with_context(|| format!("read {}", hooks_dir.as_path().display()))?
    {
        let entry = entry?;
        let Some(name) = entry.file_name().to_str().map(str::to_string) else {
            continue;
        };
        if !is_declared_name(&name) || written.contains(&name) {
            continue;
        }
        let target = root
            .contain_under(&hooks_dir, &name)
            .map_err(|e| anyhow!("{e}"))?;
        if aggregate::carries_the_mark(target.as_path()) {
            crate::cmd::hold::remove(root, &target);
        }
    }
    Ok(out)
}

/// A path as the part of a file name that says which script a wrapper runs:
/// every character outside letters, digits, `-` and `_` becomes `_`.
fn slug(run: &str) -> String {
    run.chars()
        .map(
            |c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' }
            },
        )
        .collect()
}

/// The wrapper for one row. Like an aggregated wrapper it finds the workspace
/// from its own location and names no machine; unlike one, it runs a script of
/// the workspace's own, and with no repositories to narrow to it hands every
/// call straight on. How it runs its script, and what it does where it cannot,
/// is [`Handoff`]'s.
fn declared_wrapper(event: &str, row: &AgentHook, roots: &[String]) -> String {
    let run = row.run();
    let Handoff {
        found,
        unsaid,
        unread,
        may_land,
        hook,
        unhanded,
    } = Handoff::of(row);
    let mut out = format!(
        r##"#!/usr/bin/env bash
# Declared under `[agent.hooks.{event}]` in the manifest, written {MANAGED_MARK}.
# Runs {run}, relative to the workspace this file sits in.

{IN_BASH_SH}set -u

{found}"##
    );
    if roots.is_empty() {
        out.push_str(&format!("\n{hook}\n"));
        return out;
    }
    let list: Vec<String> = roots
        .iter()
        .map(|r| format!("'{}'", sh_single_quote_escape(r)))
        .collect();
    let list = list.join(" ");
    out.push_str(&format!(
        r##"
INPUT=$(cat{unsaid}){unread}

# Without `jq` this cannot read where the call lands, so it forwards rather
# than guessing, which runs the hook more often than it needs and never skips it.
if ! command -v jq >/dev/null 2>&1; then
    {hook} <<<"$INPUT"{unhanded}
fi

"##
    ));
    out.push_str(LANDS_IN_SH);
    let lands = if may_land {
        out.push('\n');
        out.push_str(MAY_LAND_IN_SH);
        r#"lands_in "$root" || may_land_in "$root""#
    } else {
        r#"lands_in "$root""#
    };
    out.push_str(&format!(
        r##"
for rel in {list}; do
    case "$rel" in
        /*) root="$rel" ;;
        *)  root="$WS/$rel" ;;
    esac
    if {lands}; then
        {hook} <<<"$INPUT"{unhanded}
    fi
done
exit 0
"##
    ));
    out
}

/// How a wrapper gets from the call to its row's script, as shell.
struct Handoff {
    /// The lines that find the workspace and the script.
    found:    String,
    /// What follows the program that reads the call, so that the shell says nothing of its own.
    unsaid:   &'static str,
    /// What follows the read of the call from the wrapper's input where that fails.
    unread:   &'static str,
    /// Whether a place that may be the repository's is taken for its own.
    may_land: bool,
    /// The command that becomes the hook, its input what the wrapper gives it.
    hook:     &'static str,
    /// What follows the command where the shell could not give it its input.
    unhanded: &'static str,
}

impl Handoff {
    /// The handoff of `row`. A row whose failure refuses the call fails wherever its script cannot
    /// be run, and nothing stands between the script and the host, which reads how it ended. Any
    /// other declines there, and its script is run through the program for notices.
    fn of(row: &AgentHook) -> Self {
        let run_q = sh_single_quote_escape(row.run());
        if row.handler().blocks() {
            return Self {
                found:    format!(
                    r##"# The row says `onFailure = "block"`, so a hook that cannot be run is a failure and no approval,
# and the host refuses what it was run for. An exit of 2 would say that the hook refused.
unrun() {{
    printf 'homma: the hook `%s` was not run, since %s\n' '{run_q}' "$1" >&2
    exit 1
}}

{HERE_SH}WS=$(\builtin cd -- "$HERE/../.." >/dev/null 2>&1 && pwd) && [ "$HERE" -ef "$WS/.claude/hooks" ] ||
    unrun 'the workspace of its wrapper was not found'
HOOK="$WS"/'{run_q}'

# Looked for only once a call is the row's own, and run with nothing between it and the host, so
# the host reads how the hook ended and not how something else says it did.
hook() {{
    [ -e "$HOOK" ] || unrun 'it is not there'
    [ -s "$HOOK" ] || unrun 'it is empty'
    [ -x "$HOOK" ] || unrun 'it is not executable'
    \builtin exec "$HOOK" "$@"
}}
"##
                ),
                unsaid:   " 2>/dev/null",
                unread:   " || unrun 'the call could not be read'",
                may_land: true,
                hook:     r#"hook "$@""#,
                unhanded: " || unrun 'the call could not be handed to it'",
            };
        }
        Self {
            found:    format!(
                r##"{HERE_SH}WS=$(\builtin cd -- "$HERE/../.." >/dev/null && pwd) || exit 0
HOOK="$WS"/'{run_q}'

# Not in this tree: there is nothing here to run, and declining is the honest
# answer rather than an approval nobody made.
[ -x "$HOOK" ] || exit 0

# The one layer a hook's notice passes through, where this workspace has it: a line already
# said in this session within the TTL is left out. It never touches a block or a deny.
DEDUP=()
[ -x "$WS/tools/hookdedup/hookdedup" ] && DEDUP=("$WS/tools/hookdedup/hookdedup" run)
"##
            ),
            unsaid:   "",
            unread:   "",
            may_land: false,
            hook:     r#"\builtin exec ${DEDUP[@]+"${DEDUP[@]}"} "$HOOK" "$@""#,
            unhanded: "",
        }
    }
}

#[cfg(test)]
#[path = "declared_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "declared_rule_tests.rs"]
mod rule_tests;

#[cfg(test)]
#[path = "declared_regen_tests.rs"]
mod regen_tests;

#[cfg(test)]
#[path = "declared_wide_tests.rs"]
mod wide_tests;
