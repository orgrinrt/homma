//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma fetch`: where a page of the web is in the workspace, asked of the records the workspace keeps
//! beside its pages, in [`held`]; and only where it holds none, or the line says so, the program the
//! manifest names started to fetch and file it. homma makes no request of its own.

mod cited;
mod held;

use std::fmt::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{Context, Result};
use cited::Group;
use held::{Page, one_line};
use homma_api::{Argv, FetchConfig};
use homma_core::Config;
use kolli::set;
use serde::Serialize;

use crate::cli::{Homma, OutputFormat, fetch as cli};
use crate::cmd::Outcome;
use crate::cmd::more::quoted::spelled;
use crate::cmd::more::{self, Answer, Cut, Line, Word};

/// Where the pages of an answer came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum From {
    Workspace,
    Web,
    /// The workspace, for an address that is likely the same page's.
    Near,
}

/// The answer.
#[derive(Debug, Serialize)]
struct FetchOut<'u> {
    url:       &'u str,
    from:      From,
    /// Whether the records of the address say what they said before the fetch.
    #[serde(skip_serializing_if = "Option::is_none")]
    unchanged: Option<bool>,
    pages:     Vec<Page>,
    /// What of the workspace cites the address, a group a preset, where any is named.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    cited:     Vec<Group>,
}

/// One line on standard error, and the exit `code`.
fn refused(line: &str, code: u8) -> Outcome {
    eprintln!("homma fetch: {}", spelled(line));
    Outcome::Exit(code)
}

/// The end with no page: what cites the address, then why there is none, on standard error.
///
/// # Errors
/// What the groups cannot be written for.
fn with_none(cited: &[Group], why: &str, code: u8) -> Result<Outcome> {
    eprint!("{}", cited::to_a_person(cited)?);
    Ok(refused(why, code))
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
    if !is_address(url) {
        return Ok(refused(
            &format!("`{url}` is no address of the web: one opens with `http://` or `https://`"),
            1,
        ));
    }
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
    told(&held.unread);
    let cited = cited::of(root, cfg, &table, url).unwrap_or_else(|why| {
        eprintln!(
            "homma fetch: what cites the address was not asked: {}",
            one_line(&why)
        );
        Vec::new()
    });
    if !again {
        if !held.pages.is_empty() || !held.near.is_empty() {
            if !words.is_empty() {
                eprintln!(
                    "homma fetch: nothing was fetched, so the words after the address went nowhere"
                );
            }
            told(&held.unknown);
            let (from, pages) = if held.pages.is_empty() {
                (From::Near, held.near)
            } else {
                (From::Workspace, held.pages)
            };
            return answered(
                root,
                cfg,
                &FetchOut {
                    url,
                    from,
                    unchanged: None,
                    pages,
                    cited,
                },
                output,
            );
        }
        if !held.unknown.is_empty() {
            told(&held.unknown);
            return with_none(
                &cited,
                &format!(
                    "whether the workspace holds {url} is not known, since that did not read; \
                     `--again` fetches it whatever is held"
                ),
                1,
            );
        }
    }
    let Some(command) = &table.command else {
        return with_none(
            &cited,
            &format!(
                "the workspace holds no page of {url}, and `command` under `[fetch]` names nothing \
                 to fetch one with"
            ),
            1,
        );
    };
    if let Err((why, code)) = fetched(root, command, url, words) {
        return with_none(&cited, &why, code);
    }
    let now = held::of(root, &table.stores, url);
    told(now.unread.iter().filter(|line| !held.unread.contains(line)));
    if now.pages.is_empty() {
        told(&now.unknown);
        return with_none(
            &cited,
            &format!(
                "`{}` ended well and no record of {url} is in the stores: it may hold the same bytes \
                 under another address, or file its pages elsewhere{}",
                command.words().join(" "),
                held_near(&now.near)
            ),
            1,
        );
    }
    let unchanged = Some(now.pages == held.pages);
    let out = FetchOut {
        url,
        from: From::Web,
        unchanged,
        pages: now.pages,
        cited,
    };
    answered(root, cfg, &out, output)
}

/// The end of a refusal that names the pages `near` the address, nothing where there is none.
fn held_near(near: &[Page]) -> String {
    let named: Vec<String> = near
        .iter()
        .map(|page| format!("{} of {}", page.path, page.url))
        .collect();
    if named.is_empty() {
        String::new()
    } else {
        format!("; held under an address near it: {}", named.join(", "))
    }
}

/// Whether `url` is an address of the web with something after its scheme, and so nothing a program
/// takes for a flag.
fn is_address(url: &str) -> bool {
    held::page_of(url)
        .split_once("://")
        .is_some_and(|(scheme, rest)| {
            !rest.is_empty()
                && ["http", "https"]
                    .iter()
                    .any(|s| scheme.eq_ignore_ascii_case(s))
        })
}

/// Start `command` for `url` in `root` and wait for it, what it prints going to standard error.
///
/// # Errors
/// Why the verb has no page and its exit, where the program names nothing, does not start, or fails.
fn fetched(root: &Path, command: &Argv, url: &str, words: &[String]) -> Result<(), (String, u8)> {
    let Some((program, args)) = command.words().split_first().filter(|(p, _)| !p.is_empty()) else {
        return Err(("`command` under `[fetch]` names no program".to_string(), 1));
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
        .map_err(|e| (format!("`{program}` did not start: {e}"), 1))?;
    if ended.success() {
        return Ok(());
    }
    let code = ended
        .code()
        .and_then(|code| u8::try_from(code).ok())
        .unwrap_or(1);
    Err((format!("`{program}` did not fetch {url}: {ended}"), code))
}

/// What could not be read, each a line on standard error.
fn told<'w>(lines: impl IntoIterator<Item = &'w String>) {
    for why in lines {
        eprintln!("homma fetch: not read: {}", spelled(why));
    }
}

/// Print `out`, through the frame to a person, with a line for a fetch from the web where nothing was
/// fetched. The exit is 1 where the pages are only near the address.
fn answered(
    root: &Path,
    cfg: &Config,
    out: &FetchOut<'_>,
    output: OutputFormat,
) -> Result<Outcome> {
    let settings = more::settings(Some(cfg))?;
    let printed = if matches!(output, OutputFormat::Json) {
        let document = serde_json::to_string(out)?;
        more::said(
            root,
            &settings,
            Cut::Never,
            &Answer::of(format!("{document}\n")),
        )?
    } else {
        more::said(root, &settings, Cut::AtTheCap, &to_a_person(out)?)?
    };
    Ok(match out.from {
        From::Near => Outcome::Exit(1),
        From::Workspace | From::Web => printed,
    })
}

/// `out` as a person reads it.
fn to_a_person(out: &FetchOut<'_>) -> Result<Answer> {
    let mut text = String::new();
    match (out.from, out.unchanged) {
        (From::Near, _) => {
            writeln!(text, "not held, and held under an address near it:")?;
        },
        (_, Some(true)) => {
            writeln!(
                text,
                "fetched again, and its records say what they said before:"
            )?;
        },
        _ => {},
    }
    for page in &out.pages {
        writeln!(text, "{}", spelled(&page.path))?;
        let near = (out.from == From::Near).then(|| one_line(&page.url));
        let away = (!page.here).then(|| "in git and not checked out here".to_string());
        let said: Vec<&str> = [&near, &page.title, &page.fetched, &page.content_type, &away]
            .into_iter()
            .flatten()
            .map(String::as_str)
            .collect();
        if !said.is_empty() {
            writeln!(text, "    {}", said.join(", "))?;
        }
    }
    text.push_str(&cited::to_a_person(&out.cited)?);
    let mut answer = Answer::of(text);
    if out.from != From::Web {
        // An address the line cannot carry has no line, and the pages are answered all the same.
        if let Ok(address) = Word::read(out.url) {
            let line = Line::<cli::Fetch, set![Homma]>::new()
                .with::<cli::Again, _>()
                .operand(address)
                .typed();
            answer = answer.choice("a new fetch from the web", line);
        }
    }
    Ok(answer)
}
