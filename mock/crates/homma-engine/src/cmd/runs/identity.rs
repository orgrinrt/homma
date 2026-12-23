//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `identity`, `capture` and `answers`.

use anyhow::Result;
use homma_org::lease::Ask;
use kolli::{Bound, Runs, set};

use super::{given, handed, owned, path, text, value, word};
use crate::cli::shared::ToolVerb;
use crate::cli::{self, Homma};
use crate::cmd::answers::{self, AnswersOp, TakenFrom};
use crate::cmd::unfit::Unfit;
use crate::cmd::{
    Engine,
    Globals,
    Outcome,
    capture,
    config_path,
    identity,
    lease,
    load_config,
    org,
};

impl Runs<cli::identity::Identity, set![Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::identity::Identity, set![Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        handed(&g, "identity", args.operand::<ToolVerb, _>())
    }
}

impl Runs<cli::identity::Render, set![cli::identity::Identity, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::identity::Render, set![cli::identity::Identity, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let names = owned(args.operand::<cli::identity::Names, _>().iter());
        let cfg = load_config(&g)?;
        identity::render(&cfg, &names, g.output)?;
        Ok(Outcome::Ok)
    }
}

impl Runs<cli::identity::Launch, set![cli::identity::Identity, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::identity::Launch, set![cli::identity::Identity, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let name = given(args.operand::<cli::identity::Name, _>(), "name")?;
        let passed = owned(args.operand::<cli::identity::Args, _>().iter());
        let cfg = load_config(&g)?;
        identity::launch(&cfg, name, &passed)?;
        Ok(Outcome::Ok)
    }
}

impl Runs<cli::identity::Match, set![cli::identity::Identity, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::identity::Match, set![cli::identity::Identity, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let address = given(args.operand::<cli::identity::Address, _>(), "address")?;
        load_config(&g)?;
        let ws = org::load(&config_path(&g))?;
        match identity::match_line(&ws, address) {
            Some(line) => {
                println!("{line}");
                Ok(Outcome::Ok)
            },
            None => Ok(Outcome::Exit(1)),
        }
    }
}

impl Runs<cli::identity::Index, set![cli::identity::Identity, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::identity::Index, set![cli::identity::Identity, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let cfg = load_config(&g)?;
        let ws = org::load(&config_path(&g))?;
        let path = identity::write_index(&cfg.workspace.path, &ws)?;
        println!("{}", path.display());
        Ok(Outcome::Ok)
    }
}

impl Runs<cli::identity::Lease, set![cli::identity::Identity, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::identity::Lease, set![cli::identity::Identity, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        crate::screen::bare(&["identity", "lease"], &g)
    }
}

/// A write of the lease of `handle`, and who holds it after.
fn held_after(g: &Globals, handle: &str, ask: Ask<'_>, minutes: Option<u32>) -> Result<Outcome> {
    let cfg = load_config(g)?;
    let ws = org::load(&config_path(g))?;
    let now = jiff::Timestamp::now();
    let done = lease::run(&cfg.workspace.path, &ws, handle, ask, minutes, now)?;
    let held = match &done {
        lease::Done::Held(l) => Some(l),
        lease::Done::Free => None,
    };
    let handle = &lease::entry(&ws, handle)?.handle;
    println!("{}", lease::describe(handle, held));
    Ok(Outcome::Ok)
}

impl Runs<cli::identity::Take, set![cli::identity::Lease, cli::identity::Identity, Homma]>
    for Engine
{
    fn run<'a>(
        &mut self,
        args: Bound<
            'a,
            cli::identity::Take,
            set![cli::identity::Lease, cli::identity::Identity, Homma],
        >,
    ) -> Result<Outcome> {
        use cli::identity::{Handle, Job, Minutes, Replaces, Session};

        let g = globals!(self, args);
        let handle = given(args.operand::<Handle, _>(), "handle")?;
        let ask = Ask::Take {
            session:  given(args.flag::<Session, _>(), "--session")?,
            job:      given(args.flag::<Job, _>(), "--job")?,
            replaces: word(args.flag::<Replaces, _>()),
        };
        held_after(&g, handle, ask, value(args.flag::<Minutes, _>()))
    }
}

impl Runs<cli::identity::Renew, set![cli::identity::Lease, cli::identity::Identity, Homma]>
    for Engine
{
    fn run<'a>(
        &mut self,
        args: Bound<
            'a,
            cli::identity::Renew,
            set![cli::identity::Lease, cli::identity::Identity, Homma],
        >,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let handle = given(args.operand::<cli::identity::Handle, _>(), "handle")?;
        let ask = Ask::Renew {
            session: given(args.flag::<cli::identity::Session, _>(), "--session")?,
        };
        held_after(
            &g,
            handle,
            ask,
            value(args.flag::<cli::identity::Minutes, _>()),
        )
    }
}

impl Runs<cli::identity::Release, set![cli::identity::Lease, cli::identity::Identity, Homma]>
    for Engine
{
    fn run<'a>(
        &mut self,
        args: Bound<
            'a,
            cli::identity::Release,
            set![cli::identity::Lease, cli::identity::Identity, Homma],
        >,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let handle = given(args.operand::<cli::identity::Handle, _>(), "handle")?;
        let ask = Ask::Release {
            session: given(args.flag::<cli::identity::Session, _>(), "--session")?,
        };
        held_after(&g, handle, ask, None)
    }
}

impl Runs<cli::identity::Show, set![cli::identity::Lease, cli::identity::Identity, Homma]>
    for Engine
{
    fn run<'a>(
        &mut self,
        args: Bound<
            'a,
            cli::identity::Show,
            set![cli::identity::Lease, cli::identity::Identity, Homma],
        >,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let handle = given(args.operand::<cli::identity::Handle, _>(), "handle")?;
        let cfg = load_config(&g)?;
        let ws = org::load(&config_path(&g))?;
        let handle = &lease::entry(&ws, handle)?.handle;
        let (held, _) = lease::read(&cfg.workspace.path, &ws, handle)?;
        println!("{}", lease::describe(handle, held.as_ref()));
        Ok(Outcome::Ok)
    }
}

impl Runs<cli::capture::Capture, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::capture::Capture, set![Homma]>) -> Result<Outcome> {
        use cli::capture::{BearsOn, Into, Session, Since, Title};

        let g = globals!(self, args);
        let title = given(args.flag::<Title, _>(), "--title")?;
        let bears_on = owned(args.flag::<BearsOn, _>().iter());
        let into = path(args.flag::<Into, _>());
        let cfg = load_config(&g)?;
        let ws = org::load(&config_path(&g))?;
        // The harness names the session to every shell it starts, by the variable the key
        // `[start] session_variable` names.
        let running = std::env::var(cfg.start.session_variable())
            .ok()
            .filter(|s| !s.is_empty());
        let ask = capture::Ask {
            title,
            session: word(args.flag::<Session, _>()),
            since: value(args.flag::<Since, _>()),
            bears_on: &bears_on,
            into: into.as_deref(),
            store: ws.paths.captures.as_path(),
            copies: ws.paths.transcripts.as_path(),
            running: running.as_deref(),
        };
        // The store is checked against the whole list, like every other
        // place homma writes at a path somebody configured or named.
        let root = homma_api::AbsPath::new(
            std::path::absolute(&cfg.workspace.path).unwrap_or_else(|_| cfg.workspace.path.clone()),
        )
        .map_err(|e| anyhow::anyhow!("{e}"))?;
        let denied = homma_api::Denied::for_the_workspace(&ws, &root)?;
        capture::run(&cfg, &ask, &denied, g.output)?;
        Ok(Outcome::Ok)
    }
}

impl Runs<cli::answers::Answers, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::answers::Answers, set![Homma]>) -> Result<Outcome> {
        let g = globals!(self, args);
        handed(&g, "answers", args.operand::<ToolVerb, _>())
    }
}

impl Runs<cli::answers::Take, set![cli::answers::Answers, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::answers::Take, set![cli::answers::Answers, Homma]>,
    ) -> Result<Outcome> {
        use cli::answers::{Channel, Documents, From, Into};

        let g = globals!(self, args);
        let documents = path(args.flag::<Documents, _>());
        let channel = text(args.flag::<Channel, _>());
        let from = text(args.flag::<From, _>());
        let source = match (documents, channel, from) {
            (Some(dir), None, None) => TakenFrom::Documents(dir),
            (None, Some(name), from) => {
                TakenFrom::Channel {
                    name,
                    from,
                }
            },
            (Some(_), Some(_), _) => return Err(Unfit::Both("--documents", "--channel").into()),
            (Some(_), None, Some(_)) => {
                return Err(Unfit::Without {
                    given: "--from",
                    needs: "--channel",
                }
                .into());
            },
            (None, None, _) => {
                return Err(Unfit::Neither(vec!["--documents", "--channel"]).into());
            },
        };
        answers::run(&g, &AnswersOp::Take {
            source,
            into: path(args.flag::<Into, _>()),
        })
    }
}

impl Runs<cli::answers::Delegate, set![cli::answers::Answers, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::answers::Delegate, set![cli::answers::Answers, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let target = given(args.operand::<cli::answers::Target, _>(), "target")?;
        let field = given(args.operand::<cli::answers::Field, _>(), "field")?;
        let value = given(args.operand::<cli::answers::Words, _>(), "value")?;
        answers::run(&g, &AnswersOp::Delegate {
            target: target.to_string(),
            field:  field.to_string(),
            value:  value.to_string(),
        })
    }
}

impl Runs<cli::answers::Hook, set![cli::answers::Answers, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::answers::Hook, set![cli::answers::Answers, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        answers::run(&g, &AnswersOp::Hook {
            remove: args.flag::<cli::answers::Remove, _>().get(),
        })
    }
}
