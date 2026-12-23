# `homma`

[![Crates.io](https://img.shields.io/crates/v/homma)](https://crates.io/crates/homma) [![docs.rs](https://img.shields.io/docsrs/homma)](https://docs.rs/homma)

> One command for a directory of repositories that belong together. Speaks git and the forge apis itself, no shelling out to a provider cli.

`homma` is for the case where a project is a handful of repositories sitting side by side in one directory, versioned apart but refactored together. It reads a manifest at the root, walks the set, reports the state of the whole of it, drives each member's own tooling, gates a release and carries it from `dev` onto `main`, asks the indexes of the set as one, and moves a repository from one forge to another. Beside that it generates what a session working in the set loads, the rules, skills and agent definitions, and binds the session to its seat when it starts, which a workspace with no agents in it can leave alone.

The repositories are not named anywhere. A directory under the root that is its own clone is a member, and where it lives comes off its `origin` remote, so cloning one makes it a member and dropping it removes it. The manifest carries the rest: the forges it may talk to, who works in the workspace and the places it may not write.

It works, though the api is nowhere near settled, so I'd not wire it into anything that has to run unattended yet.

## Usage

Run these from the workspace root, where `homma.toml` lives:

```bash
homma status
homma verify --forge
homma forge show github someone/some-repo
homma migrate some-repo --to codeberg
homma archive some-repo --from github
```

The manifest is a `homma.toml` at the root of the directory holding the clones, and tokens are read from the environment by the name the forge gives, so nothing secret goes in it:

```toml
[workspace]
name = "my-stack"

[forges.github]
kind = "github"
base_url = "https://github.com"
api_url = "https://api.github.com"
token_env = "MY_GITHUB_TOKEN"
```

Where a credential lives somewhere other than an environment variable, a forge can name `token_cmd` instead, an argument list homma runs and reads the token off stdout. That is a program the manifest picks, so read that key before trusting a manifest you didn't write.

`--output json` applies to every command and gives one document each, which is handy for piping into `jq`. `--config` and `--dir` are global too, and say which manifest to read and which directory is the root.

## Commands

| Command | What it's for |
|---|---|
| `homma status` | the state of the workspace, every repo with its forge and owner |
| `homma local <op>` | this clone's own `homma.local.toml`, which is never committed |
| `homma verify` | checks the manifest parses and the forge tokens resolve |
| `homma repo <op>` | per-repo work against the local tree |
| `homma forge show` | reads a repo's metadata off its forge |
| `homma migrate` | mirror-clones a repo to another forge and pushes it |
| `homma archive` | archives the source, as a step of its own after a migration |
| `homma search` | in a workspace, brings each index of this repository and, when asked, of its members current, and asks them as one list, narrowed by the index filters given as flags or as a named preset of the manifest; with no words, lists what the filters keep, newest first, `--preset fresh` being the shipped one of what changed in the last days, with the top hits of the presets you name beside them; from a directory outside your workspace, which `HOMMA_ROOT` or your `outside_workspace` setting names, searches the files there for a pattern, a glob or plain words; and a single word that cites a place, `docs::search` or `docs/search.md:12`, gets that place |
| `homma fetch` | tells you where a page of the web is in this repository, and only when it isn't there runs your own fetch command to get it and file it |
| `homma summarise` | has a small model read a long text and hands back a summary that points at its places, when `[summary]` turns it on |
| `homma ask` | answers a question over a command's output piped to it, or over the files you name with `--of`, through that same small model, and an answer over files stands on quotes that are looked up in them first |
| `homma read` | prints a file, and for a long one says first what's in it and on which lines, with the command that gives you the rest: prose through that same small model, and Rust through a parser, as its items and what each is declared as |
| `homma more` | prints the rest of a long answer an earlier call cut, by the number that call named |
| `homma save` | commits the paths named and pushes the branch, and says it landed only once the remote holds it |
| `homma replace` | makes one text another over many files, showing every file first and writing on a second call |
| `homma diff` | shows what changed, a small change whole and a large one as its files and hunks, with a line for each part left out |
| `homma wait` | blocks until a lock is free, a process has ended or a file is there, and gives up at a limit |
| `homma capture` | copies what a person said to an agent session into the capture store |
| `homma answers <op>` | takes answers and notes left on a page or channel into the capture store |
| `homma org <op>` | the registry of who works here |
| `homma agent <op>` | which member repos render their own agent files, and rendering them again |
| `homma agents <op>` | lists the agent personas and generates them |
| `homma seat <op>` | binds a session to its seat, checks that every seat's classes add up with no clash left open, and says which classes the bound seat may dispatch |
| `homma start` | what runs when a session begins: binds it to its seat, writes and checks the seat's surface, and runs the steps the seat's classes give, with `plan`, `wait`, `show` and `held` to answer from its record, and `prompt` and `field` to take the session's first prompt and read back what it carried |
| `homma surface <op>` | the host's settings and variables a seat is given, one row a key, and the guarded keys no row may write, which `guarded` prints whole |
| `homma identity <op>` | generates an identity's agent definition and starts a session as it |
| `homma docs status` | which documentation surfaces each repo has |
| `homma rules <op>` | which rules govern a subject, and generating the always-loaded cards |
| `homma skills <op>` | lists the skills and generates the tree |
| `homma tools` | lists and runs the content repository's own tools |
| `homma what` | which tool does a thing, asked in your own words |
| `homma release <op>` | the release gate and the release that merges the trunk onto main, plus the publish credentials, the version timeline and the estate of every package |
| `homma milestone <op>` | where the current milestone began and what the range since holds |
| `homma engine <op>` | the engine a manifest pins, where `pin <release>` moves an exact `homma_tag` or `homma_version` pin to a release and copies that release's rows from its tag into the manifest, committing nothing |
| `homma hook <op>` | the git hooks, running what `homma.toml` names for each event |
| `homma pin` | the launcher's own: what the workspace's pin of the engine resolves to and whether a newer one is known, where `check` asks the remote for newer ones now and `update` moves the lock |
| `homma locate` | the launcher's own: the root, the manifest and the working directory, printed as key and value lines for a script to read |
| `homma workspace [op]` | the launcher's own: bare it lists the repos of the workspace the directory is in with what removing it would lose, and makes a workspace of an empty directory outside one, `spawn <slug> [owner/name ...] [--branch <name>]` makes one under your workspaces root, `reap [<slug>] [--force]` removes one and `list` says what's there |
| `homma config <op>` | your own settings file, with `path`, `schema`, `get`, `set` and `edit` |

## Installation

What goes on `PATH` is a small launcher. It finds the workspace, reads the engine version the workspace pins, builds that once into a shared cache and hands over, so the workspace decides which homma runs in it.

```bash
cargo install homma --version 0.0.2-rc.2
```

The engine is a separate package and isn't installed by hand. The pin is one key at the top of the manifest, and which key you use decides where the engine is fetched from:

```toml
homma_version = "0.0.2-rc.2" # a release
homma_tag     = "0.0.2-rc.2" # a tag in the repository
homma_rev     = "e2905dc"    # one commit, which is what a workspace wants
homma_branch  = "dev"        # a moving target, so the engine moves with it
```

`homma_git` names a different repository to take it from, for a fork. With no key at all the launcher says so rather than guessing.

## License

> The project is licensed under the **Mozilla Public License 2.0**.

`SPDX-License-Identifier: MPL-2.0`

> You can check out the full license [here](https://github.com/orgrinrt/homma/blob/main/LICENSE)
