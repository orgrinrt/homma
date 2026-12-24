//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma save`: what became of a save, in one line, with git's words below a refusal.

use std::path::Path;

use anyhow::{Context, Result, anyhow};
use homma_api::SaveConfig;
use homma_core::Config;
use homma_core::release::git::{self, GitError};
use homma_core::save::{self, Asked, Saved, Unpushed, Unsaved};
use serde::Serialize;

use crate::cmd::Outcome;
use crate::cmd::more::{self, Answer, Cut};

/// The answer under `--output json`.
#[derive(Debug, Serialize)]
struct Document<'a> {
    commit:       &'a str,
    remote:       &'a str,
    branch:       &'a str,
    commits:      usize,
    merged:       bool,
    unchanged:    &'a [String],
    index_behind: &'a [String],
}

/// The `[save]` table of `cfg`, its defaults where there is no manifest or no table.
fn settings(cfg: Option<&Config>) -> Result<SaveConfig> {
    match cfg.and_then(|cfg| cfg.save.as_ref()) {
        Some(table) => table.clone().try_into().context("reading `[save]`"),
        None => Ok(SaveConfig::default()),
    }
}

/// A commit's name as it is shown.
fn short(commit: &str) -> &str {
    commit.get(.. 12).unwrap_or(commit)
}

/// What is said of the files whose index could not be brought to the commit, nothing where none.
fn left_behind(files: &[String]) -> String {
    if files.is_empty() {
        return String::new();
    }
    format!(", the index left behind at {}", files.join(", "))
}

/// The line of a save that landed.
fn landed(saved: &Saved) -> String {
    let mut line = format!(
        "saved {} on {}/{}",
        short(&saved.commit),
        saved.remote,
        saved.branch
    );
    if saved.commits > 1 {
        line.push_str(&format!(", {} commits", saved.commits));
    }
    if saved.merged {
        line.push_str(&format!(", {}'s own merged in", saved.remote));
    }
    if !saved.unchanged.is_empty() {
        line.push_str(&format!(", no change in {}", saved.unchanged.join(", ")));
    }
    line.push_str(&left_behind(&saved.index_behind));
    line.push('\n');
    line
}

/// The line of a save that did not land, and git's words where it has some.
fn unlanded(why: &Unsaved) -> (String, Option<&GitError>) {
    let none = "nothing was committed";
    match why {
        Unsaved::Detached => {
            (
                format!("the head is on no branch, so there is none to push; {none}"),
                None,
            )
        },
        Unsaved::UnderWay(what) => {
            (
                format!("a {what} is open here, which is to be ended first; {none}"),
                None,
            )
        },
        Unsaved::NoRemote(e) => {
            (
                format!("the branch has nowhere it can be pushed by itself; {none}"),
                Some(e),
            )
        },
        Unsaved::NotHeld(path) => {
            (
                format!("`{path}` names nothing git holds or would take; {none}"),
                None,
            )
        },
        Unsaved::Repository(path) => {
            (
                format!(
                    "`{path}` is a repository of its own, which a commit holds none of; {none}"
                ),
                None,
            )
        },
        Unsaved::Uncommitted(e) => (format!("{none}, git refused"), Some(e)),
        Unsaved::OnAnother {
            commit,
            branch,
        } => {
            (
                format!(
                    "{} is committed on another branch, the head having left {branch} before it; \
                     nothing was pushed",
                    short(commit)
                ),
                None,
            )
        },
        Unsaved::Nothing {
            remote,
            branch,
        } => {
            (
                format!(
                    "nothing to save: no path differs from the last commit, and {remote}/{branch} \
                     lacks nothing of it"
                ),
                None,
            )
        },
        Unsaved::Unpushed {
            commit,
            remote,
            branch,
            why,
            index_behind,
        } => {
            let state = match **why {
                Unpushed::Unconfirmed(_) => "is pushed and not confirmed on",
                _ => "is committed and not on",
            };
            (
                format!(
                    "{} {state} {remote}/{branch}: {why}; `homma save` pushes it{}{}",
                    short(commit),
                    if why.wants_settling() { " then" } else { "" },
                    left_behind(index_behind)
                ),
                why.said(),
            )
        },
    }
}

/// `words` where they are of up to `cap` bytes, else the lines that end them, which is where a
/// refusal stands, under a line that says how much came before.
fn ending(words: &str, cap: usize) -> String {
    let words = words.trim_end();
    if words.len() <= cap {
        return words.to_string();
    }
    let mut from = words.len() - cap;
    while !words.is_char_boundary(from) {
        from += 1;
    }
    let from = words[from ..].find('\n').map_or(from, |n| from + n + 1);
    format!(
        "({from} bytes before this are left out)\n{}",
        &words[from ..]
    )
}

/// `homma save`, called in `here`, answered through the frame of the workspace at `root`: the paths
/// and the message of the commit, or neither for a push of what is committed.
///
/// # Errors
/// `here` is in no work tree, a table does not read, or the streams cannot be written.
pub fn run(
    here: &Path,
    root: &Path,
    cfg: Option<&Config>,
    asked: Option<Asked<'_>>,
    json: bool,
) -> Result<Outcome> {
    let (more, table) = (more::settings(cfg)?, settings(cfg)?);
    if git::work_tree::locate(here)?.is_none() {
        return Err(anyhow!("{} is in no git work tree", here.display()));
    }
    let saved = match save::save(here, asked, table.tries) {
        Ok(saved) => saved,
        Err(why) => {
            let (line, said) = unlanded(&why);
            eprintln!("homma: {line}");
            if let Some(said) = said {
                let cap = usize::try_from(more.cap_bytes.get()).unwrap_or(usize::MAX);
                eprintln!("{}", ending(&said.to_string(), cap));
            }
            return Ok(Outcome::Exit(1));
        },
    };
    let text = if json {
        let document = Document {
            commit:       &saved.commit,
            remote:       &saved.remote,
            branch:       &saved.branch,
            commits:      saved.commits,
            merged:       saved.merged,
            unchanged:    &saved.unchanged,
            index_behind: &saved.index_behind,
        };
        serde_json::to_string_pretty(&document)? + "\n"
    } else {
        landed(&saved)
    };
    more::said(root, &more, Cut::Never, &Answer::of(text))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Mutation that fails it: the words cut at their end, which leaves the refusal out, or inside a
    // character.
    #[test]
    fn long_words_are_cut_at_their_start_and_say_so() {
        assert_eq!(ending("one\ntwo\n", 7), "one\ntwo");
        assert_eq!(
            ending("one\ntwo\nrefused\n", 9),
            "(8 bytes before this are left out)\nrefused"
        );
        assert_eq!(ending("ääää", 3), "(6 bytes before this are left out)\nä");
    }
}
