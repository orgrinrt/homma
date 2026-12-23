//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the recorder keeps of every command but the root, `release` and `search`.

use super::*;

records!(status::Status, [Homma], "status", switch status::Full, choices status::Only);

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

records!(start::Start, [Homma], "start", value start::StartRole, handed shared::ToolVerb);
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
    switch milestone::Conflicts, word milestone::RepoName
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
    answers::Take, [answers::Answers, Homma], "answers take", value answers::Documents,
    value answers::Channel, value answers::From, value answers::Into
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

records!(
    ask::Ask, [Homma], "ask", many ask::Of, many ask::Kept, words ask::Question
);
records!(
    read::Read, [Homma], "read", choice read::Lines, switch read::Summary, switch read::Whole,
    word read::File
);
records!(
    fetch::Fetch, [Homma], "fetch", switch fetch::Again, word fetch::Url, words fetch::Words
);
records!(more::More, [Homma], "more", switch more::All, word more::Kept);
records!(save::Save, [Homma], "save", value save::Message, words save::Paths);
records!(
    replace::Replace, [Homma], "replace", value replace::FromText, value replace::ToText,
    value replace::Write, words replace::Paths
);
records!(
    sample::Sample, [Homma], "sample", value sample::Lines, value sample::Choices
);
records!(
    summarise::Summarise, [Homma], "summarise", value summarise::Brief, word summarise::File
);
records!(
    oneshot::Oneshot, [Homma], "oneshot", value oneshot::Model, value oneshot::SystemPrompt
);
records!(
    diff::Diff, [Homma], "diff", value diff::Range, value diff::Commit, many diff::Hunk,
    switch diff::Whole, switch diff::Abstract, words diff::Paths
);
records!(
    wait::Wait, [Homma], "wait", value wait::Lock, value wait::Pid, value wait::File,
    switch wait::Gone, value wait::Limit
);
records!(help::Help, [Homma], "help", handed help::Words);
