//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `start`, `milestone`, `engine` and `hook`.

use anyhow::Result;
use kolli::{Bound, Runs, set};

use super::{Alone, given, handed, os, owned, value, word};
use crate::cli::shared::ToolVerb;
use crate::cli::{self, Homma};
use crate::cmd::milestone::{self, MilestoneOp};
use crate::cmd::{
    Engine,
    Globals,
    Outcome,
    config_path,
    engine,
    hook,
    load_config,
    org,
    start,
    tools,
};

impl Runs<cli::start::Start, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::start::Start, set![Homma]>) -> Result<Outcome> {
        let g = globals!(self, args);
        let role = word(args.flag::<cli::start::StartRole, _>());
        let words: &[&str] = args.operand::<ToolVerb, _>();
        if !words.is_empty() {
            // `--role` is the group's alone, and a tool's verb is named after it.
            if role.is_some() {
                return Err(Alone("role").into());
            }
            return tools::run_handed(&g, "start", &os(words));
        }
        let cfg = load_config(&g)?;
        // The option the command line gave, which names the tree a verb judges where no
        // variable of the host does.
        start::start(&cfg, &config_path(&g), g.dir.as_deref(), role)
    }
}

/// A verb of `start` that reads the tree and its record alone.
fn of_the_tree(
    g: &Globals,
    body: impl FnOnce(&homma_core::Config) -> Result<Outcome>,
) -> Result<Outcome> {
    body(&load_config(g)?)
}

impl Runs<cli::start::Plan, set![cli::start::Start, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::start::Plan, set![cli::start::Start, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let cfg = load_config(&g)?;
        let manifest = config_path(&g);
        let ws = org::load(&manifest)?;
        start::plan(
            &cfg,
            &manifest,
            &ws,
            word(args.operand::<cli::start::Named, _>()),
        )
    }
}

impl Runs<cli::start::Wait, set![cli::start::Start, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::start::Wait, set![cli::start::Start, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        of_the_tree(&g, |cfg| start::wait(cfg, g.dir.as_deref()))
    }
}

impl Runs<cli::start::Show, set![cli::start::Start, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::start::Show, set![cli::start::Start, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        of_the_tree(&g, |cfg| start::show(cfg, g.dir.as_deref()))
    }
}

impl Runs<cli::start::Held, set![cli::start::Start, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::start::Held, set![cli::start::Start, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        of_the_tree(&g, |cfg| start::held(cfg, g.dir.as_deref()))
    }
}

impl Runs<cli::start::Rehearse, set![cli::start::Start, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::start::Rehearse, set![cli::start::Start, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let plant = args.flag::<cli::start::Plant, _>().get();
        of_the_tree(&g, |cfg| {
            start::rehearse(cfg, &config_path(&g), g.dir.as_deref(), plant)
        })
    }
}

impl Runs<cli::start::Prompt, set![cli::start::Start, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::start::Prompt, set![cli::start::Start, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let cfg = load_config(&g)?;
        let manifest = config_path(&g);
        let ws = org::load(&manifest)?;
        start::prompt(
            &cfg,
            &manifest,
            g.dir.as_deref(),
            &ws,
            args.flag::<cli::start::AsText, _>().get(),
            word(args.flag::<cli::start::PromptRole, _>()),
        )
    }
}

impl Runs<cli::start::Field, set![cli::start::Start, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::start::Field, set![cli::start::Start, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let name = given(args.operand::<cli::start::FieldName, _>(), "name")?;
        of_the_tree(&g, |cfg| start::field(cfg, g.dir.as_deref(), name))
    }
}

impl Runs<cli::start::Run, set![cli::start::Start, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::start::Run, set![cli::start::Start, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let queue = value(args.flag::<cli::start::Queue, _>());
        of_the_tree(&g, |cfg| {
            start::run(cfg, &config_path(&g), g.dir.as_deref(), queue)
        })
    }
}

impl Runs<cli::start::Removal, set![cli::start::Start, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::start::Removal, set![cli::start::Start, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let id = given(args.operand::<cli::start::RemovalId, _>(), "id")?;
        of_the_tree(&g, |cfg| start::removal(cfg, id))
    }
}

impl Runs<cli::start::Found, set![cli::start::Start, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::start::Found, set![cli::start::Start, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        of_the_tree(&g, start::found)
    }
}

impl Runs<cli::milestone::Milestone, set![Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::milestone::Milestone, set![Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        handed(&g, "milestone", args.operand::<ToolVerb, _>())
    }
}

/// The repository a `milestone` verb names.
macro_rules! repo_of {
    ($args:ident) => {
        given($args.operand::<cli::milestone::RepoName, _>(), "repo")?.to_string()
    };
}

/// The range a report of `milestone` names.
macro_rules! range_of {
    ($args:ident) => {
        (
            given($args.operand::<cli::milestone::BaseSha, _>(), "base")?.to_string(),
            given($args.operand::<cli::milestone::HeadSha, _>(), "head")?.to_string(),
        )
    };
}

impl Runs<cli::milestone::Base, set![cli::milestone::Milestone, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::milestone::Base, set![cli::milestone::Milestone, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        milestone::run(&g, &MilestoneOp::Base {
            repo: repo_of!(args),
        })
    }
}

impl Runs<cli::milestone::Freeze, set![cli::milestone::Milestone, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::milestone::Freeze, set![cli::milestone::Milestone, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        milestone::run(&g, &MilestoneOp::Freeze {
            repo: repo_of!(args),
        })
    }
}

impl Runs<cli::milestone::Pin, set![cli::milestone::Milestone, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::milestone::Pin, set![cli::milestone::Milestone, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        milestone::run(&g, &MilestoneOp::Pin {
            repo: repo_of!(args),
            sha:  super::text(args.operand::<cli::milestone::Sha, _>()),
        })
    }
}

impl Runs<cli::milestone::Mark, set![cli::milestone::Milestone, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::milestone::Mark, set![cli::milestone::Milestone, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        milestone::run(&g, &MilestoneOp::Mark {
            repo: repo_of!(args),
            sha:  given(args.operand::<cli::milestone::MarkSha, _>(), "sha")?.to_string(),
            tag:  args.flag::<cli::milestone::Tag, _>().get(),
        })
    }
}

impl Runs<cli::milestone::Show, set![cli::milestone::Milestone, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::milestone::Show, set![cli::milestone::Milestone, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        milestone::run(&g, &MilestoneOp::Show {
            repo: repo_of!(args),
            n:    value(args.operand::<cli::milestone::Number, _>()),
        })
    }
}

impl Runs<cli::milestone::Partition, set![cli::milestone::Milestone, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::milestone::Partition, set![cli::milestone::Milestone, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let repo = repo_of!(args);
        let (base, head) = range_of!(args);
        milestone::run(&g, &MilestoneOp::Partition {
            repo,
            base,
            head,
        })
    }
}

impl Runs<cli::milestone::StandIns, set![cli::milestone::Milestone, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::milestone::StandIns, set![cli::milestone::Milestone, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let repo = repo_of!(args);
        let (base, head) = range_of!(args);
        milestone::run(&g, &MilestoneOp::StandIns {
            repo,
            base,
            head,
        })
    }
}

impl Runs<cli::milestone::Branches, set![cli::milestone::Milestone, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::milestone::Branches, set![cli::milestone::Milestone, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        milestone::run(&g, &MilestoneOp::Branches {
            repo:      repo_of!(args),
            conflicts: args.flag::<cli::milestone::Conflicts, _>().get(),
        })
    }
}

impl Runs<cli::engine::Engine, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::engine::Engine, set![Homma]>) -> Result<Outcome> {
        let g = globals!(self, args);
        handed(&g, "engine", args.operand::<ToolVerb, _>())
    }
}

impl Runs<cli::engine::Pin, set![cli::engine::Engine, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::engine::Pin, set![cli::engine::Engine, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        engine::pin(&g, word(args.operand::<cli::engine::PinRelease, _>()))
    }
}

impl Runs<cli::hook::Hook, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::hook::Hook, set![Homma]>) -> Result<Outcome> {
        let g = globals!(self, args);
        handed(&g, "hook", args.operand::<ToolVerb, _>())
    }
}

impl Runs<cli::hook::Install, set![cli::hook::Hook, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::hook::Install, set![cli::hook::Hook, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let repo = given(args.operand::<cli::hook::RepoName, _>(), "repo")?;
        let cfg = load_config(&g)?;
        hook::install(&g, &cfg, repo)
    }
}

impl Runs<cli::hook::Doctor, set![cli::hook::Hook, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::hook::Doctor, set![cli::hook::Hook, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let cfg = load_config(&g)?;
        hook::doctor(&g, &cfg, word(args.operand::<cli::hook::Surveyed, _>()))
    }
}

impl Runs<cli::hook::Run, set![cli::hook::Hook, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::hook::Run, set![cli::hook::Hook, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let event = given(args.operand::<cli::hook::Event, _>(), "event")?;
        let passed = owned(args.operand::<cli::hook::Args, _>().iter());
        let cfg = load_config(&g)?;
        hook::run(&g, &cfg, event, &passed)
    }
}
