//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma fetch`: where a page of the web is in the workspace, asked of the records the workspace keeps
//! beside its pages, in [`held`]; and only where it holds none, or the line says so, the program the
//! manifest names started to fetch and file it. homma makes no request of its own.

mod held;

use std::fmt::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{Context, Result};
use held::{Held, Page};
use homma_api::{Argv, FetchConfig};
use homma_core::Config;
use kolli::set;
use serde::Serialize;

use crate::cli::{Homma, OutputFormat, fetch as cli};
use crate::cmd::Outcome;
use crate::cmd::more::{self, Answer, Cut, Line, Word};

/// Where the pages of an answer came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum From {
    Workspace,
    Web,
}

/// The answer.
#[derive(Debug, Serialize)]
struct FetchOut<'u> {
    url:   &'u str,
    from:  From,
    pages: Vec<Page>,
}

/// One line on standard error, and the exit `code`.
fn refused(line: &str, code: u8) -> Outcome {
    eprintln!("homma fetch: {line}");
    Outcome::Exit(code)
}

/// `homma fetch <url>` in the workspace at `root`, `words` handed on to the program where it runs.
///
/// # Errors
/// A table of the manifest does not read, or the streams cannot be written.
pub fn run(
    root: &Path,
    cfg: &Config,
    url: &str,
    words: &[String],
    again: bool,
    output: OutputFormat,
) -> Result<Outcome> {
    let table: FetchConfig = match &cfg.fetch {
        Some(table) => table.clone().try_into().context("reading `[fetch]`")?,
        None => FetchConfig::default(),
    };
    if table.stores.is_empty() {
        return Ok(refused(
            "`stores` under `[fetch]` names no directory the workspace keeps its pages in",
            1,
        ));
    }
    let held = held::of(root, &table.stores, url);
    told(&held);
    if !again && !held.pages.is_empty() {
        return answered(root, cfg, url, From::Workspace, held.pages, output);
    }
    let Some(command) = &table.command else {
        return Ok(refused(
            &format!(
                "the workspace holds no page of {url}, and `command` under `[fetch]` names \
                      nothing to fetch one with"
            ),
            1,
        ));
    };
    if let Err(ended) = fetched(root, command, url, words) {
        return Ok(ended);
    }
    let now = held::of(root, &table.stores, url);
    // One the program did not touch is no page it fetched, so under `--again` it has to be told apart
    // from what was there.
    let new = now.pages.iter().any(|page| !held.pages.contains(page));
    if !new {
        told(&now);
        return Ok(refused(
            &format!(
                "`{}` ended well and filed no record of {url}",
                command.words().join(" ")
            ),
            1,
        ));
    }
    answered(root, cfg, url, From::Web, now.pages, output)
}

/// Start `command` for `url` in `root` and wait for it, what it prints going to standard error.
///
/// # Errors
/// How the verb ends where the program names nothing, does not start, or fails.
fn fetched(root: &Path, command: &Argv, url: &str, words: &[String]) -> Result<(), Outcome> {
    let Some((program, args)) = command.words().split_first().filter(|(p, _)| !p.is_empty()) else {
        return Err(refused("`command` under `[fetch]` names no program", 1));
    };
    // A path is one of the workspace's, whichever directory the verb is run in.
    let named = if program.contains('/') { root.join(program) } else { program.into() };
    let ended = Command::new(named)
        .args(args)
        .arg(url)
        .args(words)
        .current_dir(root)
        .stdin(Stdio::null())
        .stdout(std::io::stderr())
        .status()
        .map_err(|e| refused(&format!("`{program}` did not start: {e}"), 1))?;
    if ended.success() {
        return Ok(());
    }
    let code = ended
        .code()
        .and_then(|code| u8::try_from(code).ok())
        .unwrap_or(1);
    Err(refused(
        &format!("`{program}` did not fetch {url}: {ended}"),
        code,
    ))
}

/// What of the records could not be read, each a line on standard error.
fn told(held: &Held) {
    for why in &held.unread {
        eprintln!("homma fetch: not read: {why}");
    }
}

/// Print `pages`, through the frame to a person, with a line for a fetch from the web where they are the
/// workspace's own.
fn answered(
    root: &Path,
    cfg: &Config,
    url: &str,
    from: From,
    pages: Vec<Page>,
    output: OutputFormat,
) -> Result<Outcome> {
    if matches!(output, OutputFormat::Json) {
        let document = serde_json::to_string(&FetchOut {
            url,
            from,
            pages,
        })?;
        let whole = Answer::of(format!("{document}\n"));
        return more::said(root, &more::settings(Some(cfg))?, Cut::Never, &whole);
    }
    let mut text = String::new();
    for page in &pages {
        let away = if page.here { "" } else { ", not checked out here" };
        writeln!(text, "{}{away}", page.path)?;
        let said: Vec<&str> = [&page.title, &page.fetched, &page.content_type]
            .into_iter()
            .flatten()
            .map(String::as_str)
            .collect();
        writeln!(text, "    {}", said.join(", "))?;
    }
    let mut answer = Answer::of(text);
    if from == From::Workspace {
        // An address the line cannot carry has no line, and the page is answered all the same.
        if let Ok(address) = Word::read(url) {
            let line = Line::<cli::Fetch, set![Homma]>::new()
                .with::<cli::Again, _>()
                .operand(address)
                .typed();
            answer = answer.choice("a new fetch from the web", line);
        }
    }
    more::said(root, &more::settings(Some(cfg))?, Cut::AtTheCap, &answer)
}
