//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Command bodies. One module per top-level subcommand.
//!
//! Every command body takes the parsed [`crate::cli::Cli`] plus any
//! command-specific args, performs its work, and returns an
//! `anyhow::Result<()>`. Successful output goes to stdout via
//! [`crate::output::emit`]; errors propagate to `main` which writes them
//! to stderr and exits non-zero.

use anyhow::{Context, Result};
use homma_core::Config;

use crate::cli::{
    AgentOp,
    AgentsOp,
    Cli,
    Command,
    ConfigOp,
    DocsOp,
    ForgeOp,
    IdentityOp,
    LeaseOp,
    LineFormat,
    OrgOp,
    OutputFormat,
    RepoOp,
    RulesOp,
    SeatOp,
    SkillsOp,
    StartOp,
    SurfaceOp,
    ToolsOp,
};

pub mod agent;
pub mod agents;
pub mod aggregate;
pub mod answers;
pub mod archive;
pub mod ask;
pub mod capture;
pub mod config;
pub mod declared;
// homma's roots outside any repository read through `renki-dirs`, which builds on unix only
#[cfg(unix)]
pub mod dirs;
pub mod docs;
pub mod engine;
#[cfg(test)]
pub mod fake_git;
pub mod forge;
pub mod gates;
pub(crate) mod hold;
pub mod hook;
pub mod identity;
pub(crate) mod ignored;
pub mod lease;
pub mod local;
pub mod migrate;
pub mod milestone;
pub mod nudge;
pub mod org;
pub mod registry;
pub mod release;
pub mod repo;
pub mod rules;
#[cfg(feature = "search")]
pub mod search;
pub mod seat;
pub mod skills;
pub mod stand;
pub mod start;
pub mod status;
pub mod stray_targets;
pub mod summary;
pub mod surface;
pub mod tools;
pub(crate) mod util;
pub mod verify;
pub mod what;

/// Outcome of dispatching a command body.
///
/// Most commands either succeed or fail outright; some (notably `verify`)
/// run to completion, emit a structured report, and need the process to
/// exit non-zero. [`Outcome::ReportedFailure`] is the latter case: the
/// command already wrote its diagnostic to stdout; `main` translates this
/// into [`std::process::ExitCode::FAILURE`] without writing anything to
/// stderr (the report is the message). This keeps every exit through the
/// `main` return path so destructors and tracing flushes run normally.
pub enum Outcome {
    /// Command completed successfully. Exit 0.
    Ok,
    /// Command completed, emitted its own diagnostic, and signals a
    /// non-zero exit. Used by `verify` when checks fail.
    ReportedFailure,
    /// Command completed and asks the process to exit with this status. `answers delegate` uses 3
    /// to leave a write to mockspace, which is neither success nor failure.
    Exit(u8),
}

/// Dispatch the parsed CLI to the right command body.
pub fn run(cli: Cli) -> Result<Outcome> {
    match &cli.command {
        Command::Status {
            full,
        } => {
            let cfg = load_config(&cli)?;
            // Read here rather than by the manifest's loader, which every
            // command runs and none of the others has a use for.
            let local = homma_core::local::Local::load(&local::manifest_dir(&cli));
            status::run(&cfg, local, &local::manifest_dir(&cli), *full, cli.output)
        },
        Command::Org {
            op,
        } => {
            let path = config_path(&cli);
            let ws = org::load(&path)?;
            match op {
                OrgOp::List => {
                    for line in org::list(&ws) {
                        println!(
                            "{:<12} {:<8} {:<28} {}",
                            line.handle,
                            format!("{:?}", line.role).to_lowercase(),
                            org::describe(&line.staffing),
                            line.domain,
                        );
                    }
                },
                OrgOp::Add {
                    handle,
                    role,
                    nickname,
                    full_name,
                    domain,
                    staffed,
                    git_name,
                    git_email,
                    workspace,
                } => {
                    let mut ws = ws;
                    let mut id = homma_api::Identity::new((*role).into(), handle.clone());
                    id.staffed = *staffed;
                    id.nickname = nickname.clone();
                    id.full_name = full_name.clone();
                    id.domain = domain.clone();
                    id.git_name = git_name.clone();
                    id.git_email = git_email.clone();
                    id.workspace = workspace.clone();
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
                },
                OrgOp::Up {
                    handle,
                    root,
                } => {
                    // The configuration file's own directory, never the current
                    // one. The current directory says where somebody happened to
                    // be standing; treating that as the workspace cloned an
                    // arbitrary repository and wrote a participant's directories
                    // into whatever tree the operator was in.
                    let root = root.clone().unwrap_or_else(|| {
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
                },
            }
            Ok(Outcome::Ok)
        },
        Command::Verify {
            forge,
        } => {
            let cfg = load_config(&cli)?;
            verify::run(&cfg, *forge, cli.output)
        },
        Command::Repo {
            op,
        } => {
            match op {
                RepoOp::Status {
                    repo,
                } => {
                    let cfg = load_config(&cli)?;
                    repo::status::run(&cfg, repo, cli.output)?;
                    Ok(Outcome::Ok)
                },
                RepoOp::Config {
                    op,
                } => {
                    let cfg = load_config(&cli)?;
                    match op {
                        ConfigOp::Check {
                            repo,
                        } => config::check(&cfg, repo.as_deref(), cli.output),
                        ConfigOp::Init {
                            repo,
                        } => config::init(&cfg, repo.as_deref(), cli.output),
                    }
                },
            }
        },
        Command::Forge {
            op,
        } => {
            match op {
                ForgeOp::Show {
                    forge,
                    slug,
                } => {
                    let cfg = load_config(&cli)?;
                    forge::show::run(&cfg, forge, slug, cli.output)?;
                    Ok(Outcome::Ok)
                },
                ForgeOp::Exists {
                    forge,
                    slug,
                } => {
                    let cfg = load_config(&cli)?;
                    forge::exists::run(&cfg, forge, slug, cli.output)?;
                    Ok(Outcome::Ok)
                },
            }
        },
        Command::Migrate {
            repo,
            to,
            to_owner,
            to_org,
            source,
            dry_run,
        } => {
            let cfg = load_config(&cli)?;
            let opts = migrate::Opts {
                to_owner: to_owner.as_deref(),
                to_org:   *to_org,
                source:   source.as_deref(),
                dry_run:  *dry_run,
            };
            migrate::run(&cfg, repo, to, opts, cli.output)
        },
        Command::Archive {
            repo,
            from,
            owner,
        } => {
            let cfg = load_config(&cli)?;
            archive::run(&cfg, repo, from.as_deref(), owner.as_deref(), cli.output)?;
            Ok(Outcome::Ok)
        },
        Command::Capture {
            title,
            session,
            since,
            bears_on,
            into,
        } => {
            let cfg = load_config(&cli)?;
            let ws = org::load(&config_path(&cli))?;
            // The harness names the session to every shell it starts, by the variable the key
            // `[start] session_variable` names.
            let running = std::env::var(cfg.start.session_variable())
                .ok()
                .filter(|s| !s.is_empty());
            let ask = capture::Ask {
                title,
                session: session.as_deref(),
                since: *since,
                bears_on,
                into: into.as_deref(),
                store: ws.paths.captures.as_path(),
                copies: ws.paths.transcripts.as_path(),
                running: running.as_deref(),
            };
            // The store is checked against the whole list, like every other
            // place homma writes at a path somebody configured or named.
            let root = homma_api::AbsPath::new(
                std::path::absolute(&cfg.workspace.path)
                    .unwrap_or_else(|_| cfg.workspace.path.clone()),
            )
            .map_err(|e| anyhow::anyhow!("{e}"))?;
            let denied = homma_api::Denied::for_the_workspace(&ws, &root)?;
            capture::run(&cfg, &ask, &denied, cli.output)?;
            Ok(Outcome::Ok)
        },
        Command::Answers {
            op,
        } => answers::run(&cli, op),
        Command::Agent {
            op,
        } => {
            match op {
                AgentOp::Status {
                    repo,
                } => {
                    let cfg = load_config(&cli)?;
                    agent::status::run(&cfg, repo.as_deref(), cli.output)?;
                    Ok(Outcome::Ok)
                },
                AgentOp::Nudge {
                    event,
                } => {
                    nudge::run(load_config(&cli).map_err(|e| format!("{e:#}")), event);
                    Ok(Outcome::Ok)
                },
                AgentOp::Regen {
                    repo,
                    continue_on_error,
                    skip_cargo_mock,
                    skip_configs,
                    skip_aggregate,
                    skip_surfaces,
                    sweep_shared,
                } => {
                    let cfg = load_config(&cli)?;
                    // The identity index first, so each instance has one as current
                    // as its catalogue. A catalogue that does not load is said and
                    // the regen goes on: the rules a session loads matter more than
                    // the index, and the catalogue's own commands report it in full.
                    // An empty index where no agent is catalogued, so removing the last
                    // one leaves no stale index behind.
                    if let Err(e) = org::load(&config_path(&cli))
                        .and_then(|ws| identity::write_index(&cfg.workspace.path, &ws))
                    {
                        eprintln!("homma: the identity index was not written: {e:#}");
                    }
                    agent::regen::run_with(
                        &cfg,
                        repo.as_deref(),
                        agent::regen::Opts {
                            continue_on_error: *continue_on_error,
                            skip_cargo_mock:   *skip_cargo_mock,
                            skip_configs:      *skip_configs,
                            skip_aggregate:    *skip_aggregate,
                            skip_surfaces:     *skip_surfaces,
                            sweep_shared:      *sweep_shared,
                        },
                        cli.output,
                    )
                },
            }
        },
        Command::Release {
            op,
        } => release::run(&cli, op),
        Command::Milestone {
            op,
        } => milestone::run(&cli, op),
        Command::Engine {
            op,
        } => engine::run(&cli, op),
        Command::Hook {
            op,
        } => {
            let cfg = load_config(&cli)?;
            hook::run(&cli, &cfg, op)
        },
        Command::Local {
            op,
        } => local::run(&cli, op),
        Command::Docs {
            op,
        } => {
            match op {
                DocsOp::Status {
                    repo,
                } => {
                    let cfg = load_config(&cli)?;
                    docs::status::run(&cfg, repo.as_deref(), cli.output)?;
                    Ok(Outcome::Ok)
                },
            }
        },
        Command::Rules {
            op,
        } => {
            match op {
                RulesOp::About {
                    query,
                } => {
                    let cfg = load_config(&cli)?;
                    rules::about::run(&cfg, query, cli.output)?;
                    Ok(Outcome::Ok)
                },
                RulesOp::Render {
                    session,
                    principles,
                } => {
                    let cfg = load_config(&cli)?;
                    rules::render::run(&cfg, &config_path(&cli), session, principles, cli.output)?;
                    Ok(Outcome::Ok)
                },
                RulesOp::Load {
                    session,
                    principles,
                    modes,
                    all,
                } => {
                    let cfg = load_config(&cli)?;
                    rules::load::run(
                        &cfg,
                        &config_path(&cli),
                        session,
                        principles,
                        modes,
                        *all,
                        cli.output,
                    )?;
                    Ok(Outcome::Ok)
                },
            }
        },
        Command::Tools {
            op,
        } => {
            let root = tools::root(&config_path(&cli));
            match op {
                None | Some(ToolsOp::List {}) => tools::list(&root, cli.output),
                Some(ToolsOp::Check {}) => tools::check(&root, cli.output),
                Some(ToolsOp::Rows {
                    format,
                }) => {
                    let cfg = load_config(&cli)?;
                    let shown = match format {
                        LineFormat::Text => OutputFormat::Human,
                        LineFormat::Json => OutputFormat::Json,
                    };
                    tools::listing::run(&cfg, &config_path(&cli), shown)
                },
                Some(ToolsOp::Uncovered {
                    principles,
                    modes,
                }) => {
                    let cfg = load_config(&cli)?;
                    let manifest = config_path(&cli);
                    let ws = org::load(&manifest)?;
                    tools::uncovered::run(&cfg, &manifest, &ws, principles, modes)
                },
                Some(ToolsOp::Run {
                    name,
                    words,
                }) => tools::run_tool(&root, name, words, tools::Asked::ByName),
            }
        },
        Command::What {
            words,
            brief,
            limit,
            kinds,
            no_mock,
        } => {
            let path = config_path(&cli);
            let root = tools::root(&path);
            let cfg = if path.exists() { Some(load_config(&cli)?) } else { None };
            if let Some(file) = brief {
                let limit = limit.map_or(what::brief::LIMIT, |n| n as usize);
                return what::brief::run(&root, cfg.as_ref(), file, limit, kinds, cli.output);
            }
            what::run(
                &root,
                cfg.as_ref(),
                words,
                limit.map_or(5, |n| n as usize),
                kinds,
                *no_mock,
                cli.output,
            )
        },
        #[cfg(feature = "search")]
        Command::Search {
            words,
            preset,
            under,
            class,
            since,
            until,
            spoken,
            phrase,
            newest,
            only,
            members,
            limit,
            summarise,
        } => {
            let cfg = load_config(&cli)?;
            let root = tools::root(&config_path(&cli));
            let settings = search::discover::search_config(&cfg, *members)?;
            let one = |v: &Option<String>| v.iter().cloned().collect::<Vec<_>>();
            let flags = [
                ("under", under.clone()),
                ("class", class.clone()),
                ("since", one(since)),
                ("until", one(until)),
                ("spoken", one(spoken)),
                ("phrase", one(phrase)),
                ("newest", one(newest)),
            ]
            .into_iter()
            .filter(|(_, v)| !v.is_empty())
            .collect();
            let asked =
                search::Asked::compose(words, preset.as_deref(), &settings, flags, only.clone())?;
            let summary = search::pass_for(&asked, *summarise, || summary::settings(&cfg))?;
            let content = search::discover::content_name(cfg.content_repo.as_deref(), &root);
            let members = cfg.repos.iter().map(|(name, entry)| {
                (
                    name.clone(),
                    util::resolve_local_path(&cfg.workspace.path, &entry.local_path),
                )
            });
            let places =
                search::discover::places(&root, &content, &settings, members, &asked.only)?;
            search::run(
                places,
                &asked,
                asked.limit(limit.map(|n| n as usize), settings.listing_limit),
                summary.as_ref(),
                cli.output,
            )
        },
        Command::Ask {
            question,
        } => {
            let cfg = load_config(&cli)?;
            let root = tools::root(&config_path(&cli));
            ask::run(&cfg, &root, question)
        },
        Command::Summarise {
            brief,
            file,
        } => {
            let cfg = load_config(&cli)?;
            summary::run(&cfg, brief, file.as_deref())
        },
        Command::External(words) => {
            let root = tools::root(&config_path(&cli));
            let Some((name, rest)) = words.split_first() else {
                anyhow::bail!("no command given");
            };
            let name = name.to_string_lossy();
            tools::run_tool(&root, &name, rest, tools::Asked::AsSubcommand)
        },
        Command::Skills {
            op,
        } => {
            match op {
                SkillsOp::List {} => {
                    let cfg = load_config(&cli)?;
                    skills::list::run(&cfg, cli.output)?;
                    Ok(Outcome::Ok)
                },
                SkillsOp::Render {
                    session,
                    modes,
                } => {
                    let cfg = load_config(&cli)?;
                    skills::render::run(&cfg, &config_path(&cli), session, modes, cli.output)?;
                    Ok(Outcome::Ok)
                },
            }
        },
        Command::Agents {
            op,
        } => {
            match op {
                AgentsOp::List {} => {
                    let cfg = load_config(&cli)?;
                    agents::list::run(&cfg, cli.output)?;
                    Ok(Outcome::Ok)
                },
                AgentsOp::Render {
                    against,
                    seat,
                } => {
                    let cfg = load_config(&cli)?;
                    agents::render::run(
                        &cfg,
                        &config_path(&cli),
                        against.as_deref(),
                        seat.as_deref(),
                        cli.output,
                    )
                },
            }
        },
        Command::Seat {
            op,
        } => {
            let cfg = load_config(&cli)?;
            let manifest = config_path(&cli);
            match op {
                SeatOp::Bind {
                    role,
                } => {
                    let ws = org::load(&manifest)?;
                    seat::bind(&cfg, &manifest, &ws, role.as_deref())
                },
                SeatOp::Check {
                    names,
                } => {
                    let ws = org::load(&manifest)?;
                    seat::check(&cfg, &manifest, &ws, names)
                },
                SeatOp::MayDispatch {
                    class,
                } => {
                    let ws = org::load(&manifest)?;
                    seat::may_dispatch(&cfg, &manifest, &ws, class)
                },
                SeatOp::Denied {} => seat::denied(&cfg, &mut std::io::stdin().lock()),
                SeatOp::Identity {
                    address,
                } => seat::identity(&cfg, &manifest, cli.dir.as_deref(), *address),
                SeatOp::Offered {
                    format,
                    denied,
                    id,
                } => {
                    let ws = org::load(&manifest)?;
                    seat::offered(&cfg, &manifest, &ws, id.as_deref(), *denied, *format)
                },
                SeatOp::Given {
                    format,
                    id,
                    against,
                    list,
                } => {
                    let ws = org::load(&manifest)?;
                    let mut out = surface::Printer::new(*format);
                    let outcome = seat::given(
                        &cfg,
                        &manifest,
                        &ws,
                        id.as_deref(),
                        against.as_deref(),
                        list.as_deref(),
                        &mut out,
                    );
                    out.print()?;
                    outcome
                },
            }
        },
        Command::Start {
            role,
            op,
        } => {
            let cfg = load_config(&cli)?;
            let manifest = config_path(&cli);
            // The option the command line gave, which names the tree a verb judges where no
            // variable of the host does.
            let dir = cli.dir.as_deref();
            match op {
                None => start::start(&cfg, &manifest, dir, role.as_deref()),
                Some(StartOp::Plan {
                    name,
                }) => {
                    let ws = org::load(&manifest)?;
                    start::plan(&cfg, &manifest, &ws, name.as_deref())
                },
                Some(StartOp::Wait {}) => start::wait(&cfg, dir),
                Some(StartOp::Show {}) => start::show(&cfg, dir),
                Some(StartOp::Held {}) => start::held(&cfg, dir),
                Some(StartOp::Rehearse {
                    plant,
                }) => start::rehearse(&cfg, &manifest, dir, *plant),
                Some(StartOp::Prompt {
                    text,
                    role: prompt_role,
                }) => {
                    let ws = org::load(&manifest)?;
                    start::prompt(&cfg, &manifest, dir, &ws, *text, prompt_role.as_deref())
                },
                Some(StartOp::Field {
                    name,
                }) => start::field(&cfg, dir, name),
                Some(StartOp::Run {
                    queue,
                }) => start::run(&cfg, &manifest, dir, *queue),
                Some(StartOp::Removal {
                    id,
                }) => start::removal(&cfg, id),
                Some(StartOp::Found) => start::found(&cfg),
            }
        },
        Command::Surface {
            format,
            op,
        } => {
            let cfg = load_config(&cli)?;
            let manifest = config_path(&cli);
            let mut out = surface::Printer::new(*format);
            let outcome = match op {
                SurfaceOp::Guarded {} => surface::guarded(&cfg, &mut out),
                SurfaceOp::Show {
                    key,
                } => surface::show(&cfg, &manifest, key.as_deref(), &mut out),
                SurfaceOp::ByHand {} => surface::by_hand(&cfg, &manifest, &mut out),
                SurfaceOp::Write {} => surface::write(&cfg, &manifest, &mut out),
                SurfaceOp::Check {} => surface::check(&cfg, &manifest, &mut out),
                SurfaceOp::Put {
                    key,
                } => surface::put(&cfg, &manifest, key, &mut out),
                SurfaceOp::Unlisted {
                    list,
                    host,
                } => surface::unlisted(&cfg, &manifest, list, host.as_deref(), &mut out),
                SurfaceOp::Changes {
                    range,
                    check,
                } => {
                    surface::changes(
                        &cfg,
                        &manifest,
                        range.as_deref(),
                        check.as_deref(),
                        &mut out,
                    )
                },
            };
            out.print()?;
            outcome
        },
        Command::Identity {
            op,
        } => {
            let cfg = load_config(&cli)?;
            match op {
                IdentityOp::Render {
                    names,
                } => {
                    identity::render(&cfg, names, cli.output)?;
                    Ok(Outcome::Ok)
                },
                IdentityOp::Launch {
                    name,
                    args,
                } => {
                    identity::launch(&cfg, name, args)?;
                    Ok(Outcome::Ok)
                },
                IdentityOp::Match {
                    address,
                } => {
                    let ws = org::load(&config_path(&cli))?;
                    match identity::match_line(&ws, address) {
                        Some(line) => {
                            println!("{line}");
                            Ok(Outcome::Ok)
                        },
                        None => Ok(Outcome::Exit(1)),
                    }
                },
                IdentityOp::Index => {
                    let ws = org::load(&config_path(&cli))?;
                    let path = identity::write_index(&cfg.workspace.path, &ws)?;
                    println!("{}", path.display());
                    Ok(Outcome::Ok)
                },
                IdentityOp::Lease {
                    op,
                } => {
                    use homma_org::lease::Ask;
                    let ws = org::load(&config_path(&cli))?;
                    let root = &cfg.workspace.path;
                    let now = jiff::Timestamp::now();
                    let (handle, done) = match op {
                        LeaseOp::Take {
                            handle,
                            session,
                            job,
                            replaces,
                            minutes,
                        } => {
                            let ask = Ask::Take {
                                session,
                                job,
                                replaces: replaces.as_deref(),
                            };
                            (handle, lease::run(root, &ws, handle, ask, *minutes, now)?)
                        },
                        LeaseOp::Renew {
                            handle,
                            session,
                            minutes,
                        } => {
                            let ask = Ask::Renew {
                                session,
                            };
                            (handle, lease::run(root, &ws, handle, ask, *minutes, now)?)
                        },
                        LeaseOp::Release {
                            handle,
                            session,
                        } => {
                            let ask = Ask::Release {
                                session,
                            };
                            (handle, lease::run(root, &ws, handle, ask, None, now)?)
                        },
                        LeaseOp::Show {
                            handle,
                        } => {
                            let handle = &lease::entry(&ws, handle)?.handle;
                            let (held, _) = lease::read(root, &ws, handle)?;
                            println!("{}", lease::describe(handle, held.as_ref()));
                            return Ok(Outcome::Ok);
                        },
                    };
                    let held = match &done {
                        lease::Done::Held(l) => Some(l),
                        lease::Done::Free => None,
                    };
                    let handle = &lease::entry(&ws, handle)?.handle;
                    println!("{}", lease::describe(handle, held));
                    Ok(Outcome::Ok)
                },
            }
        },
    }
}

/// Where the configuration is, from the two flags that can say so.
///
/// `--config` names the file and wins. `--dir` names the directory it sits in,
/// which is what the launcher passes, resolved absolutely, so the command
/// operates on the same workspace whichever directory it was typed in. With
/// neither, the bare name is left relative and resolves against the current
/// directory, which is the shape a hand-run command in a workspace root wants.
///
/// One function rather than a computation repeated per command: the `org` arm
/// carried its own copy and would have kept reading `./homma.toml` while every
/// other command honoured `--dir`.
pub(crate) fn config_path(cli: &Cli) -> std::path::PathBuf {
    manifest_path(cli.config.as_deref(), cli.dir.as_deref())
}

/// [`config_path`] over the two flags themselves, for a command line that did not parse into a [`Cli`].
pub(crate) fn manifest_path(
    config: Option<&std::path::Path>,
    dir: Option<&std::path::Path>,
) -> std::path::PathBuf {
    if let Some(path) = config {
        return path.to_path_buf();
    }
    match dir {
        Some(dir) => dir.join("homma.toml"),
        None => std::path::PathBuf::from("homma.toml"),
    }
}

/// Resolve the config path and parse it.
pub(crate) fn load_config(cli: &Cli) -> Result<Config> {
    let path = config_path(cli);
    let cfg = Config::from_path(&path)
        .with_context(|| format!("loading config from {}", path.display()))?;
    say_unread(cli, &cfg);
    Ok(cfg)
}

/// [`load_config`] with every clone of the workspace a member, whatever `repos` the local file names.
pub(crate) fn load_config_whole(cli: &Cli) -> Result<Config> {
    let path = config_path(cli);
    let cfg = Config::from_path_whole(&path)
        .with_context(|| format!("loading config from {}", path.display()))?;
    say_unread(cli, &cfg);
    Ok(cfg)
}

/// The unread entries said once on stderr, by every verb but the two that say
/// them themselves: `status`, in its report, and `agent regen` where it refuses
/// over them.
fn say_unread(cli: &Cli, cfg: &Config) {
    static SAID: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    let says_itself = match &cli.command {
        Command::Status {
            ..
        } => true,
        Command::Agent {
            op: AgentOp::Regen {
                ..
            },
        } => cfg.unread_refusal("agent").is_some(),
        _ => false,
    };
    if says_itself {
        return;
    }
    if let Some(note) = cfg.unread_note() {
        if !SAID.swap(true, std::sync::atomic::Ordering::Relaxed) {
            eprintln!("homma: {note}");
        }
    }
}

#[cfg(test)]
mod config_path_tests {
    use clap::Parser;

    use super::*;

    /// Parse a `homma-engine` command line the way `main` does.
    fn parsed(args: &[&str]) -> Cli {
        let mut argv = vec!["homma-engine"];
        argv.extend_from_slice(args);
        Cli::try_parse_from(argv).expect("these arguments should parse")
    }

    #[test]
    fn the_dir_flag_is_accepted_at_all() {
        // The launcher passes it unconditionally, so an engine that rejects it
        // cannot be run through the launcher at all. That is how it was found:
        // `error: unexpected argument '--dir' found`, on every subcommand.
        let cli = parsed(&["--dir", "/tmp/ws", "status"]);
        assert_eq!(cli.dir.as_deref(), Some(std::path::Path::new("/tmp/ws")));
    }

    #[test]
    fn the_config_sits_in_the_directory_the_dir_flag_names() {
        let cli = parsed(&["--dir", "/tmp/ws", "status"]);
        assert_eq!(
            config_path(&cli),
            std::path::PathBuf::from("/tmp/ws/homma.toml")
        );
    }

    #[test]
    fn a_named_config_wins_over_the_directory() {
        let cli = parsed(&["--dir", "/tmp/ws", "-c", "/elsewhere/other.toml", "status"]);
        assert_eq!(
            config_path(&cli),
            std::path::PathBuf::from("/elsewhere/other.toml")
        );
    }

    #[test]
    fn with_neither_flag_the_bare_name_resolves_against_the_current_directory() {
        let cli = parsed(&["status"]);
        let path = config_path(&cli);
        assert_eq!(path, std::path::PathBuf::from("homma.toml"));
        assert!(
            path.is_relative(),
            "a hand-run command in a workspace root reads that root's config"
        );
    }

    #[test]
    fn the_flag_parses_through_a_nested_subcommand_too() {
        // `org list` is two levels down, and a flag that is global on the root
        // but not inherited would be rejected there. This is about parsing;
        // that the `org` body actually honours it is
        // `runs_from_anywhere.rs`, which runs the binary.
        let cli = parsed(&["--dir", "/tmp/ws", "org", "list"]);
        assert_eq!(
            config_path(&cli),
            std::path::PathBuf::from("/tmp/ws/homma.toml")
        );
    }

    #[test]
    fn the_flag_is_taken_after_the_subcommand_too() {
        // Which is how a user types it, and how anything forwarding arguments
        // through a subcommand would end up ordering them.
        let cli = parsed(&["status", "--dir", "/tmp/ws"]);
        assert_eq!(
            config_path(&cli),
            std::path::PathBuf::from("/tmp/ws/homma.toml")
        );
    }
}
