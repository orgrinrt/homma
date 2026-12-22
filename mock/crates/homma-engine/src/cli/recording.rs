//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A handler that records which command a line ran and what it held, so a test reads a line the way
//! the engine does and runs nothing.

use kolli::{Bound, Flag, Handler, Help, Maybe, Operand, Outcome, Runs, Stop, read as bind, set};

use super::release::{TargetArgs, auth, estate, versions};
use super::search::{SearchArgs, search_args};
use super::*;
use crate::cmd::Globals;

/// What a line ran.
#[derive(Debug)]
pub struct Seen {
    /// The command's names from below the root, space separated; empty for the root.
    pub ran:     &'static str,
    /// What the root's flags gave.
    pub globals: Globals,
    /// Each flag and operand the command declares, by its name, with what it held.
    held:        Vec<(&'static str, Vec<String>)>,
    /// What a release is aimed at, for the verbs that take it.
    pub target:  Option<TargetArgs>,
    /// What a search was asked, for `search`.
    pub search:  Option<SearchArgs>,
}

impl Seen {
    /// Every value the flag or operand `name` held.
    pub fn all(&self, name: &str) -> &[String] {
        &self
            .held
            .iter()
            .find(|(held, _)| *held == name)
            .unwrap_or_else(|| panic!("`{}` declares no `{name}`", self.ran))
            .1
    }

    /// The one value `name` held, if it was given.
    pub fn one(&self, name: &str) -> Option<&str> {
        self.all(name).first().map(String::as_str)
    }

    /// Whether the switch or flag `name` was given.
    pub fn on(&self, name: &str) -> bool {
        !self.all(name).is_empty()
    }
}

/// Why a line ran nothing.
#[derive(Debug)]
pub enum Stopped {
    /// `--help` or `-h`.
    Help(Help),
    /// The line the reader refused it with.
    Refused(String),
}

struct Recorder;

impl Handler for Recorder {
    type Out = Seen;
    type Root = Homma;
}

/// Read `args`, the words after the program's name.
pub fn read(args: &[&str]) -> Result<Seen, Stopped> {
    match bind(args, &mut Recorder) {
        Outcome::Ok(seen) => Ok(seen),
        Outcome::Err(Stop::Help(help)) => Err(Stopped::Help(help)),
        Outcome::Err(Stop::Refused(refusal)) => {
            let mut rows = [0usize; 64];
            let mut line = String::new();
            kolli::refused("homma", &refusal, &mut rows, &mut line).expect("a string takes it");
            Err(Stopped::Refused(line))
        },
    }
}

/// [`read`], for a line that runs.
pub fn ran(args: &[&str]) -> Seen {
    read(args).unwrap_or_else(|stop| panic!("{args:?} stopped: {stop:?}"))
}

/// [`read`], for a line the reader refuses.
pub fn refusal(args: &[&str]) -> String {
    match read(args) {
        Err(Stopped::Refused(line)) => line,
        other => panic!("{args:?} was not refused: {other:?}"),
    }
}

fn one<T: ToString>(held: &Maybe<T>) -> Vec<String> {
    match held {
        Maybe::Is(value) => vec![value.to_string()],
        Maybe::Isnt => Vec::new(),
    }
}

fn shown<T: std::fmt::Debug>(held: &Maybe<T>) -> Vec<String> {
    match held {
        Maybe::Is(value) => vec![format!("{value:?}")],
        Maybe::Isnt => Vec::new(),
    }
}

fn written(held: &Maybe<Maybe<&str>>) -> Vec<String> {
    match held {
        Maybe::Is(Maybe::Is(value)) => vec![(*value).to_string()],
        Maybe::Is(Maybe::Isnt) => vec!["true".to_string()],
        Maybe::Isnt => Vec::new(),
    }
}

macro_rules! held {
    ($args:ident, switch $f:ty) => {
        (
            <$f as Flag>::LONG,
            if **$args.flag::<$f, _>() { vec![String::new()] } else { Vec::new() },
        )
    };
    ($args:ident, value $f:ty) => {
        (<$f as Flag>::LONG, one($args.flag::<$f, _>()))
    };
    ($args:ident, choice $f:ty) => {
        (<$f as Flag>::LONG, shown($args.flag::<$f, _>()))
    };
    ($args:ident, attached $f:ty) => {
        (<$f as Flag>::LONG, written($args.flag::<$f, _>()))
    };
    ($args:ident, many $f:ty) => {
        (
            <$f as Flag>::LONG,
            $args
                .flag::<$f, _>()
                .iter()
                .map(|v| v.to_string())
                .collect(),
        )
    };
    ($args:ident, choices $f:ty) => {
        (
            <$f as Flag>::LONG,
            $args
                .flag::<$f, _>()
                .iter()
                .map(|v| format!("{v:?}"))
                .collect(),
        )
    };
    ($args:ident, word $o:ty) => {
        (<$o as Operand>::NAME, one($args.operand::<$o, _>()))
    };
    ($args:ident, words $o:ty) => {
        (
            <$o as Operand>::NAME,
            $args
                .operand::<$o, _>()
                .iter()
                .map(|v| v.to_string())
                .collect(),
        )
    };
    ($args:ident, handed $o:ty) => {
        (
            <$o as Operand>::NAME,
            $args
                .operand::<$o, _>()
                .iter()
                .map(|v| v.to_string())
                .collect(),
        )
    };
}

/// A command under the trail that reaches it, and what of it to record.
macro_rules! records {
    (
        $command:ty, [$($path:ty),+], $ran:literal
        $(, $kind:ident $item:ty)*
        $(; target $target:expr)?
    ) => {
        impl Runs<$command, set![$($path),+]> for Recorder {
            fn run<'a>(&mut self, args: Bound<'a, $command, set![$($path),+]>) -> Seen {
                Seen {
                    ran:     $ran,
                    globals: Globals::from_held(
                        args.above::<Config, _>(),
                        args.above::<Dir, _>(),
                        args.above::<Output, _>(),
                        args.above::<Verbose, _>(),
                    ),
                    held:    vec![$(held!(args, $kind $item)),*],
                    target:  None,
                    search:  None,
                }
            }
        }
    };
}

/// A release verb that takes a level or a version.
macro_rules! aimed {
    ($command:ty, $ran:literal $(, $kind:ident $item:ty)*) => {
        impl Runs<$command, set![release::Release, Homma]> for Recorder {
            fn run<'a>(
                &mut self,
                args: Bound<'a, $command, set![release::Release, Homma]>,
            ) -> Seen {
                Seen {
                    ran:     $ran,
                    globals: Globals::from_held(
                        args.above::<Config, _>(),
                        args.above::<Dir, _>(),
                        args.above::<Output, _>(),
                        args.above::<Verbose, _>(),
                    ),
                    held:    vec![$(held!(args, $kind $item)),*],
                    target:  Some(TargetArgs::from_held(
                        args.flag::<release::Level, _>(),
                        args.flag::<release::Version, _>(),
                    )),
                    search:  None,
                }
            }
        }
    };
}

impl Runs<Homma, set![]> for Recorder {
    fn run<'a>(&mut self, args: Bound<'a, Homma, set![]>) -> Seen {
        Seen {
            ran:     "",
            globals: Globals::from_held(
                args.flag::<Config, _>(),
                args.flag::<Dir, _>(),
                args.flag::<Output, _>(),
                args.flag::<Verbose, _>(),
            ),
            held:    vec![held!(args, switch Version), held!(args, handed ToolWords)],
            target:  None,
            search:  None,
        }
    }
}

records!(status::Status, [Homma], "status", switch status::Full);

records!(org::Org, [Homma], "org", handed shared::ToolVerb);
records!(org::List, [org::Org, Homma], "org list");
records!(
    org::Add, [org::Org, Homma], "org add",
    choice org::OrgRole, value org::Nickname, value org::FullName, value org::Domain,
    switch org::Staffed, value org::GitName, value org::GitEmail, value org::Workspace,
    word org::Handle
);
records!(org::Up, [org::Org, Homma], "org up", value org::Root, word org::Handle);

records!(verify::Verify, [Homma], "verify", switch verify::Forge);

records!(repo::Repo, [Homma], "repo", handed shared::ToolVerb);
records!(repo::Status, [repo::Repo, Homma], "repo status", word repo::RepoName);
records!(repo::Config, [repo::Repo, Homma], "repo config");
records!(
    repo::Check, [repo::Config, repo::Repo, Homma], "repo config check", value repo::OnlyRepo
);
records!(repo::Init, [repo::Config, repo::Repo, Homma], "repo config init", value repo::OnlyRepo);

records!(forge::Forge, [Homma], "forge", handed shared::ToolVerb);
records!(forge::Show, [forge::Forge, Homma], "forge show", word forge::Profile, word forge::Slug);
records!(
    forge::Exists, [forge::Forge, Homma], "forge exists", word forge::Profile, word forge::Slug
);

records!(agent::Agent, [Homma], "agent", handed shared::ToolVerb);
records!(agent::Status, [agent::Agent, Homma], "agent status", value agent::OnlyRepo);
records!(agent::Nudge, [agent::Agent, Homma], "agent nudge", word agent::Event);
records!(
    agent::Regen, [agent::Agent, Homma], "agent regen",
    value agent::OnlyRepo, switch agent::ContinueOnError, switch agent::SkipCargoMock,
    switch agent::SkipConfigs, switch agent::SkipAggregate, switch agent::SkipSurfaces,
    switch agent::SweepShared
);

records!(docs::Docs, [Homma], "docs", handed shared::ToolVerb);
records!(docs::Status, [docs::Docs, Homma], "docs status", value docs::OnlyRepo);

records!(local::Local, [Homma], "local", handed shared::ToolVerb);
records!(local::Init, [local::Local, Homma], "local init", value local::Work);
records!(local::Show, [local::Local, Homma], "local show", switch local::Effective);
records!(local::List, [local::Local, Homma], "local list");
records!(
    local::Install, [local::Local, Homma], "local install", switch local::Replace,
    word local::Stored
);
records!(local::Set, [local::Local, Homma], "local set", word local::Key, word local::Setting);

records!(rules::Rules, [Homma], "rules", handed shared::ToolVerb);
records!(rules::About, [rules::Rules, Homma], "rules about", word rules::Query);
records!(
    rules::Render, [rules::Rules, Homma], "rules render",
    value shared::Role, value shared::At, value shared::Principles,
    value shared::PrinciplePrefix, value shared::PrincipleTitle
);
records!(
    rules::Load, [rules::Rules, Homma], "rules load",
    value shared::Role, value shared::At, value shared::Principles,
    value shared::PrinciplePrefix, value shared::PrincipleTitle, value shared::Modes,
    value shared::ModePrefix, value shared::ModeBodyMax, switch shared::NoEffort,
    switch rules::All
);

records!(skills::Skills, [Homma], "skills", handed shared::ToolVerb);
records!(skills::List, [skills::Skills, Homma], "skills list");
records!(
    skills::Render, [skills::Skills, Homma], "skills render",
    value shared::Role, value shared::At, value shared::Modes, value shared::ModePrefix,
    value shared::ModeBodyMax, switch shared::NoEffort
);

records!(agents::Agents, [Homma], "agents", handed shared::ToolVerb);
records!(agents::List, [agents::Agents, Homma], "agents list");
records!(
    agents::Render, [agents::Agents, Homma], "agents render", value agents::Against,
    word agents::Seat
);

records!(seat::Seat, [Homma], "seat", handed shared::ToolVerb);
records!(seat::Bind, [seat::Seat, Homma], "seat bind", value seat::BindRole);
records!(seat::Check, [seat::Seat, Homma], "seat check", words seat::Names);
records!(seat::MayDispatch, [seat::Seat, Homma], "seat may-dispatch", word seat::Class);
records!(seat::Denied, [seat::Seat, Homma], "seat denied");
records!(
    seat::Offered, [seat::Seat, Homma], "seat offered", choice seat::Format,
    switch seat::DeniedOnly, word seat::Id
);
records!(seat::Identity, [seat::Seat, Homma], "seat identity", switch seat::Address);
records!(
    seat::Given, [seat::Seat, Homma], "seat given", choice seat::Format, value seat::Against,
    value seat::KeyList, word seat::Id
);

records!(
    start::Start, [Homma], "start", value start::StartRole, handed shared::ToolVerb
);
records!(start::Plan, [start::Start, Homma], "start plan", word start::Named);
records!(start::Wait, [start::Start, Homma], "start wait");
records!(start::Show, [start::Start, Homma], "start show");
records!(start::Held, [start::Start, Homma], "start held");
records!(start::Rehearse, [start::Start, Homma], "start rehearse", switch start::Plant);
records!(
    start::Prompt, [start::Start, Homma], "start prompt", switch start::AsText,
    value start::PromptRole
);
records!(start::Field, [start::Start, Homma], "start field", word start::FieldName);
records!(start::Run, [start::Start, Homma], "start run", value start::Queue);
records!(start::Removal, [start::Start, Homma], "start removal", word start::RemovalId);
records!(start::Found, [start::Start, Homma], "start found");

records!(
    surface::Surface, [Homma], "surface", choice surface::Format, handed shared::ToolVerb
);
records!(
    surface::Guarded,
    [surface::Surface, Homma],
    "surface guarded"
);
records!(surface::Show, [surface::Surface, Homma], "surface show", word surface::Key);
records!(
    surface::ByHand,
    [surface::Surface, Homma],
    "surface by-hand"
);
records!(surface::Write, [surface::Surface, Homma], "surface write");
records!(surface::Check, [surface::Surface, Homma], "surface check");
records!(surface::Put, [surface::Surface, Homma], "surface put", word surface::PutKey);
records!(
    surface::Unlisted, [surface::Surface, Homma], "surface unlisted", value surface::Host,
    word surface::KeyList
);
records!(
    surface::Changes, [surface::Surface, Homma], "surface changes", value surface::Message,
    word surface::Range
);

records!(release::Release, [Homma], "release", handed shared::ToolVerb);
records!(release::Check, [release::Release, Homma], "release check", word release::Repo);
records!(
    release::Gate, [release::Release, Homma], "release gate", value release::Sha,
    switch release::Hook, value release::Post, switch release::Await, word release::Repo,
    words release::GitArgs
);
aimed!(release::Plan, "release plan", word release::Repo);
aimed!(
    release::Run, "release run", switch release::DryRun, switch release::NoAttach,
    word release::Repo
);
records!(release::Badges, [release::Release, Homma], "release badges", word release::BadgeRepo);

records!(auth::Auth, [release::Release, Homma], "release auth", switch auth::NoBrowser);

/// A verb of `release auth`, which reads the group's `--no-browser` from above.
macro_rules! auth_verb {
    ($command:ty, $ran:literal $(, $item:ty)*) => {
        impl Runs<$command, set![auth::Auth, release::Release, Homma]> for Recorder {
            fn run<'a>(
                &mut self,
                args: Bound<'a, $command, set![auth::Auth, release::Release, Homma]>,
            ) -> Seen {
                Seen {
                    ran:     $ran,
                    globals: Globals::from_held(
                        args.above::<Config, _>(),
                        args.above::<Dir, _>(),
                        args.above::<Output, _>(),
                        args.above::<Verbose, _>(),
                    ),
                    held:    vec![
                        (
                            <auth::NoBrowser as Flag>::LONG,
                            if **args.above::<auth::NoBrowser, _>() {
                                vec![String::new()]
                            } else {
                                Vec::new()
                            },
                        ),
                        $(held!(args, word $item)),*
                    ],
                    target:  None,
                    search:  None,
                }
            }
        }
    };
}

auth_verb!(auth::Status, "release auth status");
auth_verb!(auth::Fix, "release auth fix", auth::Registry);
auth_verb!(auth::Forget, "release auth forget", auth::Registry);
auth_verb!(
    auth::Expiry,
    "release auth expiry",
    auth::Registry,
    auth::Date
);
auth_verb!(auth::Token, "release auth token", auth::Registry);
auth_verb!(auth::Npmrc, "release auth npmrc");
auth_verb!(auth::Env, "release auth env");
auth_verb!(auth::Diagnose, "release auth diagnose", auth::Registry);

records!(
    versions::Versions, [release::Release, Homma], "release versions", switch versions::All,
    value versions::Manifest, word release::Repo
);

/// A verb of `release versions`, which reads the group's `--manifest` from above.
macro_rules! versions_verb {
    ($command:ty, $ran:literal $(, $kind:ident $item:ty)*) => {
        impl Runs<$command, set![versions::Versions, release::Release, Homma]> for Recorder {
            fn run<'a>(
                &mut self,
                args: Bound<'a, $command, set![versions::Versions, release::Release, Homma]>,
            ) -> Seen {
                Seen {
                    ran:     $ran,
                    globals: Globals::from_held(
                        args.above::<Config, _>(),
                        args.above::<Dir, _>(),
                        args.above::<Output, _>(),
                        args.above::<Verbose, _>(),
                    ),
                    held:    vec![
                        (
                            <versions::Manifest as Flag>::LONG,
                            one(args.above::<versions::Manifest, _>()),
                        ),
                        $(held!(args, $kind $item)),*
                    ],
                    target:  None,
                    search:  None,
                }
            }
        }
    };
}

versions_verb!(versions::Plan, "release versions plan", word release::Repo);
versions_verb!(versions::Tag, "release versions tag", word release::Repo);
versions_verb!(versions::Retag, "release versions retag", switch versions::Apply, word release::Repo);

records!(estate::Estate, [release::Release, Homma], "release estate", value estate::Json);
records!(
    estate::Jumps,
    [estate::Estate, release::Release, Homma],
    "release estate jumps"
);
records!(
    estate::Missing,
    [estate::Estate, release::Release, Homma],
    "release estate missing"
);

records!(milestone::Milestone, [Homma], "milestone", handed shared::ToolVerb);
records!(
    milestone::Base, [milestone::Milestone, Homma], "milestone base", word milestone::RepoName
);
records!(
    milestone::Freeze, [milestone::Milestone, Homma], "milestone freeze", word milestone::RepoName
);
records!(
    milestone::Pin, [milestone::Milestone, Homma], "milestone pin", word milestone::RepoName,
    word milestone::Sha
);
records!(
    milestone::Mark, [milestone::Milestone, Homma], "milestone mark", switch milestone::Tag,
    word milestone::RepoName, word milestone::MarkSha
);
records!(
    milestone::Show, [milestone::Milestone, Homma], "milestone show", word milestone::RepoName,
    word milestone::Number
);
records!(
    milestone::Partition, [milestone::Milestone, Homma], "milestone partition",
    word milestone::RepoName, word milestone::BaseSha, word milestone::HeadSha
);
records!(
    milestone::StandIns, [milestone::Milestone, Homma], "milestone stand-ins",
    word milestone::RepoName, word milestone::BaseSha, word milestone::HeadSha
);
records!(
    milestone::Branches, [milestone::Milestone, Homma], "milestone branches",
    word milestone::RepoName
);

records!(engine::Engine, [Homma], "engine", handed shared::ToolVerb);
records!(engine::Pin, [engine::Engine, Homma], "engine pin", word engine::PinRelease);

records!(hook::Hook, [Homma], "hook", handed shared::ToolVerb);
records!(hook::Install, [hook::Hook, Homma], "hook install", word hook::RepoName);
records!(hook::Doctor, [hook::Hook, Homma], "hook doctor", word hook::Surveyed);
records!(hook::Run, [hook::Hook, Homma], "hook run", word hook::Event, handed hook::Args);

records!(
    migrate::Migrate, [Homma], "migrate", value migrate::To, value migrate::ToOwner,
    switch migrate::ToOrg, value migrate::Source, switch migrate::DryRun, word migrate::Repo
);
records!(
    archive::Archive, [Homma], "archive", value archive::From, value archive::Owner,
    word archive::Repo
);
records!(
    capture::Capture, [Homma], "capture", value capture::Title, value capture::Session,
    value capture::Since, many capture::BearsOn, value capture::Into
);

records!(answers::Answers, [Homma], "answers", handed shared::ToolVerb);
records!(
    answers::Take, [answers::Answers, Homma], "answers take", value answers::Channel,
    value answers::From, value answers::Into
);
records!(
    answers::Delegate, [answers::Answers, Homma], "answers delegate", word answers::Target,
    word answers::Field, word answers::Words
);
records!(answers::Hook, [answers::Answers, Homma], "answers hook", switch answers::Remove);

records!(identity::Identity, [Homma], "identity", handed shared::ToolVerb);
records!(
    identity::Render, [identity::Identity, Homma], "identity render", words identity::Names
);
records!(
    identity::Launch, [identity::Identity, Homma], "identity launch", word identity::Name,
    handed identity::Args
);
records!(identity::Match, [identity::Identity, Homma], "identity match", word identity::Address);
records!(
    identity::Index,
    [identity::Identity, Homma],
    "identity index"
);
records!(
    identity::Lease,
    [identity::Identity, Homma],
    "identity lease"
);
records!(
    identity::Take, [identity::Lease, identity::Identity, Homma], "identity lease take",
    value identity::Session, value identity::Job, value identity::Replaces,
    value identity::Minutes, word identity::Handle
);
records!(
    identity::Renew, [identity::Lease, identity::Identity, Homma], "identity lease renew",
    value identity::Session, value identity::Minutes, word identity::Handle
);
records!(
    identity::Release, [identity::Lease, identity::Identity, Homma], "identity lease release",
    value identity::Session, word identity::Handle
);
records!(
    identity::Show, [identity::Lease, identity::Identity, Homma], "identity lease show",
    word identity::Handle
);

records!(tools::Tools, [Homma], "tools");
records!(tools::List, [tools::Tools, Homma], "tools list");
records!(tools::Check, [tools::Tools, Homma], "tools check");
records!(tools::Rows, [tools::Tools, Homma], "tools rows", choice tools::Format);
records!(
    tools::Uncovered, [tools::Tools, Homma], "tools uncovered", value shared::Principles,
    value shared::PrinciplePrefix, value shared::PrincipleTitle, value shared::Modes,
    value shared::ModePrefix, value shared::ModeBodyMax, switch shared::NoEffort
);
records!(
    tools::Run, [tools::Tools, Homma], "tools run", word tools::ToolName, handed tools::Words
);

records!(
    what::What, [Homma], "what", value what::Brief, value what::Limit, choices what::OfKind,
    switch what::NoMock, words what::Words
);

#[cfg(feature = "search")]
impl Runs<search::Search, set![Homma]> for Recorder {
    fn run<'a>(&mut self, args: Bound<'a, search::Search, set![Homma]>) -> Seen {
        Seen {
            ran:     "search",
            globals: Globals::from_held(
                args.above::<Config, _>(),
                args.above::<Dir, _>(),
                args.above::<Output, _>(),
                args.above::<Verbose, _>(),
            ),
            held:    Vec::new(),
            target:  None,
            search:  Some(search_args!(args)),
        }
    }
}

records!(ask::Ask, [Homma], "ask", words ask::Question);
records!(
    summarise::Summarise, [Homma], "summarise", value summarise::Brief, word summarise::File
);
records!(help::Help, [Homma], "help", handed help::Words);
