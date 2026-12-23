//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a session loads: `agent`, `rules`, `skills`, `agents` and `local`.

use anyhow::Result;
use kolli::{Bound, Runs, set};

use super::{given, handed, text, word};
use crate::cli::shared::ToolVerb;
use crate::cli::{self, Homma};
use crate::cmd::{
    Engine,
    Outcome,
    agent,
    agents,
    config_path,
    identity,
    load_config,
    load_config_unsaid,
    local,
    nudge,
    org,
    rules,
    say_unread,
    skills,
};

impl Runs<cli::agent::Agent, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::agent::Agent, set![Homma]>) -> Result<Outcome> {
        let g = globals!(self, args);
        handed(&g, "agent", args.operand::<ToolVerb, _>())
    }
}

impl Runs<cli::agent::Status, set![cli::agent::Agent, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::agent::Status, set![cli::agent::Agent, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let cfg = load_config(&g)?;
        agent::status::run(&cfg, word(args.flag::<cli::agent::OnlyRepo, _>()), g.output)?;
        Ok(Outcome::Ok)
    }
}

impl Runs<cli::agent::Nudge, set![cli::agent::Agent, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::agent::Nudge, set![cli::agent::Agent, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let event = given(args.operand::<cli::agent::Event, _>(), "event")?;
        nudge::run(load_config(&g).map_err(|e| format!("{e:#}")), event);
        Ok(Outcome::Ok)
    }
}

impl Runs<cli::agent::Regen, set![cli::agent::Agent, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::agent::Regen, set![cli::agent::Agent, Homma]>,
    ) -> Result<Outcome> {
        use cli::agent::{
            ContinueOnError,
            OnlyRepo,
            SkipAggregate,
            SkipCargoMock,
            SkipConfigs,
            SkipSurfaces,
            SweepShared,
        };

        let g = globals!(self, args);
        let cfg = load_config_unsaid(&g)?;
        // The regen says the unread entries itself where it refuses over them.
        if cfg.unread_refusal("agent").is_none() {
            say_unread(&cfg);
        }
        // The identity index first, so each instance has one as current
        // as its catalogue. A catalogue that does not load is said and
        // the regen goes on: the rules a session loads matter more than
        // the index, and the catalogue's own commands report it in full.
        // An empty index where no agent is catalogued, so removing the last
        // one leaves no stale index behind.
        if let Err(e) = org::load(&config_path(&g))
            .and_then(|ws| identity::write_index(&cfg.workspace.path, &ws))
        {
            eprintln!("homma: the identity index was not written: {e:#}");
        }
        agent::regen::run_with(
            &cfg,
            word(args.flag::<OnlyRepo, _>()),
            agent::regen::Opts {
                continue_on_error: args.flag::<ContinueOnError, _>().get(),
                skip_cargo_mock:   args.flag::<SkipCargoMock, _>().get(),
                skip_configs:      args.flag::<SkipConfigs, _>().get(),
                skip_aggregate:    args.flag::<SkipAggregate, _>().get(),
                skip_surfaces:     args.flag::<SkipSurfaces, _>().get(),
                sweep_shared:      args.flag::<SweepShared, _>().get(),
            },
            g.output,
        )
    }
}

impl Runs<cli::rules::Rules, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::rules::Rules, set![Homma]>) -> Result<Outcome> {
        let g = globals!(self, args);
        handed(&g, "rules", args.operand::<ToolVerb, _>())
    }
}

impl Runs<cli::rules::About, set![cli::rules::Rules, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::rules::About, set![cli::rules::Rules, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let query = given(args.operand::<cli::rules::Query, _>(), "query")?;
        let cfg = load_config(&g)?;
        rules::about::run(&cfg, query, g.output)?;
        Ok(Outcome::Ok)
    }
}

impl Runs<cli::rules::Render, set![cli::rules::Rules, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::rules::Render, set![cli::rules::Rules, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let principles = principles!(args)?;
        let session = session!(args);
        let cfg = load_config(&g)?;
        rules::render::run(&cfg, &config_path(&g), &session, &principles, g.output)?;
        Ok(Outcome::Ok)
    }
}

impl Runs<cli::rules::Load, set![cli::rules::Rules, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::rules::Load, set![cli::rules::Rules, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let session = session!(args);
        let all = args.flag::<cli::rules::All, _>().get();
        crate::cmd::unfit::at_most_one((all, "--all"), (session.role.is_some(), "--role"))?;
        crate::cmd::unfit::at_most_one((all, "--all"), (session.place.is_some(), "--place"))?;
        let principles = principles!(args)?;
        let modes = modes!(args)?;
        let cfg = load_config(&g)?;
        rules::load::run(
            &cfg,
            &config_path(&g),
            &session,
            &principles,
            &modes,
            all,
            g.output,
        )?;
        Ok(Outcome::Ok)
    }
}

impl Runs<cli::skills::Skills, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::skills::Skills, set![Homma]>) -> Result<Outcome> {
        let g = globals!(self, args);
        handed(&g, "skills", args.operand::<ToolVerb, _>())
    }
}

impl Runs<cli::skills::List, set![cli::skills::Skills, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::skills::List, set![cli::skills::Skills, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let cfg = load_config(&g)?;
        skills::list::run(&cfg, g.output)?;
        Ok(Outcome::Ok)
    }
}

impl Runs<cli::skills::Render, set![cli::skills::Skills, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::skills::Render, set![cli::skills::Skills, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let session = session!(args);
        let modes = modes!(args)?;
        let cfg = load_config(&g)?;
        skills::render::run(&cfg, &config_path(&g), &session, &modes, g.output)?;
        Ok(Outcome::Ok)
    }
}

impl Runs<cli::agents::Agents, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::agents::Agents, set![Homma]>) -> Result<Outcome> {
        let g = globals!(self, args);
        handed(&g, "agents", args.operand::<ToolVerb, _>())
    }
}

impl Runs<cli::agents::List, set![cli::agents::Agents, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::agents::List, set![cli::agents::Agents, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let cfg = load_config(&g)?;
        agents::list::run(&cfg, g.output)?;
        Ok(Outcome::Ok)
    }
}

impl Runs<cli::agents::Render, set![cli::agents::Agents, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::agents::Render, set![cli::agents::Agents, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let against = super::path(args.flag::<cli::agents::Against, _>());
        let seat = text(args.operand::<cli::agents::Seat, _>());
        crate::cmd::unfit::only_with((seat.is_some(), "<seat>"), (against.is_some(), "--against"))?;
        let cfg = load_config(&g)?;
        agents::render::run(
            &cfg,
            &config_path(&g),
            against.as_deref(),
            seat.as_deref(),
            g.output,
        )
    }
}

impl Runs<cli::local::Local, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::local::Local, set![Homma]>) -> Result<Outcome> {
        let g = globals!(self, args);
        handed(&g, "local", args.operand::<ToolVerb, _>())
    }
}

impl Runs<cli::local::Init, set![cli::local::Local, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::local::Init, set![cli::local::Local, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let work = given(args.flag::<cli::local::Work, _>(), "--work")?;
        local::run(&g, &local::LocalOp::Init {
            work: work.to_string(),
        })
    }
}

impl Runs<cli::local::Show, set![cli::local::Local, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::local::Show, set![cli::local::Local, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        local::run(&g, &local::LocalOp::Show {
            effective: args.flag::<cli::local::Effective, _>().get(),
        })
    }
}

impl Runs<cli::local::List, set![cli::local::Local, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::local::List, set![cli::local::Local, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        local::run(&g, &local::LocalOp::List)
    }
}

impl Runs<cli::local::Install, set![cli::local::Local, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::local::Install, set![cli::local::Local, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let name = given(args.operand::<cli::local::Stored, _>(), "name")?;
        local::run(&g, &local::LocalOp::Install {
            name:    name.to_string(),
            replace: args.flag::<cli::local::Replace, _>().get(),
        })
    }
}

impl Runs<cli::local::Set, set![cli::local::Local, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::local::Set, set![cli::local::Local, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let key = given(args.operand::<cli::local::Key, _>(), "key")?;
        let value = given(args.operand::<cli::local::Setting, _>(), "value")?;
        local::run(&g, &local::LocalOp::Set {
            key:   key.to_string(),
            value: value.to_string(),
        })
    }
}
