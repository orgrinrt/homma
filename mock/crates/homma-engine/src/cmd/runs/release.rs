//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `release` and the groups under it.

use anyhow::Result;
use kolli::{Bound, Runs, set};

use super::{given, handed, text, word};
use crate::cli::release::{TargetArgs, auth, estate, versions};
use crate::cli::shared::ToolVerb;
use crate::cli::{self, Homma};
use crate::cmd::release::auth::AuthOp;
use crate::cmd::release::estate::EstateOp;
use crate::cmd::release::versions::VersionsOp;
use crate::cmd::unfit::{at_most_one, only_with};
use crate::cmd::{Engine, Globals, Outcome, release};

impl Runs<cli::release::Release, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::release::Release, set![Homma]>) -> Result<Outcome> {
        let g = globals!(self, args);
        handed(&g, "release", args.operand::<ToolVerb, _>())
    }
}

impl Runs<cli::release::Check, set![cli::release::Release, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::release::Check, set![cli::release::Release, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let cfg = release::config_for(&g, release::Clones::Every)?;
        release::check_cmd(&g, &cfg, word(args.operand::<cli::release::Repo, _>()))
    }
}

impl Runs<cli::release::Gate, set![cli::release::Release, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::release::Gate, set![cli::release::Release, Homma]>,
    ) -> Result<Outcome> {
        use cli::release::{Await, Hook, Post, Repo, Sha};

        let g = globals!(self, args);
        let sha = word(args.flag::<Sha, _>());
        let hook = args.flag::<Hook, _>().get();
        let post = word(args.flag::<Post, _>());
        let wait = args.flag::<Await, _>().get();
        at_most_one((hook, "--hook"), (sha.is_some(), "--sha"))?;
        at_most_one((hook, "--hook"), (post.is_some(), "--post"))?;
        at_most_one((post.is_some(), "--post"), (sha.is_some(), "--sha"))?;
        only_with((wait, "--await"), (post.is_some(), "--post"))?;
        // under the hook the first positional is git's remote name, not
        // a repo; the repo is the one the working directory is in
        let repo = if hook { None } else { word(args.operand::<Repo, _>()) };
        let cfg = release::config_for(&g, release::Clones::Every)?;
        release::gate_cmd(&g, &cfg, repo, sha, hook, post, wait)
    }
}

impl Runs<cli::release::Plan, set![cli::release::Release, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::release::Plan, set![cli::release::Release, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let target = TargetArgs::from_held(
            args.flag::<cli::release::Level, _>(),
            args.flag::<cli::release::Version, _>(),
        );
        target.fits()?;
        let repo = word(args.operand::<cli::release::Repo, _>());
        let cfg = release::config_for(&g, release::Clones::Every)?;
        release::plan_cmd(&g, &cfg, repo, release::aimed(repo, &target)?)
    }
}

impl Runs<cli::release::Run, set![cli::release::Release, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::release::Run, set![cli::release::Release, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let target = TargetArgs::from_held(
            args.flag::<cli::release::Level, _>(),
            args.flag::<cli::release::Version, _>(),
        );
        target.fits()?;
        let repo = word(args.operand::<cli::release::RunRepo, _>());
        let cfg = release::config_for(&g, release::Clones::for_run(repo))?;
        release::run_cmd(
            &g,
            &cfg,
            repo,
            release::aimed(repo, &target)?,
            args.flag::<cli::release::DryRun, _>().get(),
            args.flag::<cli::release::NoAttach, _>().get(),
        )
    }
}

impl Runs<cli::release::Badges, set![cli::release::Release, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::release::Badges, set![cli::release::Release, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let repo = given(args.operand::<cli::release::BadgeRepo, _>(), "repo")?;
        let cfg = release::config_for(&g, release::Clones::Every)?;
        release::badges_cmd(&g, &cfg, repo)
    }
}

/// A `release auth` line: the group run bare, or one of its verbs.
fn credentials(g: &Globals, op: Option<AuthOp>, no_browser: bool) -> Result<Outcome> {
    let cfg = release::config_for(g, release::Clones::Every)?;
    release::auth::run(g, &cfg, op.as_ref(), no_browser)
}

impl Runs<auth::Auth, set![cli::release::Release, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, auth::Auth, set![cli::release::Release, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        credentials(&g, None, args.flag::<auth::NoBrowser, _>().get())
    }
}

/// A verb of `release auth`, reading the group's `--no-browser` from above.
macro_rules! auth_verb {
    ($command:ty, |$args:ident| $op:expr) => {
        impl Runs<$command, set![auth::Auth, cli::release::Release, Homma]> for Engine {
            fn run<'a>(
                &mut self,
                $args: Bound<'a, $command, set![auth::Auth, cli::release::Release, Homma]>,
            ) -> Result<Outcome> {
                let g = globals!(self, $args);
                let op = $op;
                credentials(&g, Some(op), $args.above::<auth::NoBrowser, _>().get())
            }
        }
    };
}

/// The registry a verb of `release auth` names.
macro_rules! registry {
    ($args:ident) => {
        given($args.operand::<auth::Registry, _>(), "name")?.to_string()
    };
}

auth_verb!(auth::Status, |args| AuthOp::Status);
auth_verb!(auth::Fix, |args| {
    AuthOp::Fix {
        name: registry!(args),
    }
});
auth_verb!(auth::Forget, |args| {
    AuthOp::Forget {
        name: registry!(args),
    }
});
auth_verb!(auth::Expiry, |args| {
    AuthOp::Expiry {
        name: registry!(args),
        date: given(args.operand::<auth::Date, _>(), "date")?.to_string(),
    }
});
auth_verb!(auth::Token, |args| {
    AuthOp::Token {
        name: registry!(args),
    }
});
auth_verb!(auth::Npmrc, |args| AuthOp::Npmrc);
auth_verb!(auth::Env, |args| AuthOp::Env);
auth_verb!(auth::Diagnose, |args| {
    AuthOp::Diagnose {
        name: registry!(args),
    }
});

/// A `release versions` line: the group run bare, or one of its verbs.
fn timeline(
    g: &Globals,
    op: Option<VersionsOp>,
    repo: Option<&str>,
    all: bool,
    manifest: Option<&str>,
) -> Result<Outcome> {
    let cfg = release::config_for(g, release::Clones::Every)?;
    release::versions::run(g, &cfg, op.as_ref(), repo, all, manifest)
}

impl Runs<versions::Versions, set![cli::release::Release, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, versions::Versions, set![cli::release::Release, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let repo = word(args.operand::<cli::release::Repo, _>());
        let all = args.flag::<versions::All, _>().get();
        at_most_one((all, "--all"), (repo.is_some(), "<repo>"))?;
        timeline(
            &g,
            None,
            repo,
            all,
            word(args.flag::<versions::Manifest, _>()),
        )
    }
}

/// A verb of `release versions`, with the manifest its line names where it takes one.
macro_rules! versions_verb {
    ($command:ty, |$args:ident| $op:expr, $manifest:expr) => {
        impl Runs<$command, set![versions::Versions, cli::release::Release, Homma]> for Engine {
            fn run<'a>(
                &mut self,
                $args: Bound<'a, $command, set![versions::Versions, cli::release::Release, Homma]>,
            ) -> Result<Outcome> {
                let g = globals!(self, $args);
                let op = $op;
                timeline(&g, Some(op), None, false, $manifest)
            }
        }
    };
}

versions_verb!(
    versions::Plan,
    |args| {
        VersionsOp::Plan {
            repo: text(args.operand::<cli::release::Repo, _>()),
        }
    },
    word(args.flag::<versions::VerbManifest, _>())
);
versions_verb!(
    versions::Tag,
    |args| {
        VersionsOp::Tag {
            repo: text(args.operand::<cli::release::Repo, _>()),
        }
    },
    word(args.flag::<versions::VerbManifest, _>())
);
versions_verb!(
    versions::Retag,
    |args| {
        VersionsOp::Retag {
            repo:  text(args.operand::<versions::RetagRepo, _>()),
            apply: args.flag::<versions::Apply, _>().get(),
        }
    },
    None
);

/// A `release estate` line: the group run bare, or one of its views.
fn measured(g: &Globals, op: Option<EstateOp>, json: Option<&str>) -> Result<Outcome> {
    let cfg = release::config_for(g, release::Clones::Every)?;
    release::estate::run(g, &cfg, op.as_ref(), json.map(std::path::Path::new))
}

impl Runs<estate::Estate, set![cli::release::Release, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, estate::Estate, set![cli::release::Release, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        measured(&g, None, word(args.flag::<estate::Json, _>()))
    }
}

impl Runs<estate::Jumps, set![estate::Estate, cli::release::Release, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, estate::Jumps, set![estate::Estate, cli::release::Release, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        measured(&g, Some(EstateOp::Jumps), None)
    }
}

impl Runs<estate::Missing, set![estate::Estate, cli::release::Release, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, estate::Missing, set![estate::Estate, cli::release::Release, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        measured(&g, Some(EstateOp::Missing), None)
    }
}
