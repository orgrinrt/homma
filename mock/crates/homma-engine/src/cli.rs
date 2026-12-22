//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `clap` argument shape for the `homma` CLI.
//!
//! Defined in one place so command bodies under [`crate::cmd`] receive
//! structured `Args` values instead of re-parsing `std::env::args`. The
//! global options (`--config`, `--output`, `-v / -vv / -vvv`) sit on the
//! root [`Cli`] and apply to every subcommand.

use std::ffi::OsString;
use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};

/// The engine's version: the revision its build was handed as
/// `RENKI_REVISION`, which renki sets from what the install names, or the
/// crate's version where the build named none. Read when the crate compiles,
/// and rustc records the variable as an input, so a new value rebuilds it.
pub const VERSION: &str = version_of(option_env!("RENKI_REVISION"));

/// `revision` where it is named and not empty, else the crate's version.
pub const fn version_of(revision: Option<&'static str>) -> &'static str {
    match revision {
        Some(r) if !r.is_empty() => r,
        _ => env!("CARGO_PKG_VERSION"),
    }
}

pub mod agent;
pub mod agents;
pub mod answers;
pub mod archive;
pub mod ask;
pub mod bounds;
pub mod capture;
pub mod docs;
pub mod engine;
pub mod forge;
pub mod help;
pub mod hook;
pub mod identity;
#[cfg(test)]
#[path = "cli/tests.rs"]
mod line_tests;
pub mod local;
pub mod migrate;
pub mod milestone;
pub mod org;
pub mod release;
pub mod repo;
mod root;
pub mod rules;
pub mod search;
pub mod seat;
pub mod shared;
pub mod skills;
pub mod start;
pub mod status;
pub mod summarise;
pub mod surface;
pub mod tools;
pub mod values;
pub mod verify;
pub mod what;

pub use root::{Config, Dir, Homma, Output, ToolWords, Verbose, Version, commands, groups};

/// A handler that records what a line ran, for the tests that read one.
#[cfg(test)]
pub(crate) mod recording;

/// `homma`: workspace management CLI for multi-repo Rust workspaces.
#[derive(Debug, Parser)]
#[command(name = "homma", version = VERSION, about, long_about = None)]
pub struct Cli {
    /// Path to `homma.toml`. Wins over `--dir` when both are given.
    ///
    /// When the file does not exist or fails to parse, commands that read
    /// config (everything except `--help` / `--version`) exit non-zero with
    /// an explanatory diagnostic on stderr.
    #[arg(long, short = 'c', global = true)]
    pub config: Option<PathBuf>,

    /// The workspace root, which is the directory `homma.toml` sits in.
    ///
    /// The launcher always passes this, resolved absolutely, so which
    /// directory the command was typed in never changes which clone it reads.
    /// The start verbs write and judge the tree they run in, the innermost
    /// one git resolves from the directory the variable `[start]
    /// project_variable` names where it is set, else from this directory, and
    /// from the working directory where this is not given, and keep their
    /// records in that tree's own git directory; this names the clone whose
    /// rows and steps they use. Typed by hand it does the same thing for the
    /// same reason.
    #[arg(long, global = true)]
    pub dir: Option<PathBuf>,

    /// Output format. Human is the default; JSON emits one document per
    /// command to stdout for machine consumption.
    #[arg(long, value_enum, global = true, default_value_t = OutputFormat::Human)]
    pub output: OutputFormat,

    /// Verbosity. `-v` = info, `-vv` = debug, `-vvv` = trace. Without any
    /// `-v` flag the default is the `warn` level.
    ///
    /// The `RUST_LOG` env var overrides this when set; use it for finer
    /// per-module filters (e.g. `RUST_LOG=homma=trace,gix=info`).
    #[arg(short = 'v', long = "verbose", global = true, action = clap::ArgAction::Count)]
    pub verbosity: u8,

    #[command(subcommand)]
    pub command: Command,
}

/// Output format for command results.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
#[clap(rename_all = "lowercase")]
pub enum OutputFormat {
    /// Plain text, designed for terminal readers.
    Human,
    /// One JSON document per command, suitable for piping into `jq`.
    Json,
}

/// Top-level subcommands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// What state the workspace is in.
    ///
    /// Covers every population homma can report offline: the manifest and its
    /// forges, the agent surfaces including whether each repo's git hooks are
    /// wired, the shared tool configs, and the working tree. By default it
    /// shows only what is not in the state it should be in, because that is
    /// what the question is usually asking.
    ///
    /// The narrower verbs stay the place to see one population entirely,
    /// healthy entries included.
    Status {
        /// Print every population whole rather than only what is wrong.
        ///
        /// Human output only. The JSON document always carries every
        /// population in full, because a machine reading one with the healthy
        /// members dropped would be reading a lie about the population.
        #[arg(long)]
        full: bool,
    },

    /// The registry: who exists, and standing them up.
    ///
    /// Reads the identities from the workspace configuration. Standing one up
    /// creates its directories, links its memory where the agent harness looks
    /// for it, and generates the definitions it and its twin run under.
    Org {
        #[command(subcommand)]
        op: OrgOp,
    },

    /// Sanity-check `homma.toml`: parses, declares the forges its repos name,
    /// and resolves each forge's `token_env`. Exits non-zero with a per-finding
    /// diagnostic list when checks fail.
    Verify {
        /// Also ask each forge whether the repo exists under the owner and name
        /// the manifest gives it.
        ///
        /// Off by default because it is one network round-trip per repo and
        /// the rest of the command is offline. It is the only check that
        /// catches a wrong `owner`, which is otherwise invisible until a forge
        /// operation 404s.
        #[arg(long)]
        forge: bool,
    },

    /// Per-repo operations over the local working tree.
    Repo {
        #[command(subcommand)]
        op: RepoOp,
    },

    /// Forge operations: read repo metadata, check existence.
    Forge {
        #[command(subcommand)]
        op: ForgeOp,
    },

    /// Workspace-level mockspace agent-template orchestration.
    ///
    /// Each member repo that has adopted mockspace renders its own
    /// `.claude/` and `.github/` via `cargo mock`, from the builtin rules and
    /// whatever `agent/` templates it adds. `homma agent` walks the
    /// workspace and either discovers per-repo state (`status`) or
    /// drives the regen in each (`regen`).
    Agent {
        #[command(subcommand)]
        op: AgentOp,
    },

    /// Workspace-level documentation discovery.
    ///
    /// Reports which documentation surfaces (`README.md`, `docs/`, design
    /// templates, `CHANGELOG.md`) each member repo currently has. Aggregating
    /// and rendering them is not built.
    Docs {
        #[command(subcommand)]
        op: DocsOp,
    },

    /// `homma.local.toml`: what this clone of the workspace is for.
    ///
    /// Beside the manifest and never committed. `[instance]` is homma's,
    /// `[tools.<name>]` belongs to the workspace's own tools.
    Local {
        #[command(subcommand)]
        op: LocalOp,
    },

    /// The workspace's own rule corpus: what governs a subject, and the cards.
    ///
    /// Rules are injected into every session the workspace runs, sub-agents
    /// included, so their size is paid before any work starts. Each is authored
    /// under `.shared/rules/` as one template: the meta as frontmatter, then the
    /// card, then a marker, then the elaboration. The card a session loads is
    /// that prefix, generated.
    Rules {
        #[command(subcommand)]
        op: RulesOp,
    },

    /// The workspace's skills: what is authored, and the tree a session finds.
    ///
    /// A skill's body is fetched on demand and costs a session nothing until it
    /// is. Its description is different: the listing carries every one of them
    /// on every session, so that is the field with a budget on it. Authored
    /// under `.shared/skills/`, generated into `.claude/skills/`.
    Skills {
        #[command(subcommand)]
        op: SkillsOp,
    },

    /// The personas a session can dispatch: what is authored, and generating
    /// them.
    ///
    /// One persona is one file, authored as `.shared/agents/<name>.md.tmpl` and
    /// generated into `.claude/agents/<name>.md`. The name it declares is its
    /// filename, or it is refused.
    Agents {
        #[command(subcommand)]
        op: AgentsOp,
    },

    /// The seat a session runs on: binding it at a start, checking that every
    /// seat's classes sum with no clash left open, and which classes the bound
    /// seat may dispatch.
    Seat {
        #[command(subcommand)]
        op: SeatOp,
    },

    /// What runs when a session begins: reads the host's payload on the
    /// input, binds the session to its seat where the source binds, writes and
    /// checks the surface of the seat, and hands each reported miss on once.
    /// Every refusal is written into the start record before the exit.
    Start {
        /// The role to bind, over the variable and the key, as `seat bind` takes
        /// it. A name no role row answers refuses the bind naming the roles
        /// there are.
        #[arg(long)]
        role: Option<String>,

        #[command(subcommand)]
        op: Option<StartOp>,
    },

    /// The surface of a seat: the host's settings and variables a seat is
    /// given, each a row, and the guarded keys no row may write.
    Surface {
        /// How the lines are printed: as text, or as JSON serialised from the
        /// same lines and nothing else.
        #[arg(long, value_enum, global = true, default_value_t = LineFormat::Text)]
        format: LineFormat,
        #[command(subcommand)]
        op:     SurfaceOp,
    },

    /// The release: a gate run on the pushing machine, its record and commit
    /// status, and the merge, tag, changelog, forge release and registry
    /// publish that carry the working trunk onto the release line.
    Release {
        #[command(subcommand)]
        op: ReleaseOp,
    },

    /// The milestone: where the current one began, and what the range since
    /// holds: its review partitions, the stand-ins it added and the branches
    /// the trunk does not yet contain.
    Milestone {
        #[command(subcommand)]
        op: MilestoneOp,
    },

    /// The engine a repository's manifest pins: moving its exact pin to a release.
    ///
    /// The launcher answers every call whose first word is `pin` itself, before an engine runs,
    /// so the verb that moves the pin is `homma engine pin`.
    Engine {
        #[command(subcommand)]
        op: EngineOp,
    },

    /// The git hooks: one entrypoint per event in the repository's own hooks
    /// directory, or an entry registered with git-shook where that owns the
    /// hooks path, running the entries `[hooks]` in `homma.toml` and in the
    /// overlay files its `layers` key names, the release gate on `pre-push`
    /// among them whether or not the table is written.
    Hook {
        #[command(subcommand)]
        op: HookOp,
    },

    /// Migrate a repo from one configured forge to another.
    ///
    /// Reads source metadata, creates the destination repo (with description,
    /// visibility, and default branch replicated), mirror-clones the source,
    /// and pushes the mirror to the destination. Does not archive or delete
    /// the source; that is a deliberate second step via `homma archive`.
    ///
    /// The source forge is the one detected from the clone's origin remote unless `--source`
    /// overrides it. The source owner and repo name come from
    /// the detected owner and the repo's directory name respectively unless overridden.
    Migrate {
        /// The repository's directory name under the workspace root.
        repo:     String,
        /// Target forge profile name from `homma.toml`.
        #[arg(long)]
        to:       String,
        /// Destination owner. Defaults to the owner detected from the clone's origin.
        #[arg(long)]
        to_owner: Option<String>,
        /// Destination owner is an organisation (not a user account). Drives
        /// the create-repo endpoint dispatch on Forgejo / Gitea; GitHub
        /// ignores this (the token's user is implied for `POST /user/repos`).
        #[arg(long)]
        to_org:   bool,
        /// Source forge override. Defaults to the forge detected from the clone's origin.
        #[arg(long)]
        source:   Option<String>,
        /// Plan only; do not create the destination or push. Emits the
        /// migration plan and exits 0.
        #[arg(long)]
        dry_run:  bool,
    },

    /// Archive a repo on its source forge after a successful migration.
    ///
    /// Issues the forge's archive API (read-only flag). Does not delete; the
    /// source repo stays visible as a frozen artefact. Run only after the
    /// destination is verified.
    Archive {
        /// Repo name from `homma.toml`.
        repo:  String,
        /// Forge profile name. Defaults to the forge detected from the clone's origin.
        #[arg(long)]
        from:  Option<String>,
        /// Owner override. Defaults to the owner detected from the clone's origin.
        #[arg(long)]
        owner: Option<String>,
    },

    /// Copy what the person said to an agent session into the capture store.
    ///
    /// Reads the session's transcript and writes every message they typed, and
    /// every question put to them with its options and their answer, as one
    /// capture file. Only what came after the last capture from that session is
    /// taken, bar a message the harness wrote twice across a compaction that cut
    /// the transcript, whose second copy is taken again. A run with nothing new
    /// writes nothing. The file is written and left for the caller to commit.
    Capture {
        /// The capture's title, which also names its file.
        #[arg(long)]
        title:    String,
        /// A session id, or a transcript's path. Defaults to the session the
        /// command runs inside, named by the variable `[start] session_variable`
        /// names, and outside one to the newest transcript the agent harness keeps for this workspace.
        #[arg(long)]
        session:  Option<String>,
        /// Take nothing stamped at or before this instant (RFC 3339), for the
        /// first run on a session. The store's own watermark is a line in the
        /// transcript and applies as well; a message typed during a turn is
        /// stamped earlier than lines written before it, so a later run passing
        /// this loses those.
        #[arg(long)]
        since:    Option<jiff::Timestamp>,
        /// A path or repository the capture bears on, beyond those its words
        /// mention. Repeatable.
        #[arg(long = "bears-on")]
        bears_on: Vec<String>,
        /// The store to write into for this run. Defaults to `captures` under
        /// `[paths]` in the manifest, `.data/op-responses/` when it is absent.
        #[arg(long)]
        into:     Option<PathBuf>,
    },
    /// Take the answers and notes left on a page or a channel.
    ///
    /// `take` writes what is new as one capture in the capture store and attaches each answer to the
    /// row it answers, and prints nothing when nothing was new. `delegate` is what a workspace's
    /// mockspace hook runs, and `hook` places or removes that hook.
    Answers {
        #[command(subcommand)]
        op: AnswersOp,
    },
    /// The identities a session can be launched as: generating their agent
    /// definitions, and starting a session as one.
    ///
    /// An identity is a character file in the hands directory, whose
    /// frontmatter names it (`name`, `role`, `memories`) and whose body is
    /// composed into the agent definition as written.
    Identity {
        #[command(subcommand)]
        op: IdentityOp,
    },
    /// The content repository's own tools.
    ///
    /// Each is a directory `tools/<name>/` with a `tool.toml`. `homma tools`
    /// lists them with their verbs and says which descriptors are broken; a tool
    /// with `promote = true` is also reached as `homma <name> <verb>`.
    Tools {
        #[command(subcommand)]
        op: Option<ToolsOp>,
    },
    /// Which tool, script, verb, skill or rule does a thing, found by words.
    ///
    /// Say what you want to do in your own words: `homma what land a branch`. The answer is the things
    /// that do it, each with the exact command and the words that matched, and what sits beside them.
    /// Names, tags and summaries are matched by stem, synonym, prefix and misspelling. A footer counts
    /// what could not be searched for want of a descriptor. Exits non-zero when nothing matches.
    ///
    /// With `--brief <file>` it takes the text of a unit of work in place of the words, `-` for stdin,
    /// and answers with the rules, skills and tools that bear on it, each with its lines that apply
    /// quoted from its source, through the summarising pass where `[summary]` is on.
    What {
        /// What you want to do, in your own words.
        #[arg(required_unless_present = "brief", conflicts_with = "brief", num_args = 1..)]
        words:   Vec<String>,
        /// The text of a unit of work to brief, or `-` for stdin, in place of the words.
        #[arg(long, value_name = "FILE")]
        brief:   Option<std::path::PathBuf>,
        /// How many answers to give: five for words, twelve candidates for a brief.
        #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
        limit:   Option<u32>,
        /// Only things of this kind. Repeatable.
        #[arg(long = "kind", value_enum)]
        kinds:   Vec<crate::cmd::what::doc::Kind>,
        /// Leave out the mockspace commands, the one source that starts a process.
        #[arg(long)]
        no_mock: bool,
    },
    /// One question across every index the workspace holds, each hit naming its index.
    ///
    /// The content repository's corpora, and the members' own indexes where `members = true` under
    /// `[search]` in the manifest. Each index is opened read only and asked by its own ranking, and
    /// the answers are fused by rank. A line per index follows the hits: what it holds, its model,
    /// when it was last written, or why it could not be asked. Exits non-zero when no index answered.
    ///
    /// The index crate's filters narrow it, each a flag of its field's name, or a preset names a
    /// set of them: a table under `[search.presets]` in the manifest, or one homma ships. A flag
    /// beside a preset replaces the preset's field of its name, or adds it. With no words it lists
    /// what the filters keep, the last to change first, through the summarising pass where
    /// `[summary]` is on. A search that asks no words, no preset and no filter is refused.
    #[cfg(feature = "search")]
    Search {
        /// The question, in words; optional with a preset or a filter, which then lists.
        words:     Vec<String>,
        /// Take the preset of this name: the manifest's `[search.presets.<name>]`, or a shipped one.
        #[arg(long, value_name = "NAME")]
        preset:    Option<String>,
        /// Only paths opening with this prefix. Repeatable: any of them.
        #[arg(long, value_name = "PREFIX")]
        under:     Vec<String>,
        /// Only documents of this class. Repeatable, or a comma list: any of them.
        #[arg(long, value_name = "CLASS", value_delimiter = ',')]
        class:     Vec<String>,
        /// Only what changed on or after the day: `YYYY-MM-DD`, or `<n>d` for n days before today.
        #[arg(long, value_name = "DAY")]
        since:     Option<String>,
        /// Only what changed on or before the day, written as for `--since`.
        #[arg(long, value_name = "DAY")]
        until:     Option<String>,
        /// Only the speakers' own words; `--spoken=false` takes it off a preset.
        #[arg(long, num_args = 0..=1, require_equals = true, default_missing_value = "true")]
        spoken:    Option<String>,
        /// The words matched as one phrase; `--phrase=false` takes it off a preset.
        #[arg(long, num_args = 0..=1, require_equals = true, default_missing_value = "true")]
        phrase:    Option<String>,
        /// The last to change first; `--newest=false` takes it off a preset.
        #[arg(long, num_args = 0..=1, require_equals = true, default_missing_value = "true")]
        newest:    Option<String>,
        /// Ask only the index of this name. Repeatable. Replaces a preset's `in`.
        #[arg(long = "in")]
        only:      Vec<String>,
        /// Ask the members' own indexes as well, whatever `members` under `[search]` says.
        #[arg(long)]
        members:   bool,
        /// How many hits to give: ten for a question, `listing_limit` under `[search]` for a
        /// listing, where not given.
        #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
        limit:     Option<u32>,
        /// Print a summary of the hits in their place, made by the pass `[summary]` turns on.
        #[arg(long)]
        summarise: bool,
    },
    /// A question answered over a command's output, with none of the output.
    ///
    /// Reads the output piped to it on stdin, `<command> | homma ask <question>`, and prints a short
    /// summary framed by the question and the answer, every line naming its place. It runs no
    /// command of its own. Unchanged chunks of output, and an unchanged question over unchanged
    /// output, are not read again. Needs `enabled = true` under `[summary]`; without it, or with a
    /// call failing, it prints why and exits 1.
    Ask {
        /// The question, in words.
        #[arg(required = true, num_args = 1..)]
        question: Vec<String>,
    },
    /// A large text read by one isolated call of a small model, and its summary.
    ///
    /// Reads the file, or stdin, and prints a summary whose every line names the place it
    /// summarises. Off unless `enabled = true` under `[summary]` in the manifest; off, or with the
    /// call failing, the text is printed whole and the reason goes to stderr.
    Summarise {
        /// What the summary is for, in a line: what the reader wants out of the text.
        #[arg(long)]
        brief: String,
        /// The text to read; stdin where none is named.
        file:  Option<std::path::PathBuf>,
    },
    /// A promoted tool of the content repository, `homma <tool> <verb> ...`.
    #[command(external_subcommand)]
    External(Vec<OsString>),
}

/// `tools` subcommands.
#[derive(Debug, Subcommand)]
pub enum ToolsOp {
    /// Every tool, its verbs, and the descriptors that cannot be used.
    List {},
    /// Print the descriptors that cannot be used, and exit non-zero while there are any.
    Check {},
    /// The tool rows of the content repository: id, verb, reach, command, what each stands in for and
    /// the lines a seat is given for it. `--format json` prints the same as a list of objects.
    Rows {
        /// How the rows are printed: as a table, or as JSON.
        #[arg(long, value_enum, default_value_t = LineFormat::Text)]
        format: LineFormat,
    },
    /// Every command a rule names that no tool row and no line of any seat covers: one line a
    /// command, the rule's name and the command; then a `homma` command of a rule, a principle, a
    /// skill or a mode that a seat which loads it is not offered. Non-zero while there is any. The
    /// principles and the modes are read by the options `rules load` takes for them.
    Uncovered {
        #[command(flatten)]
        principles: PrinciplesArgs,

        #[command(flatten)]
        modes: ModesArgs,
    },
    /// Run a tool by name, promoted or not, and whatever built-in holds the name.
    Run {
        /// The tool.
        name:  String,
        /// Its verb and the words it is given.
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        words: Vec<OsString>,
    },
}

/// `repo` subcommands.
#[derive(Debug, Subcommand)]
pub enum RepoOp {
    /// Show working-tree status (branch, dirty/clean, ahead/behind) for
    /// the named repo.
    Status {
        /// Repo name from `homma.toml`.
        repo: String,
    },

    /// The shared tool configs a repo is meant to have.
    Config {
        #[command(subcommand)]
        op: ConfigOp,
    },
}

/// `repo config` subcommands.
///
/// Two verbs rather than one because the commit path needs a check that
/// cannot write. Placing a config turns a check on, and a check that was not
/// running has not been passing, so the consequences land wherever that tool
/// looks. That is somebody's to face deliberately rather than something a gate
/// does to them mid-commit.
#[derive(Debug, Subcommand)]
pub enum ConfigOp {
    /// Compare a repo against the shared configs and report. Writes nothing.
    ///
    /// Exits non-zero when a repo is missing a config that is required of it,
    /// which is what the commit path reads.
    Check {
        /// Single repo from `homma.toml`. Default: all.
        #[arg(long)]
        repo: Option<String>,
    },

    /// Place the shared configs a repo is missing.
    Init {
        /// Single repo from `homma.toml`. Default: all.
        #[arg(long)]
        repo: Option<String>,
    },
}

/// `agent` subcommands.
#[derive(Debug, Subcommand)]
pub enum AgentOp {
    /// Discover per-repo mockspace agent-template state.
    ///
    /// For each member repo (or one when `--repo` is set), reports whether
    /// it carries a `mockspace.toml`, which is what adopting mockspace is,
    /// and for one that does, whether its mock directory, `.claude/`,
    /// `.github/instructions/` and the git hooks wiring are present.
    Status {
        /// Single repo from `homma.toml`. Default: all.
        #[arg(long)]
        repo: Option<String>,
    },
    /// Run the nudges under `[agent.nudges]` on one host event.
    ///
    /// Reads the payload the host hands a hook on stdin and prints nothing
    /// where no row applies, the host's deny where a row stops the call, and
    /// added context where a reminder is due. The wrapper the regen writes for
    /// each event the rows name is what calls it.
    Nudge {
        /// The host event, as the host names it.
        event: String,
    },
    /// Regenerate per-repo agent surfaces and aggregate them at the
    /// workspace level.
    ///
    /// Four stages:
    /// 1. Run `cargo mock` in each member repo with a `mockspace.toml`,
    ///    regenerating `.claude/rules/*.md` and `.claude/hooks/*.sh` from the
    ///    builtin rules and whatever `agent/` templates the repo adds under
    ///    its mock directory.
    /// 2. Compare each repo's shared tool configs against the shared copies
    ///    and place what is missing.
    /// 3. Aggregate per-repo rules and hooks into the workspace
    ///    `.claude/`, with each repo's rules and hooks scoped to only
    ///    activate when work touches that repo's tree.
    ///
    /// 4. Render the workspace's own rules, skills and personas through the
    ///    command `agent_surfaces` under `[paths]` names, run as
    ///    `<command> regen`; skipped, and said so, where it is unset.
    ///
    /// Repos without a `mockspace.toml` skip the first stage, not fail it.
    /// Each `--skip-*` flag leaves the other stages running.
    /// `--skip-aggregate` also skips what follows the loop beside it:
    /// writing the commit gate, the declared hooks and the merge of the
    /// local settings.
    Regen {
        /// Single repo from `homma.toml`. Default: all repos.
        #[arg(long)]
        repo:              Option<String>,
        /// Keep going after a per-repo regen failure.
        #[arg(long)]
        continue_on_error: bool,
        /// Skip the per-repo `cargo mock` step; the shared tool configs
        /// and the workspace aggregation still run, against the
        /// already-rendered per-repo `.claude/`.
        #[arg(long)]
        skip_cargo_mock:   bool,
        /// Skip comparing each repo against the shared tool configs.
        #[arg(long)]
        skip_configs:      bool,
        /// Skip the workspace aggregation step, and with it the commit
        /// gate, the declared hooks and the settings merge; per-repo
        /// `cargo mock` and the shared tool configs still run.
        #[arg(long)]
        skip_aggregate:    bool,
        /// Skip rendering the workspace's own rules, skills and personas
        /// through the command `agent_surfaces` under `[paths]` names. That
        /// command passes it when it runs the regen for the hook wrappers.
        #[arg(long)]
        skip_surfaces:     bool,
        /// Sweep homma's registrations out of the clone's tracked shared
        /// settings file, the one run of the regen that changes it. Without
        /// the flag the file is read and left as it is, and each registration
        /// of the regen's own found in it is named in one line.
        #[arg(long)]
        sweep_shared:      bool,
    },
}

/// `docs` subcommands.
#[derive(Debug, Subcommand)]
pub enum DocsOp {
    /// Discover per-repo doc surfaces.
    ///
    /// Reports which of `README.md`, `docs/`, `mock/DESIGN.md.tmpl`,
    /// `mock/PRINCIPLES.md.tmpl`, `mock/WORKFLOW.md.tmpl`, and
    /// `CHANGELOG.md` each member repo currently ships.
    Status {
        /// Single repo from `homma.toml`. Default: all.
        #[arg(long)]
        repo: Option<String>,
    },
}

/// `local` subcommands.
#[derive(Debug, Subcommand)]
pub enum LocalOp {
    /// Write the file with every key in it, and ignore it in `.gitignore`.
    ///
    /// Refuses to overwrite one that exists.
    Init {
        /// The body of work this clone is for.
        #[arg(long)]
        work: String,
    },
    /// Print the file. Exit 1 where there is none.
    ///
    /// As written by default. With `--effective`, the document in force, the
    /// file merged over the stored config of its project; `--output json` is
    /// always that one.
    Show {
        /// Print the merged document rather than the file's own text.
        #[arg(long)]
        effective: bool,
    },
    /// The stored configs by name, and which one is installed. Exit 1 where
    /// there is no store.
    ///
    /// The store is `.shared/local/` under the workspace root. A name is
    /// installed where the file's `instance.project` is that name, or its
    /// `instance.work` is, for a full copy.
    List,
    /// Make this clone inherit a stored config.
    ///
    /// Writes a `homma.local.toml` of one line naming the project, which is
    /// read over the stored config with no copy and no link. A file already
    /// naming it is left alone. A full copy of the same work is migrated: what
    /// equals the store is dropped and the rest stays as overrides and
    /// additions. A file for another work, or a link, is refused unless
    /// `--replace` is given, which moves the old file aside to
    /// `homma.local.toml.replaced`.
    Install {
        /// The stored name, which is the work it is for.
        name:    String,
        /// Move a file for another work, or a link, aside and install over it.
        #[arg(long)]
        replace: bool,
    },
    /// Write one string at `instance.<key>`, `tools.<name>.<key>` or `session.role`.
    ///
    /// Keeps every comment, and refuses a value that would leave the file
    /// unable to load.
    Set {
        /// `instance.<key>`, `tools.<name>.<key>` or `session.role`.
        key:   String,
        /// The string to write.
        value: String,
    },
}

/// `rules` subcommands.
#[derive(Debug, Subcommand)]
pub enum RulesOp {
    /// Which rules govern a subject.
    ///
    /// For a caller who does not know the filename and would not think to look
    /// for it: ask the subject, get the governing set. Matches the topics a
    /// rule declares, not its body, which is what `find` is for.
    ///
    /// `homma rules about "writing, readme, public"`
    About {
        /// Subjects, separated by commas or spaces.
        query: String,
    },

    /// Generate the cards a session loads, from the authored templates.
    ///
    /// Writes `.claude/rules/<name>.md` per rule the session loads, and removes
    /// a card an earlier run wrote for a rule this session does not load. The
    /// role is the one the binding record names; a session no start bound
    /// takes every role.
    Render {
        #[command(flatten)]
        session: SessionArgs,

        #[command(flatten)]
        principles: PrinciplesArgs,
    },

    /// What a session loads, of every corpus, with sizes.
    ///
    /// One row a kind, the cards, the principles, the skills and the modes,
    /// each item with its bytes. With `--all`, the count and bytes of each kind
    /// for each role row and a session of no role, at each place, instead. The
    /// skills are read where `skills render` reads them, and the modes by the
    /// options it takes.
    Load {
        #[command(flatten)]
        session: SessionArgs,

        #[command(flatten)]
        principles: PrinciplesArgs,

        #[command(flatten)]
        modes: ModesArgs,

        /// Every role row and a session of no role, at each place, one line
        /// each.
        #[arg(long, conflicts_with_all = ["role", "place"])]
        all: bool,
    },
}

/// The session a set of cards is chosen for, where the binding is not to say.
#[derive(Debug, Args)]
pub struct SessionArgs {
    /// A role row's id, over the role the binding record names, for this
    /// command.
    #[arg(long)]
    pub role: Option<homma_api::session::RoleName>,

    /// Where the session runs, `cloud` or `local`. Without it the variable
    /// `[session] cloud_var` names being `1` says cloud, and anything else local.
    #[arg(long)]
    pub place: Option<homma_api::session::Place>,
}

/// Where the principles are and how their cards are named, all three or none.
#[derive(Debug, Args)]
pub struct PrinciplesArgs {
    /// The directory the principles are authored in.
    #[arg(long, requires_all = ["principle_prefix", "principle_title"])]
    pub principles: Option<std::path::PathBuf>,

    /// What a principle's card is named: this, then the principle's name.
    #[arg(long, requires = "principles")]
    pub principle_prefix: Option<String>,

    /// What a principle's first heading opens with, before its name.
    #[arg(long, requires = "principles")]
    pub principle_title: Option<String>,
}

/// Where the modes are and how their skills are named and bounded, all three or none.
#[derive(Debug, Args)]
pub struct ModesArgs {
    /// The directory the modes are authored in.
    #[arg(long, requires_all = ["mode_prefix", "mode_body_max"])]
    pub modes: Option<std::path::PathBuf>,

    /// What a mode's skill is named: this, then the mode's type.
    #[arg(long, requires = "modes")]
    pub mode_prefix: Option<String>,

    /// The most characters a mode's body may hold.
    #[arg(long, requires = "modes")]
    pub mode_body_max: Option<usize>,

    /// Take every `effort` key out and leave no mode skill.
    #[arg(long)]
    pub no_effort: bool,
}

/// `skills` subcommands.
#[derive(Debug, Subcommand)]
pub enum SkillsOp {
    /// Every skill, and the sentence saying when to reach for it.
    List {},

    /// Generate the tree a session finds, from the authored templates.
    ///
    /// A `.md.tmpl` is rendered and loses that suffix; everything else is
    /// copied with its mode, since a skill's scripts are not prose. Each
    /// skill's generated directory is rewritten whole, so editing one by hand
    /// loses the edit on the next run.
    ///
    /// The modes the caller names are written as skills. Each skill keeps
    /// its `effort` key as written, unless `--no-effort` says a change of
    /// effort would not keep the cache: then every effort key is taken out and
    /// no mode skill is left.
    ///
    /// Only the skills and modes the session loads are written, by the role the
    /// binding record names or `--role` and by the place the cloud variable
    /// says or `--place`; one an earlier run wrote that the session now
    /// excludes is taken away.
    Render {
        #[command(flatten)]
        session: SessionArgs,

        #[command(flatten)]
        modes: ModesArgs,
    },
}

/// `start` subcommands. With none, a start is run, its payload on the input.
#[derive(Debug, Subcommand)]
pub enum StartOp {
    /// Print the order a seat's start runs where every step passes, one step a
    /// line by its id, and write nothing. With no name, the bound seat's.
    Plan {
        /// A seat or a role, by id.
        name: Option<String>,
    },

    /// Block until the steps of the start end or wait on a prompt, and print
    /// how they ended: exit 0 where every step passed, 1 where a step failed,
    /// 2 where the start stopped or its bind was refused, 3 where steps wait
    /// on a prompt.
    Wait {},

    /// Print the start record.
    Show {},

    /// Whether the session's calls are held until its start has passed,
    /// answered from the start record alone: nothing and exit 0 where they
    /// pass, one line and exit 2 where they are held.
    Held {},

    /// The one check of a seat a session's agent runs inside a turn: the
    /// session's id against the record's, whether the calls are held, the
    /// steps of the record, the surface check in this environment, the agents
    /// directory and the check rows run again under the clone's run lock. One
    /// line a fault, printed and written beside the record: exit 0 where it
    /// names nothing, 1 where it names anything, 2 where the tree has no start
    /// record. With `--plant`, a drift and a missing key of each miss rule
    /// are planted in its own memory over the live rows, and each must be
    /// named by the check.
    Rehearse {
        /// Plant a fault of each rule over the live rows, in memory only.
        #[arg(long)]
        plant: bool,
    },

    /// The host's prompt event, its payload on the input. Reads the prompt for
    /// the role of a session with no binding and for the fields the bound
    /// seat asks for, and accepts it where it binds the session or finds it
    /// bound and carries every field. A refused prompt exits 2 with one line
    /// and leaves the next to be read the same way; after an accepted one it
    /// prints nothing and exits 0 at once.
    Prompt {
        /// Read the prompt as the text on the input itself, where the host
        /// runs no event for it.
        #[arg(long)]
        text: bool,

        /// The role to bind a session no start bound, over the variable and
        /// the key, as `seat bind` takes it; the prompt is read for a role only
        /// where this, the variable and the key name none.
        #[arg(long)]
        role: Option<String>,
    },

    /// Print a field the accepted prompt carried, and exit 1 where it carried
    /// none by that name.
    Field {
        /// The name of the field.
        name: String,
    },

    /// Run the steps the tree's record holds pending, one at a time, each
    /// taken from the record before it runs. Called by a start in a process of
    /// its own.
    #[command(hide = true)]
    Run {
        /// The open descriptor of the tree's queue lock a start hands on,
        /// held until this process holds the tree's run lock.
        #[arg(long)]
        queue: Option<i32>,
    },

    /// Take away the paths of one removal of the bound seat, reading its row from the binding
    /// record and the tree from the variable the process of the steps hands every child. Run by
    /// the process of the steps as a child of its own, under the removal's limit.
    #[command(hide = true)]
    Removal {
        /// The removal row's id.
        id: String,
    },

    /// List the entries found directly in each root a removal may reach that no removal and no
    /// keep of the bound seat names, into the record of the tree the process of the steps hands
    /// every child. Run by the process of the steps as a child of its own, under `[start]
    /// found_seconds`.
    #[command(hide = true)]
    Found,
}

/// `seat` subcommands.
#[derive(Debug, Subcommand)]
pub enum SeatOp {
    /// Bind the session to the seat its role gives, and write the binding
    /// record under the clone's common git directory.
    ///
    /// The role is `[session] role`, read through the manifest's layers, the
    /// variable `[session] role_var` names over it where that is set, and
    /// `--role` over both. The seat is composed from the checked-out head only.
    Bind {
        /// The role to bind, over the key and the variable. A name no role
        /// row answers is refused naming the roles there are, and is not
        /// printed.
        #[arg(long)]
        role: Option<String>,
    },

    /// Compose every seat and every role naming classes, or those named, and
    /// print one line a refusal and exit 1; nothing, and exit 0, when all hold.
    Check {
        /// Seats or roles, by id; none means every one.
        names: Vec<String>,
    },

    /// Whether the bound seat may dispatch a class, answered from the binding
    /// record: exit 0 naming the seat it runs under, or exit 1 and one line.
    MayDispatch {
        /// The class to dispatch.
        class: String,
    },

    /// Answer the call the host hands a hook, one JSON object on standard input, from the denials
    /// of the bound seat: where a line with no parentheses refuses it, print the denial's id, its
    /// reason and its allowed form as one line on standard error and exit 2; where none does or no
    /// seat is bound, print nothing and exit 0. A line in parentheses is matched against no call.
    Denied {},

    /// Print the verbs a seat is offered: a line a verb, the row's id, its verb and its reach, from
    /// the tool rows the seat's classes give that no deny line of the seat matches. With no id the
    /// bound seat, answered from the binding record; with a seat's or a role's id, that seat
    /// composed from the checked-out head with nothing written. `--denied` prints the verbs its
    /// classes give that a deny line takes off, each with the id of the denial whose line matched.
    /// With no seat bound it says so on standard error and prints the listing of nothing.
    Offered {
        /// How the verbs are printed: a line each, or one JSON array.
        #[arg(long, value_enum, default_value_t = LineFormat::Text)]
        format: LineFormat,
        /// The verbs taken off, with the denial of each, in place of the verbs offered.
        #[arg(long)]
        denied: bool,
        /// A seat's or a role's id; none means the bound seat.
        id:     Option<String>,
    },

    /// Print the handle of the identity the bound seat works under, which is who a session posts as,
    /// answered from the binding record as the bind resolved it and from nothing a session writes for
    /// itself. With `--address`, print the entry's agent address with the session's id the tree's
    /// start record holds as its mark after a plus; where the record holds none, print the address
    /// with no mark and say so on standard error. One line on standard error and exit 1 where no
    /// seat is bound, the seat names no identity, a seat formed of a role's classes among them, or
    /// the binding record does not read.
    Identity {
        /// The entry's agent address, marked with the session's id, in place of the handle.
        #[arg(long)]
        address: bool,
    },

    /// Print what a seat is given, through the printer: the bound seat from the binding record, or
    /// the seat or role named, composed from the checked-out head with nothing written. `--format
    /// json` prints the same lines as one array. With `--against`, compare instead: print each
    /// path at which the settings file differs from the user settings the seat would be given,
    /// with no value, and exit 1 on any.
    Given {
        /// How the lines are printed: as text, or as JSON serialised from the same lines and
        /// nothing else.
        #[arg(long, value_enum, default_value_t = LineFormat::Text)]
        format:  LineFormat,
        /// A seat's or a role's id; none means the bound seat.
        id:      Option<String>,
        /// A settings file under the workspace root or the host's config directory to compare
        /// the seat's user settings with.
        #[arg(long)]
        against: Option<PathBuf>,
        /// The vendor's list of settings keys, read under the same roots, which names a path that
        /// differs by the levels of its key where no level of the path holds a dot.
        #[arg(long, requires = "against")]
        list:    Option<PathBuf>,
    },
}

/// `surface` subcommands.
#[derive(Debug, Subcommand)]
pub enum SurfaceOp {
    /// Print the guarded list whole: the host version homma's list was taken
    /// at, then every entry, homma's and those `[surface] guarded` adds.
    Guarded {},
    /// Print each row, or the row of one id, a line, with each place it lies
    /// in under it, its writer and whether a probe saw it read there, and its
    /// miss rule.
    Show {
        /// The id of the one row to print.
        key: Option<String>,
    },
    /// Print every place of every row that a person writes, with the key and
    /// the value where it is not text.
    ByHand {},
    /// Write the rows and the values the bound seat's classes give to both
    /// places the generator reaches, the user settings first. With no seat
    /// bound, read no row, write nothing and say so in one line.
    Write {},
    /// Compare every row with every place it lies in and name each drift and
    /// each miss. With no seat bound, compare no place with a seat and name
    /// only what the rows alone give: a row's key in the shared project file,
    /// the places no session reads and each by-hand miss.
    Check {},
    /// Write the value of a `produced` row of the bound seat, read as JSON of
    /// a value's type on standard input, to both places the generator
    /// reaches. With no seat bound, read nothing, write nothing and say so in
    /// one line.
    Put {
        /// The id of the produced row.
        key: String,
    },
    /// Read the vendor's published list of keys, one a line, its levels
    /// joined by a dot, and name each key it holds that no row names and no
    /// guarded entry covers, then every row whose key it lacks, passing over a
    /// row marked `own`.
    Unlisted {
        /// The list, a file of the content repository.
        list: std::path::PathBuf,
        /// The host's version, as the start hands it in: where it is newer
        /// than the version homma's guarded list was taken at, say so once.
        #[arg(long)]
        host: Option<String>,
    },
    /// List what changed between two commits, each read from its own files:
    /// every row whose value, places or miss rule differs; each line a seat's
    /// guarded lists add or take out, by the seat; each role row naming
    /// another seat or other classes; each user hook registration added or
    /// taken out; and last the words of `[surface] blessing`. With `--check`,
    /// refuse a commit message that does not carry that list and end on the
    /// words, and every such commit where none is configured.
    Changes {
        /// Two commits, `<rev>..<rev>`; none means the head and the commit
        /// being made, read from the index it is made from.
        range: Option<String>,
        /// The commit message to check.
        #[arg(long)]
        check: Option<std::path::PathBuf>,
    },
}

/// How the printer's lines are printed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
#[clap(rename_all = "lowercase")]
pub enum LineFormat {
    /// One line of text each.
    Text,
    /// One JSON array of the lines.
    Json,
}

/// `agents` subcommands.
#[derive(Debug, Subcommand)]
pub enum AgentsOp {
    /// Every persona, and the sentence saying when to reach for it.
    List {},

    /// Generate the agent files of the bound seat: one a class with an agent facet that the seat
    /// may dispatch or whose facet its main thread runs, from the template the class names. A
    /// session with no binding is given none.
    ///
    /// Each generated file is rewritten whole, so editing one by hand loses the
    /// edit on the next run. A template no class names is reported and not
    /// generated; a generated file the bound seat is not given, or whose
    /// template is gone, is taken away where the generation wrote it and
    /// otherwise named and left where it is.
    ///
    /// With `--against <dir>` nothing is written: the files the bound seat is
    /// given, or those of the seat or role named, are compared with the agent
    /// files of the directory, which lies under the workspace root or the
    /// host's config directory. One line each file that differs, `missing`
    /// where the seat is given it and the directory lacks it, or `extra` where
    /// the seat is not given it, an identity's definition not counted extra, no
    /// text of a file printed; a file whose name does not end in `.md` or
    /// begins with a dot is not compared. With no binding and no seat named,
    /// every file of the directory is `extra`. Exit 1 where any line is
    /// printed, 0 with nothing printed where the two are equal.
    Render {
        /// Compare the generated files with this directory instead of writing
        /// them.
        #[arg(long)]
        against: Option<PathBuf>,
        /// The id of a seat or a role whose files are compared; none means the
        /// bound seat.
        #[arg(requires = "against")]
        seat:    Option<String>,
    },
}

/// `identity` subcommands.
#[derive(Debug, Subcommand)]
pub enum IdentityOp {
    /// Generate the agent definition of each named identity, or of every one
    /// when none is named, into `.claude/agents/<name>.md`, and link its
    /// memory at `.claude/agent-memory/<name>`.
    ///
    /// A character file without a frontmatter block is an older persona and is
    /// not an identity. A memory outside `.shared`, or one that another identity
    /// already keeps, is refused, and so is a persona of the same name.
    Render {
        /// Identities to render; every identity when empty.
        names: Vec<String>,
    },

    /// Render an identity, then start a session as it with `claude --agent`.
    ///
    /// Everything after the name goes to `claude` as it is; `HOMMA_CLAUDE` names
    /// another program.
    Launch {
        /// The identity to be.
        name: String,

        /// Arguments for `claude`.
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },

    /// Which agent of the catalogue an address belongs to: its handle and role,
    /// or exit 1 for an address that is no agent's. A plus tag on the local part
    /// is stripped first, since a sub-agent commits as its launcher with one.
    Match {
        /// The address, as a commit's author or committer carries it.
        address: String,
    },

    /// Write every agent address of the catalogue, with its handle and role, to
    /// `[paths] identities`, for a hook that cannot afford to run homma.
    /// `agent regen` writes it too.
    Index,

    /// The lease: one session holds an identity at a time.
    Lease {
        #[command(subcommand)]
        op: LeaseOp,
    },
}

/// `identity lease` subcommands. Each reads the record from the trunk `[lease]`
/// names and writes it back as a swap, read and decided again when another
/// session's write landed first.
#[derive(Debug, Subcommand)]
pub enum LeaseOp {
    /// Hold an identity. A live lease of another session is taken over only
    /// with `--replaces` naming that session; a lapsed one is taken over and the
    /// record says whose it was.
    Take {
        handle:   String,
        /// The session that will hold it.
        #[arg(long)]
        session:  String,
        /// What it is held for: a role, a job, a track.
        #[arg(long)]
        job:      String,
        /// The session a takeover replaces, which must be the holder.
        #[arg(long)]
        replaces: Option<String>,
        /// How long it lasts; `[lease] minutes` when not given.
        #[arg(long)]
        minutes:  Option<u32>,
    },
    /// Hold it longer, as the session that holds it.
    Renew {
        handle:  String,
        #[arg(long)]
        session: String,
        #[arg(long)]
        minutes: Option<u32>,
    },
    /// Let it go, as the session that holds it.
    Release {
        handle:  String,
        #[arg(long)]
        session: String,
    },
    /// Who holds it, or that nobody does.
    Show {
        handle: String,
    },
}

/// What a release moves the repo's own line to: a level, or a version named
/// outright, at most one. With neither, a named repo releases its members on
/// lines of their own alone, where its own line has nothing to release.
#[derive(Debug, Clone, clap::Args)]
#[group(required = false, multiple = false)]
pub struct TargetArgs {
    /// `patch`, `minor` or `major`; never inferred.
    #[arg(long)]
    level:   Option<homma_api::Level>,
    /// The next version, named outright: how a pre-release is cut, since no
    /// level makes one. One step above the last tag.
    #[arg(long)]
    version: Option<homma_api::Version>,
}

impl TargetArgs {
    /// The one the command line named, or none; clap refuses a line naming both.
    pub fn target(&self) -> Option<homma_api::Target> {
        self.version
            .clone()
            .map(homma_api::Target::Version)
            .or(self.level.map(homma_api::Target::Level))
    }
}

/// `release` subcommands: the gate, the record it leaves, and the merge, tag,
/// changelog, forge release and registry publish that carry `dev` onto
/// `main`.
#[derive(Debug, Subcommand)]
pub enum ReleaseOp {
    /// The invariants a release rests on, by id, blocking ones first. Exits
    /// non-zero when any blocks.
    Check {
        /// The repository's directory name under the workspace root; the one
        /// the working directory is in when omitted.
        repo: Option<String>,
    },
    /// Run the gate on the checkout now, record the run, post its status.
    Gate {
        /// The repository's directory name; the working directory's when omitted.
        repo:     Option<String>,
        /// Refuse unless the checkout is at this sha, since the gate measures
        /// the tree it is given and nothing else.
        #[arg(long)]
        sha:      Option<String>,
        /// What the pre-push hook calls: reads the refs being pushed on stdin,
        /// gates the tip when it is among them, and exits non-zero on red so
        /// the push stops.
        #[arg(long, conflicts_with_all = ["sha", "post"])]
        hook:     bool,
        /// Post the status of an already recorded run on this sha again,
        /// without running anything.
        #[arg(long, conflicts_with = "sha")]
        post:     Option<String>,
        /// With `--post`: wait until the forge knows the commit before
        /// posting, up to ten minutes. What the pre-push hook leaves behind,
        /// since it measures a commit the push has not sent yet.
        #[arg(long = "await", requires = "post")]
        wait:     bool,
        /// What git hands a pre-push hook after its own arguments: the
        /// remote's name and url. Read by nothing here; the refs come on
        /// stdin. Hidden, since only the hook passes them.
        #[arg(trailing_var_arg = true, hide = true)]
        git_args: Vec<String>,
    },
    /// Print what a release at this level would do, and do nothing.
    Plan {
        /// The repository's directory name; the working directory's when omitted.
        repo:   Option<String>,
        #[command(flatten)]
        target: TargetArgs,
    },
    /// The release: check, the recorded green run, the plan, then the bump,
    /// the merge and tag, the forge release, the publishes and the badges.
    Run {
        /// One repository, or every repository with something unreleased
        /// when omitted.
        repo:      Option<String>,
        #[command(flatten)]
        target:    TargetArgs,
        /// Stop after printing the plan.
        #[arg(long)]
        dry_run:   bool,
        /// Attach no built file to the forge release, whatever the workspace declares.
        #[arg(long)]
        no_attach: bool,
    },
    /// Rewrite the `badges` branch from the newest recorded run and the
    /// current version.
    Badges {
        repo: String,
    },
    /// The publish credentials, each proven live: with no verb, check all
    /// and walk through what needs it, leaving the fine ones alone.
    Auth {
        #[command(subcommand)]
        op:         Option<AuthOp>,
        /// Print a mint page's url rather than opening it.
        #[arg(long, global = true)]
        no_browser: bool,
    },
    /// A repo's version timeline, one line per change, read off the commits
    /// of its trunks; with a verb, what it owes and the repairs.
    #[command(args_conflicts_with_subcommands = true)]
    Versions {
        #[command(subcommand)]
        op:       Option<VersionsOp>,
        /// The repository's directory name; the working directory's when
        /// omitted.
        repo:     Option<String>,
        /// Every repository under the workspace root.
        #[arg(long)]
        all:      bool,
        /// The manifest the version lives in, where the repo's own cannot say.
        #[arg(long, global = true)]
        manifest: Option<String>,
    },
    /// Every package the workspace's repositories publish, against its tags
    /// and its registry.
    #[command(args_conflicts_with_subcommands = true)]
    Estate {
        #[command(subcommand)]
        op:   Option<EstateOp>,
        /// Write the measurement as json to this path instead of printing it.
        #[arg(long)]
        json: Option<std::path::PathBuf>,
    },
}

/// `release auth` verbs.
#[derive(Debug, Subcommand)]
pub enum AuthOp {
    /// Check only: no prompt, no browser; non-zero where anything is off.
    Status,
    /// Walk one through again, even where it passes.
    Fix {
        name: String,
    },
    /// Drop a stored token.
    Forget {
        name: String,
    },
    /// Correct a recorded expiry, `YYYY-MM-DD` or `none`, keeping the token.
    Expiry {
        name: String,
        date: String,
    },
    /// Print one token, for a publish to read.
    Token {
        name: String,
    },
    /// Write the npmrc npm reads the token from, and print its path.
    Npmrc,
    /// The export lines a publish script wants.
    Env,
    /// What the store holds and what the registry answered.
    Diagnose {
        name: String,
    },
}

/// `release versions` verbs.
#[derive(Debug, Subcommand)]
pub enum VersionsOp {
    /// What is untagged, which steps are not one clean increment, and what
    /// the registry holds per crate.
    Plan {
        repo: Option<String>,
    },
    /// Tag each released version no tag stands for, at the commit that set
    /// it, locally; the push goes through the forge route.
    Tag {
        repo: Option<String>,
    },
    /// Tags no trunk reaches, and the trunk commit each belongs on.
    Retag {
        repo:  Option<String>,
        /// Move them, journalling the undo line first.
        #[arg(long)]
        apply: bool,
    },
}

/// `release estate` views.
#[derive(Debug, Subcommand)]
pub enum EstateOp {
    /// Only the packages whose published line skips a number; non-zero when
    /// any does.
    Jumps,
    /// Only what is tagged and not published.
    Missing,
}

/// `engine` subcommands: the engine a repository's manifest pins.
#[derive(Debug, Subcommand)]
pub enum EngineOp {
    /// Move the exact engine pin to a release and copy that release's rows into the manifest.
    ///
    /// The release is the version a tag pin or a version pin is moved to, which for this engine is
    /// its tag. The pin is rewritten in its own key, and every whole row the release's annotated
    /// tag holds is written under `homma_built` in the same write of the manifest, every other
    /// byte kept and no layer written. The tag is fetched alone from the url the launcher told
    /// the engine its pin resolved against.
    ///
    /// It moves no lock and commits nothing: the launcher's next run writes the lock for the
    /// changed pin, and `homma pin update` does at once. It refuses a range, a branch and a
    /// revision pin, a pin held by a layer the untracked words name or by a tracked layer above
    /// the manifest, and a row of a target the release names held by such a layer.
    Pin {
        /// The release's version, which for this engine is its tag.
        release: Option<String>,
    },
}

/// `milestone` subcommands: one record, the steps that write it and four
/// reports.
#[derive(Debug, Subcommand)]
pub enum MilestoneOp {
    /// Print the sha the current milestone began from, the last tip.
    Base {
        /// The repository's directory name under the workspace root.
        repo: String,
    },
    /// Open the next milestone: its base is the last tip, its freeze the
    /// trunk's tip now. Writes `.homma/milestones.toml`, committing nothing.
    Freeze {
        /// The repository's directory name under the workspace root.
        repo: String,
    },
    /// Set the open milestone's head, the trunk's tip where no sha is given.
    Pin {
        /// The repository's directory name under the workspace root.
        repo: String,
        /// A commit the trunk contains that contains the freeze.
        sha:  Option<String>,
    },
    /// Close the open milestone at a sha, or record one with no steps before
    /// it, in `.homma/milestones.toml`, committing nothing.
    Mark {
        /// The repository's directory name under the workspace root.
        repo: String,
        /// A commit the trunk contains.
        sha:  String,
        /// Also make the annotated tag `milestone/<n>` here, for where a push
        /// of tags works.
        #[arg(long)]
        tag:  bool,
    },
    /// The recorded milestones with the epoch and review range of each.
    Show {
        /// The repository's directory name under the workspace root.
        repo: String,
        /// One milestone by its number, every one where none is given.
        n:    Option<usize>,
    },
    /// The range split by crate and by document, with changed lines each.
    Partition {
        repo: String,
        base: String,
        head: String,
    },
    /// Every FIXME, relaxed assertion and marked stand-in the range added.
    StandIns {
        repo: String,
        base: String,
        head: String,
    },
    /// Every branch the trunk does not contain, with its changed lines, its
    /// conflicts against the trunk and its call.
    Branches {
        repo: String,
    },
}

/// `hook` subcommands.
#[derive(Debug, Subcommand)]
pub enum HookOp {
    /// Write one entrypoint per event the `[hooks]` table names into the
    /// repository's own hooks directory, or refuse and say why. Where the
    /// repository's hooks path is git-shook's, register a manifest generated
    /// from every layer with it instead, and run `git shook install --yes --only homma`,
    /// so the yes covers that manifest and no tracked `shook.toml`.
    Install {
        /// The repository's directory name under the workspace root.
        repo: String,
    },
    /// Which `homma.*.toml` files the hooks are read from, which are named and
    /// absent, and which are present and named by nothing, never read. With a
    /// repository, whether git reaches each of its events. Exits non-zero
    /// when anything needs looking at.
    Doctor {
        /// A repository's directory name under the workspace root.
        repo: Option<String>,
    },
    /// What an entrypoint calls: run the event's entries, in order, against
    /// what the event touched, and exit with the first refusal.
    Run {
        /// The git event, `pre-commit`, `pre-push`, `commit-msg` and the rest.
        event: String,
        /// What git hands the hook after its own name, passed on to every
        /// entry. Hidden, since only an entrypoint passes them.
        #[arg(trailing_var_arg = true, allow_hyphen_values = true, hide = true)]
        args:  Vec<String>,
    },
}

/// `forge` subcommands.
#[derive(Debug, Subcommand)]
pub enum ForgeOp {
    /// Fetch repo metadata from the configured forge.
    Show {
        /// Forge profile name from `homma.toml`.
        forge: String,
        /// `<owner>/<name>`.
        slug:  String,
    },
    /// Check whether a repo exists on the configured forge. Exits 0 with
    /// `exists: true` when present, 0 with `exists: false` when absent.
    /// Network or auth failures exit non-zero.
    Exists {
        /// Forge profile name from `homma.toml`.
        forge: String,
        /// `<owner>/<name>`.
        slug:  String,
    },
}

impl ForgeOp {
    /// Split a `<owner>/<name>` string into its parts.
    pub fn parse_slug(slug: &str) -> Result<(&str, &str), SlugError> {
        let mut parts = slug.splitn(2, '/');
        let owner = parts
            .next()
            .filter(|s| !s.is_empty())
            .ok_or(SlugError::Empty)?;
        let name = parts
            .next()
            .filter(|s| !s.is_empty())
            .ok_or(SlugError::Missing)?;
        if name.contains('/') {
            return Err(SlugError::TooManyParts);
        }
        Ok((owner, name))
    }
}

/// Parse error for a `<owner>/<name>` slug argument.
#[derive(Debug)]
pub enum SlugError {
    /// The slug was empty or started with `/`.
    Empty,
    /// The slug had no `/` separator.
    Missing,
    /// The slug had more than one `/`.
    TooManyParts,
}

impl std::fmt::Display for SlugError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Empty => write!(f, "slug is empty; expected `<owner>/<name>`"),
            Self::Missing => {
                write!(f, "slug missing `/`; expected `<owner>/<name>`")
            },
            Self::TooManyParts => {
                write!(f, "slug has too many `/`; expected `<owner>/<name>`")
            },
        }
    }
}

impl std::error::Error for SlugError {}

#[cfg(test)]
mod tests {
    use super::*;

    // Mutation: the version taken from the crate whatever the build named, or
    // an empty revision printed as the version, fails one of the three.
    #[test]
    fn the_version_is_the_named_revision_else_the_crates() {
        assert_eq!(version_of(Some("v0.3.1")), "v0.3.1");
        assert_eq!(version_of(None), env!("CARGO_PKG_VERSION"));
        assert_eq!(version_of(Some("")), env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn parse_slug_happy_path() {
        let (o, n) = ForgeOp::parse_slug("woodland/homma").unwrap();
        assert_eq!(o, "woodland");
        assert_eq!(n, "homma");
    }

    #[test]
    fn parse_slug_empty_fails() {
        assert!(matches!(ForgeOp::parse_slug(""), Err(SlugError::Empty)));
    }

    #[test]
    fn parse_slug_no_separator_fails() {
        assert!(matches!(
            ForgeOp::parse_slug("homma"),
            Err(SlugError::Missing)
        ));
    }

    #[test]
    fn parse_slug_three_parts_fails() {
        assert!(matches!(
            ForgeOp::parse_slug("a/b/c"),
            Err(SlugError::TooManyParts)
        ));
    }

    #[test]
    fn parse_slug_trailing_slash_fails() {
        assert!(matches!(ForgeOp::parse_slug("a/"), Err(SlugError::Missing)));
    }

    #[test]
    fn parse_slug_leading_slash_fails() {
        assert!(matches!(ForgeOp::parse_slug("/a"), Err(SlugError::Empty)));
    }

    #[test]
    fn the_gate_under_the_hook_takes_gits_remote_name_and_url_as_trailing_arguments() {
        // git runs `pre-push <remote name> <remote url>`, and the hook passes
        // both on; neither is a repo and neither is an error
        let cli = Cli::try_parse_from([
            "homma",
            "release",
            "gate",
            "--hook",
            "origin",
            "git@github.com:woodland/notch.git",
        ])
        .unwrap();
        match cli.command {
            Command::Release {
                op:
                    ReleaseOp::Gate {
                        repo,
                        hook,
                        git_args,
                        ..
                    },
            } => {
                assert!(hook);
                assert_eq!(repo.as_deref(), Some("origin"));
                assert_eq!(git_args, vec![
                    "git@github.com:woodland/notch.git".to_string()
                ]);
            },
            other => panic!("{other:?}"),
        }
        // and without the hook a bare name is still the repo
        let cli = Cli::try_parse_from(["homma", "release", "gate", "x"]).unwrap();
        assert!(matches!(
            cli.command,
            Command::Release {
                op: ReleaseOp::Gate { repo: Some(ref r), hook: false, .. }
            } if r == "x"
        ));
    }

    #[test]
    fn cli_parses_basic_invocation() {
        let cli = Cli::try_parse_from(["homma", "status"]).unwrap();
        assert!(matches!(cli.command, Command::Status {
            full: false,
        }));
        assert_eq!(cli.output, OutputFormat::Human);
        assert_eq!(cli.verbosity, 0);
    }

    #[test]
    fn status_full_is_off_unless_asked_for() {
        // The default is what nearly every invocation gets, and the whole
        // point of the default is that a healthy workspace stays short.
        let cli = Cli::try_parse_from(["homma", "status", "--full"]).unwrap();
        assert!(matches!(cli.command, Command::Status {
            full: true,
        }));
    }

    #[test]
    fn cli_parses_global_options() {
        let cli =
            Cli::try_parse_from(["homma", "-vv", "--output", "json", "-c", "alt.toml", "verify"])
                .unwrap();
        assert_eq!(cli.verbosity, 2);
        assert_eq!(cli.output, OutputFormat::Json);
        assert_eq!(
            cli.config.as_deref().map(|p| p.to_str().unwrap()),
            Some("alt.toml")
        );
        assert!(matches!(cli.command, Command::Verify {
            forge: false,
        }));
    }

    #[test]
    fn cli_parses_forge_show() {
        let cli =
            Cli::try_parse_from(["homma", "forge", "show", "github", "woodland/homma"]).unwrap();
        match cli.command {
            Command::Forge {
                op:
                    ForgeOp::Show {
                        forge,
                        slug,
                    },
            } => {
                assert_eq!(forge, "github");
                assert_eq!(slug, "woodland/homma");
            },
            other => panic!("unexpected command: {other:?}"),
        }
    }

    #[test]
    fn cli_parses_repo_config_check_over_every_repo() {
        let cli = Cli::try_parse_from(["homma", "repo", "config", "check"]).unwrap();
        match cli.command {
            Command::Repo {
                op:
                    RepoOp::Config {
                        op:
                            ConfigOp::Check {
                                repo,
                            },
                    },
            } => assert_eq!(repo, None, "no --repo must mean every member, not none"),
            other => panic!("unexpected command: {other:?}"),
        }
    }

    #[test]
    fn cli_parses_repo_config_check_for_one_repo() {
        // The form the commit gate runs, so it is worth pinning by name.
        let cli =
            Cli::try_parse_from(["homma", "repo", "config", "check", "--repo", "acre"]).unwrap();
        match cli.command {
            Command::Repo {
                op:
                    RepoOp::Config {
                        op:
                            ConfigOp::Check {
                                repo,
                            },
                    },
            } => assert_eq!(repo.as_deref(), Some("acre")),
            other => panic!("unexpected command: {other:?}"),
        }
    }

    #[test]
    fn cli_parses_repo_config_init() {
        // The form a refusal names as the fix. If this stops parsing, the
        // message tells somebody to run something that does not work.
        let cli =
            Cli::try_parse_from(["homma", "repo", "config", "init", "--repo", "acre"]).unwrap();
        match cli.command {
            Command::Repo {
                op:
                    RepoOp::Config {
                        op:
                            ConfigOp::Init {
                                repo,
                            },
                    },
            } => assert_eq!(repo.as_deref(), Some("acre")),
            other => panic!("unexpected command: {other:?}"),
        }
    }

    #[test]
    fn cli_rejects_a_config_verb_that_does_not_exist() {
        // The control on the two above: a pass there could otherwise be clap
        // accepting anything after `config`.
        assert!(Cli::try_parse_from(["homma", "repo", "config", "place"]).is_err());
        assert!(Cli::try_parse_from(["homma", "repo", "config"]).is_err());
    }

    #[test]
    fn cli_parses_migrate() {
        let cli = Cli::try_parse_from(["homma", "migrate", "notch", "--to", "codeberg"]).unwrap();
        match cli.command {
            Command::Migrate {
                repo,
                to,
                to_owner,
                to_org,
                source,
                dry_run,
            } => {
                assert_eq!(repo, "notch");
                assert_eq!(to, "codeberg");
                assert_eq!(to_owner, None);
                assert!(!to_org);
                assert_eq!(source, None);
                assert!(!dry_run);
            },
            other => panic!("unexpected command: {other:?}"),
        }
    }

    #[test]
    fn cli_parses_migrate_with_overrides() {
        let cli = Cli::try_parse_from([
            "homma",
            "migrate",
            "notch",
            "--to",
            "codeberg",
            "--to-owner",
            "meadow-forest",
            "--to-org",
            "--source",
            "github",
            "--dry-run",
        ])
        .unwrap();
        match cli.command {
            Command::Migrate {
                repo,
                to,
                to_owner,
                to_org,
                source,
                dry_run,
            } => {
                assert_eq!(repo, "notch");
                assert_eq!(to, "codeberg");
                assert_eq!(to_owner.as_deref(), Some("meadow-forest"));
                assert!(to_org);
                assert_eq!(source.as_deref(), Some("github"));
                assert!(dry_run);
            },
            other => panic!("unexpected command: {other:?}"),
        }
    }

    #[test]
    fn cli_parses_archive_with_overrides() {
        let cli = Cli::try_parse_from([
            "homma", "archive", "notch", "--from", "github", "--owner", "woodland",
        ])
        .unwrap();
        match cli.command {
            Command::Archive {
                repo,
                from,
                owner,
            } => {
                assert_eq!(repo, "notch");
                assert_eq!(from.as_deref(), Some("github"));
                assert_eq!(owner.as_deref(), Some("woodland"));
            },
            other => panic!("unexpected command: {other:?}"),
        }
    }

    #[test]
    fn an_unknown_subcommand_is_handed_to_the_tool_dispatch_which_refuses_it_by_name() {
        // clap no longer refuses it: a promoted tool of the content repository may be what it names. The
        // refusal, with the wording, is the dispatch's and is held in `tests/tools_dispatch.rs`.
        let cli = Cli::try_parse_from(["homma", "nope"]).unwrap();
        assert!(matches!(cli.command, Command::External(ref w) if w == &["nope"]));
    }

    #[test]
    fn a_release_takes_a_level_or_a_version_at_most_one_and_neither_is_none() {
        let target = |args: &[&str]| {
            let mut all = vec!["homma", "release"];
            all.extend_from_slice(args);
            Cli::try_parse_from(all).map(|cli| {
                match cli.command {
                    Command::Release {
                        op:
                            ReleaseOp::Run {
                                target,
                                ..
                            }
                            | ReleaseOp::Plan {
                                target,
                                ..
                            },
                    } => target.target(),
                    other => panic!("{other:?}"),
                }
            })
        };
        assert_eq!(
            target(&["run", "renki", "--version", "0.0.5-rc.2", "--dry-run"]).unwrap(),
            Some(homma_api::Target::Version("0.0.5-rc.2".parse().unwrap()))
        );
        assert_eq!(
            target(&["plan", "renki", "--level", "patch"]).unwrap(),
            Some(homma_api::Target::Level(homma_api::Level::Patch))
        );
        assert!(target(&["run", "renki", "--level", "patch", "--version", "0.1.0"]).is_err());
        // neither is a run of the members on lines of their own alone
        assert_eq!(target(&["plan", "renki"]).unwrap(), None);
        assert!(target(&["plan", "renki", "--version", "next"]).is_err());
    }

    #[test]
    fn a_release_run_takes_no_attach_and_a_plan_does_not() {
        // fails where the flag is not read into the run, or a plan takes it
        let no_attach = |args: &[&str]| {
            let mut all = vec!["homma", "release"];
            all.extend_from_slice(args);
            Cli::try_parse_from(all).map(|cli| {
                match cli.command {
                    Command::Release {
                        op:
                            ReleaseOp::Run {
                                no_attach,
                                ..
                            },
                    } => no_attach,
                    other => panic!("{other:?}"),
                }
            })
        };
        assert!(no_attach(&["run", "renki", "--level", "patch", "--no-attach"]).unwrap());
        assert!(!no_attach(&["run", "renki", "--level", "patch"]).unwrap());
        assert!(Cli::try_parse_from(["homma", "release", "plan", "renki", "--no-attach"]).is_err());
    }
}

/// The roles, at the command line.
///
/// A separate enum from the registry's own so that the command surface can name
/// them without the vocabulary crate depending on clap.
#[derive(Debug, Clone, Copy, ValueEnum)]
#[value(rename_all = "lower")]
pub enum RoleArg {
    King,
    Hand,
    Expert,
    General,
    Journeyman,
}

impl From<RoleArg> for homma_api::Role {
    fn from(r: RoleArg) -> Self {
        match r {
            RoleArg::King => homma_api::Role::King,
            RoleArg::Hand => homma_api::Role::Hand,
            RoleArg::Expert => homma_api::Role::Expert,
            RoleArg::General => homma_api::Role::General,
            RoleArg::Journeyman => homma_api::Role::Journeyman,
        }
    }
}

/// `homma org` operations.
#[derive(Debug, Subcommand)]
pub enum OrgOp {
    /// List every identity, with where each stands.
    List,

    /// Add an identity to the registry.
    ///
    /// Written **mapped** by default: an entry records that a domain is taken
    /// before anybody is put on it. `--staffed`, with a workspace and a git
    /// identity, is what says somebody has been.
    Add {
        /// What everything else addresses it by. Becomes a directory name and a
        /// file name, so it carries only letters, digits, `-`, `_` and `.`, and
        /// never starts with a dot.
        handle: String,

        /// king, hand, expert, general or journeyman.
        #[arg(long)]
        role: RoleArg,

        /// The short name a human uses.
        #[arg(long)]
        nickname: Option<String>,

        /// The full form, for when the short one is too familiar.
        #[arg(long)]
        full_name: Option<String>,

        /// What it is good at. A default for routing, never a partition.
        #[arg(long)]
        domain: Option<String>,

        /// Meant to have a workspace. Without this the entry is mapped.
        #[arg(long)]
        staffed: bool,

        #[arg(long)]
        git_name: Option<String>,

        #[arg(long)]
        git_email: Option<String>,

        /// Where its work happens.
        #[arg(long)]
        workspace: Option<String>,
    },

    /// Create an identity's workspace directories, memory link and definitions.
    ///
    /// Idempotent: running it again against a workspace that already has them
    /// changes nothing and does not clear what is remembered.
    Up {
        /// The handle to stand up.
        handle: String,

        /// The workspace root to stand it up in.
        ///
        /// Defaults to the directory holding the configuration file, resolved
        /// to an absolute path. Not the current directory: where somebody
        /// happens to be standing is not a statement about which workspace is
        /// being operated on.
        #[arg(long)]
        root: Option<PathBuf>,
    },
}

/// `homma answers` operations.
#[derive(Debug, Subcommand)]
pub enum AnswersOp {
    /// Write what is new in a directory or channel of answer and note documents as one capture,
    /// and attach each answer to its row.
    #[command(group(clap::ArgGroup::new("source").required(true).args(["dir", "channel"])))]
    Take {
        /// A directory holding `answers/` and `notes/` of JSON documents.
        #[arg(long)]
        dir:     Option<PathBuf>,
        /// A channel, read through the workspace's `msg` tool.
        #[arg(long)]
        channel: Option<String>,
        /// Whose messages on the channel are taken. Without it, the catalogue's
        /// king's.
        #[arg(long)]
        from:    Option<String>,
        /// The store to write into for this run. Defaults to `captures` under `[paths]`.
        #[arg(long)]
        into:    Option<PathBuf>,
    },
    /// What mockspace's `registry-append` hook runs: takes words appended to a row's `answers`
    /// whole, and exits 3 for anything else so mockspace writes the row.
    Delegate {
        /// `<namespace>::<id>` of the row.
        target: String,
        field:  String,
        value:  String,
    },
    /// Place the hook mockspace consults before it writes a row, or take it away.
    Hook {
        #[arg(long)]
        remove: bool,
    },
}
