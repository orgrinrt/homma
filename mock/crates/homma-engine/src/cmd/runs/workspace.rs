//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `status`, `org`, `verify`, `repo`, `forge`, `docs`, `migrate` and `archive`.

use anyhow::{Context, Result};
use kolli::{Bound, Runs, set};

use super::{given, handed, text, word};
use crate::cli::shared::ToolVerb;
use crate::cli::{self, Homma, RoleArg};
use crate::cmd::{
    Engine,
    Outcome,
    archive,
    config,
    config_path,
    docs,
    forge,
    load_config,
    load_config_unsaid,
    local,
    migrate,
    org,
    registry,
    repo,
    stand,
    status,
    verify,
};

impl Runs<cli::status::Status, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::status::Status, set![Homma]>) -> Result<Outcome> {
        let g = globals!(self, args);
        let full = args.flag::<cli::status::Full, _>().get();
        let named = args
            .flag::<cli::status::Only, _>()
            .iter()
            .copied()
            .collect();
        let only = status::only::Selection::of(named);
        let cfg = load_config_unsaid(&g)?;
        // Read here rather than by the manifest's loader, which every
        // command runs and none of the others has a use for.
        let local = homma_core::local::Local::load(&local::manifest_dir(&g));
        status::run(&cfg, local, &local::manifest_dir(&g), &only, full, g.output)
    }
}

impl Runs<cli::org::Org, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::org::Org, set![Homma]>) -> Result<Outcome> {
        let g = globals!(self, args);
        handed(&g, "org", args.operand::<ToolVerb, _>())
    }
}

impl Runs<cli::org::List, set![cli::org::Org, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::org::List, set![cli::org::Org, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let ws = org::load(&config_path(&g))?;
        for line in org::list(&ws) {
            println!(
                "{:<12} {:<8} {:<28} {}",
                line.handle,
                format!("{:?}", line.role).to_lowercase(),
                org::describe(&line.staffing),
                line.domain,
            );
        }
        Ok(Outcome::Ok)
    }
}

impl Runs<cli::org::Add, set![cli::org::Org, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::org::Add, set![cli::org::Org, Homma]>,
    ) -> Result<Outcome> {
        use cli::org::{
            Domain,
            FullName,
            GitEmail,
            GitName,
            Handle,
            Nickname,
            OrgRole,
            Staffed,
            Workspace,
        };

        let g = globals!(self, args);
        let path = config_path(&g);
        let mut ws = org::load(&path)?;
        let role: RoleArg = given(args.flag::<OrgRole, _>(), "--role")?;
        let handle = given(args.operand::<Handle, _>(), "handle")?;
        let mut id = homma_api::Identity::new(role.into(), handle.to_string());
        id.staffed = args.flag::<Staffed, _>().get();
        id.nickname = text(args.flag::<Nickname, _>());
        id.full_name = text(args.flag::<FullName, _>());
        id.domain = text(args.flag::<Domain, _>());
        id.git_name = text(args.flag::<GitName, _>());
        id.git_email = text(args.flag::<GitEmail, _>());
        id.workspace = text(args.flag::<Workspace, _>());
        let staffing = id.staffing();
        org::add(&mut ws, id.clone())?;

        // Appended, so every comment and every hand-chosen ordering
        // in the registry survives being added to. Written through a
        // temporary and renamed, so a short write cannot leave a
        // registry nothing can parse.
        // The registry is written at a path the operator named,
        // so it is checked like every other operator-named path.
        //
        // **Against the whole list, which it was not.** This passed
        // `Denied::from_env()` alone, which is one of the three
        // kinds of denied place, so a registry could be rewritten
        // inside a participant's workspace while the readme said it
        // was checked against the same list as everything else.
        //
        // `for_standing_up` still cannot serve: it needs a standee
        // and nobody is being stood up. What this needs is every
        // participant's workspace with no exclusion, since the
        // registry belongs to the workspace it configures rather
        // than to any of them, and that is what
        // `for_the_workspace` is.
        let base = homma_api::AbsPath::new(
            std::path::absolute(&path)
                .unwrap_or_else(|_| path.clone())
                .parent()
                .unwrap_or(std::path::Path::new("/"))
                .to_path_buf(),
        )
        .map_err(|e| anyhow::anyhow!("{e}"))?;
        let denied = homma_api::Denied::for_the_workspace(&ws, &base)?;
        registry::append_entry(&path, &id, &denied)?;

        println!("{} {}", id.handle, org::describe(&staffing));
        Ok(Outcome::Ok)
    }
}

impl Runs<cli::org::Up, set![cli::org::Org, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::org::Up, set![cli::org::Org, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let path = config_path(&g);
        let ws = org::load(&path)?;
        let handle = given(args.operand::<cli::org::Handle, _>(), "handle")?;
        // The configuration file's own directory, never the current
        // one. The current directory says where somebody happened to
        // be standing; treating that as the workspace cloned an
        // arbitrary repository and wrote a participant's directories
        // into whatever tree the operator was in.
        let root = super::path(args.flag::<cli::org::Root, _>()).unwrap_or_else(|| {
            path.parent()
                .filter(|p| !p.as_os_str().is_empty())
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| std::path::PathBuf::from("."))
        });
        // The one place a relative path becomes absolute, and the
        // only place that resolution is a judgement rather than a
        // type: everything downstream takes `AbsPath`.
        let root = match homma_api::AbsPath::new(&root) {
            Ok(p) => p,
            Err(_) => homma_api::AbsPath::resolve(&homma_api::AbsPath::cwd()?, &root),
        }
        .canonical()
        .with_context(|| format!("resolving the workspace root {}", root.display()))?;
        let out = stand::stand_up(&ws, &root, handle, &homma_core::repo::GixGit)?;
        println!("{} {}", out.handle, out.home);
        println!(
            "  workspace  {} ({})",
            out.workspace.display(),
            if out.cloned { "cloned" } else { "already there" }
        );
        println!("  definition {}", out.definition);
        println!("  twin       {}", out.twin_definition);
        Ok(Outcome::Ok)
    }
}

impl Runs<cli::verify::Verify, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::verify::Verify, set![Homma]>) -> Result<Outcome> {
        let g = globals!(self, args);
        let cfg = load_config(&g)?;
        verify::run(&cfg, args.flag::<cli::verify::Forge, _>().get(), g.output)
    }
}

impl Runs<cli::repo::Repo, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::repo::Repo, set![Homma]>) -> Result<Outcome> {
        let g = globals!(self, args);
        handed(&g, "repo", args.operand::<ToolVerb, _>())
    }
}

impl Runs<cli::repo::Status, set![cli::repo::Repo, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::repo::Status, set![cli::repo::Repo, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let name = given(args.operand::<cli::repo::RepoName, _>(), "repo")?;
        let cfg = load_config(&g)?;
        repo::status::run(&cfg, name, g.output)?;
        Ok(Outcome::Ok)
    }
}

impl Runs<cli::repo::Config, set![cli::repo::Repo, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::repo::Config, set![cli::repo::Repo, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        crate::screen::bare(&["repo", "config"], &g)
    }
}

impl Runs<cli::repo::Check, set![cli::repo::Config, cli::repo::Repo, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::repo::Check, set![cli::repo::Config, cli::repo::Repo, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let cfg = load_config(&g)?;
        config::check(&cfg, word(args.flag::<cli::repo::OnlyRepo, _>()), g.output)
    }
}

impl Runs<cli::repo::Init, set![cli::repo::Config, cli::repo::Repo, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::repo::Init, set![cli::repo::Config, cli::repo::Repo, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let cfg = load_config(&g)?;
        config::init(&cfg, word(args.flag::<cli::repo::OnlyRepo, _>()), g.output)
    }
}

impl Runs<cli::forge::Forge, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::forge::Forge, set![Homma]>) -> Result<Outcome> {
        let g = globals!(self, args);
        handed(&g, "forge", args.operand::<ToolVerb, _>())
    }
}

impl Runs<cli::forge::Show, set![cli::forge::Forge, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::forge::Show, set![cli::forge::Forge, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let profile = given(args.operand::<cli::forge::Profile, _>(), "forge")?;
        let slug = given(args.operand::<cli::forge::Slug, _>(), "slug")?;
        let cfg = load_config(&g)?;
        forge::show::run(&cfg, profile, slug, g.output)?;
        Ok(Outcome::Ok)
    }
}

impl Runs<cli::forge::Exists, set![cli::forge::Forge, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::forge::Exists, set![cli::forge::Forge, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let profile = given(args.operand::<cli::forge::Profile, _>(), "forge")?;
        let slug = given(args.operand::<cli::forge::Slug, _>(), "slug")?;
        let cfg = load_config(&g)?;
        forge::exists::run(&cfg, profile, slug, g.output)?;
        Ok(Outcome::Ok)
    }
}

impl Runs<cli::docs::Docs, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::docs::Docs, set![Homma]>) -> Result<Outcome> {
        let g = globals!(self, args);
        handed(&g, "docs", args.operand::<ToolVerb, _>())
    }
}

impl Runs<cli::docs::Status, set![cli::docs::Docs, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::docs::Status, set![cli::docs::Docs, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let cfg = load_config(&g)?;
        docs::status::run(&cfg, word(args.flag::<cli::docs::OnlyRepo, _>()), g.output)?;
        Ok(Outcome::Ok)
    }
}

impl Runs<cli::migrate::Migrate, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::migrate::Migrate, set![Homma]>) -> Result<Outcome> {
        use cli::migrate::{DryRun, Repo, Source, To, ToOrg, ToOwner};

        let g = globals!(self, args);
        let repo = given(args.operand::<Repo, _>(), "repo")?;
        let to = given(args.flag::<To, _>(), "--to")?;
        let cfg = load_config(&g)?;
        let opts = migrate::Opts {
            to_owner: word(args.flag::<ToOwner, _>()),
            to_org:   args.flag::<ToOrg, _>().get(),
            source:   word(args.flag::<Source, _>()),
            dry_run:  args.flag::<DryRun, _>().get(),
        };
        migrate::run(&cfg, repo, to, opts, g.output)
    }
}

impl Runs<cli::archive::Archive, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::archive::Archive, set![Homma]>) -> Result<Outcome> {
        let g = globals!(self, args);
        let repo = given(args.operand::<cli::archive::Repo, _>(), "repo")?;
        let cfg = load_config(&g)?;
        archive::run(
            &cfg,
            repo,
            word(args.flag::<cli::archive::From, _>()),
            word(args.flag::<cli::archive::Owner, _>()),
            g.output,
        )?;
        Ok(Outcome::Ok)
    }
}
