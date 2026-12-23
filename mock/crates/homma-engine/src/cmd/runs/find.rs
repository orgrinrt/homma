//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What finds and reads things: `tools`, `what`, `search`, `ask`, `summarise` and `help`.

use std::path::Path;

use anyhow::Result;
use kolli::{Bound, Runs, set};

use super::{given, os, owned, path, tools_root, value};
use crate::cli::{self, Homma, LineFormat, OutputFormat};
use crate::cmd::tools::{self, Asked};
use crate::cmd::{Engine, OneTooMany, Outcome, ask, config_path, load_config, org, summary, what};

impl Runs<cli::tools::Tools, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::tools::Tools, set![Homma]>) -> Result<Outcome> {
        let g = globals!(self, args);
        tools::list(&tools_root(&g), g.output)
    }
}

impl Runs<cli::tools::List, set![cli::tools::Tools, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::tools::List, set![cli::tools::Tools, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        tools::list(&tools_root(&g), g.output)
    }
}

impl Runs<cli::tools::Check, set![cli::tools::Tools, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::tools::Check, set![cli::tools::Tools, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        tools::check(&tools_root(&g), g.output)
    }
}

impl Runs<cli::tools::Rows, set![cli::tools::Tools, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::tools::Rows, set![cli::tools::Tools, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let shown = match value(args.flag::<cli::tools::Format, _>()) {
            Some(LineFormat::Json) => OutputFormat::Json,
            Some(LineFormat::Text) | None => OutputFormat::Human,
        };
        let cfg = load_config(&g)?;
        tools::listing::run(&cfg, &config_path(&g), shown)
    }
}

impl Runs<cli::tools::Uncovered, set![cli::tools::Tools, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::tools::Uncovered, set![cli::tools::Tools, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let principles = principles!(args)?;
        let modes = modes!(args)?;
        let cfg = load_config(&g)?;
        let manifest = config_path(&g);
        let ws = org::load(&manifest)?;
        tools::uncovered::run(&cfg, &manifest, &ws, &principles, &modes)
    }
}

impl Runs<cli::tools::Run, set![cli::tools::Tools, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::tools::Run, set![cli::tools::Tools, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let name = given(args.operand::<cli::tools::ToolName, _>(), "name")?;
        let words = os(args.operand::<cli::tools::Words, _>());
        tools::run_tool(&tools_root(&g), name, &words, Asked::ByName)
    }
}

impl Runs<cli::what::What, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::what::What, set![Homma]>) -> Result<Outcome> {
        use cli::what::{Brief, Limit, NoMock, OfKind, Words};

        let g = globals!(self, args);
        let words = owned(args.operand::<Words, _>().iter());
        let brief = path(args.flag::<Brief, _>());
        let limit = value(args.flag::<Limit, _>());
        let kinds: Vec<what::doc::Kind> = args.flag::<OfKind, _>().iter().copied().collect();
        let both = [(!words.is_empty(), "<word>"), (brief.is_some(), "--brief")];
        crate::cmd::unfit::at_most_one(both[0], both[1])?;
        crate::cmd::unfit::one_of(&both)?;
        let manifest = config_path(&g);
        let root = tools_root(&g);
        let cfg = if manifest.exists() { Some(load_config(&g)?) } else { None };
        if let Some(file) = brief {
            let limit = limit.map_or(what::brief::LIMIT, |n| n as usize);
            return what::brief::run(&root, cfg.as_ref(), &file, limit, &kinds, g.output);
        }
        what::run(
            &root,
            cfg.as_ref(),
            &words,
            limit.map_or(5, |n| n as usize),
            &kinds,
            args.flag::<NoMock, _>().get(),
            g.output,
        )
    }
}

#[cfg(feature = "search")]
impl Runs<cli::search::Search, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::search::Search, set![Homma]>) -> Result<Outcome> {
        use anyhow::Context as _;

        use crate::cmd::search;
        use crate::cmd::search::framed::Frame;

        let g = globals!(self, args);
        let asked = cli::search::search_args!(args);
        let words = asked.words.join(" ");
        let limit = asked.limit.map(|n| n as usize);
        let root = tools_root(&g);
        let found = config_path(&g).exists();
        // A directory that is gone is outside no workspace that is there.
        let here = match std::env::current_dir() {
            Err(_) if found => root.clone(),
            here => {
                here.context("reading the working directory, which the question is asked in")?
            },
        };
        let ws = search::route::Workspace {
            found,
            named: g.config.is_some(),
            root: &root,
        };
        if search::route::of(&ws, &here, &asked)? == search::route::Route::Files {
            let bases = search::cite::Bases {
                here:      here.clone(),
                root:      None,
                corpora:   Vec::new(),
                max_bytes: homma_api::SearchConfig::default().cite_max_bytes,
            };
            // A document of JSON is never cut, so the question needs nothing of a manifest.
            let cfg = match g.output {
                OutputFormat::Json => None,
                OutputFormat::Human => super::more::manifest(&g)?,
            };
            let frame = Frame::of(&root, cfg.as_ref(), g.output)?;
            return match search::cited(&words, asked.form, limit, &bases) {
                Ok(places) => frame.say(&places),
                Err(uncited) => {
                    search::files::run(&here, &words, asked.form, limit, uncited, &frame)
                },
            };
        }
        let cfg = load_config(&g)?;
        let frame = Frame::of(&root, Some(&cfg), g.output)?;
        let settings = search::discover::search_config(&cfg, asked.members)?;
        let one = |v: &Option<String>| v.iter().cloned().collect::<Vec<_>>();
        let flags = [
            ("under", asked.under.clone()),
            ("class", asked.class.clone()),
            ("since", one(&asked.since)),
            ("until", one(&asked.until)),
            ("spoken", one(&asked.spoken)),
            ("phrase", one(&asked.phrase)),
            ("newest", one(&asked.newest)),
        ]
        .into_iter()
        .filter(|(_, v)| !v.is_empty())
        .collect();
        let composed = search::Asked::compose(
            &asked.words,
            asked.preset.as_deref(),
            &settings,
            flags,
            asked.only.clone(),
        )?;
        let summary = search::pass_for(&composed, asked.summarise, || summary::settings(&cfg))?;
        let content = search::discover::content_name(cfg.content_repo.as_deref(), &root);
        let places = search::discover::of_workspace(&cfg, &root, &content, &settings);
        let uncited =
            if search::cite::written(&words) && search::route::index_alone(&asked).is_none() {
                let bases = search::cite::Bases {
                    here,
                    corpora: search::discover::corpus_dirs(&root, &content, &places(&[])?),
                    root: Some(root.clone()),
                    max_bytes: settings.cite_max_bytes,
                };
                match search::cited(&words, None, limit, &bases) {
                    Ok(found) => return frame.say(&found),
                    Err(uncited) => uncited,
                }
            } else {
                None
            };
        let beside = search::Beside::named(&settings, &composed, &places);
        search::run(
            places(&composed.only)?,
            &composed,
            search::Bounds {
                hits:      composed.limit(limit, settings.listing_limit),
                wait_secs: settings.wait_secs,
            },
            &beside,
            summary.as_ref(),
            uncited,
            &frame,
        )
    }
}

impl Runs<cli::ask::Ask, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::ask::Ask, set![Homma]>) -> Result<Outcome> {
        let g = globals!(self, args);
        let question = owned(args.operand::<cli::ask::Question, _>().iter());
        let over = ask::Over {
            files: owned(args.flag::<cli::ask::Of, _>().iter()),
            rests: args.flag::<cli::ask::Kept, _>().iter().copied().collect(),
        };
        let cfg = load_config(&g)?;
        ask::run(&cfg, &tools_root(&g), &question, &over, g.output)
    }
}

impl Runs<cli::summarise::Summarise, set![Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::summarise::Summarise, set![Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let brief = given(args.flag::<cli::summarise::Brief, _>(), "--brief")?;
        let file = path(args.operand::<cli::summarise::File, _>());
        let cfg = load_config(&g)?;
        summary::run(&cfg, brief, file.as_deref())
    }
}

/// `homma help <words>`: the line `homma <words> --help`, with the manifest and the directory this
/// line named put before it, read as `main` reads a line.
///
/// A word after a command that holds no commands is refused before that line is read: it would be the
/// command's operand, and the `--help` after it a word of the tail some commands hand on, so the command
/// would run.
impl Runs<cli::help::Help, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::help::Help, set![Homma]>) -> Result<Outcome> {
        let g = globals!(self, args);
        if let Some(word) = cli::past_a_command(args.operand::<cli::help::Words, _>()) {
            return Err(OneTooMany(word.to_string()).into());
        }
        let named = |flag: &str, path: Option<&Path>| {
            path.map(|path| format!("--{flag}={}", path.display()))
        };
        let line: Vec<String> =
            [named("config", g.config.as_deref()), named("dir", g.dir.as_deref())]
                .into_iter()
                .flatten()
                .chain(owned(args.operand::<cli::help::Words, _>().iter()))
                .chain(["--help".to_string()])
                .collect();
        let line: Vec<&str> = line.iter().map(String::as_str).collect();
        crate::run_line(&line)
    }
}
