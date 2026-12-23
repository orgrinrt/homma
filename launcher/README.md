# `homma`

[![Crates.io](https://img.shields.io/crates/v/homma)](https://crates.io/crates/homma) [![docs.rs](https://img.shields.io/docsrs/homma)](https://docs.rs/homma)

> One command for a directory of repositories that belong together. Speaks git and the forge apis itself, no shelling out to a provider cli.

This package is the launcher, the small binary that goes on `PATH`. It finds the workspace, reads the engine version the workspace pins in its manifest, builds that engine once into a shared cache and hands over to it. The commands themselves are the engine's, and they are listed in the [repository readme](https://github.com/orgrinrt/homma). Four are the launcher's own and run with no engine. `homma workspace` and `homma config` work before there is a workspace to pin one in. `homma locate`, which prints the root, the manifest and the working directory as `key=value` lines for scripts to read, and `homma pin`, which shows what the pin resolves to and with `update` moves it, need a workspace.

## Usage

```bash
cargo install homma --version 0.0.2-rc.2
```

Pin the engine at the top of the workspace's `homma.toml` with one of `homma_version`, `homma_tag`, `homma_rev` or `homma_branch`, and `homma_git` names another repository to fetch it from. A version can be a range like `^0.4`, which takes the highest release inside it. The commit a pin of the committed manifest resolves to is kept in `homma.lock` beside it, which you commit, and it moves where the pin's text changes. `homma pin update` moves it to the newest engine of a range or a branch, and `homma engine pin <release>` moves a tag or a version pin to a release and writes the rows that release holds into the manifest beside the pin. A row sits under `homma_built`, one for each target, and names the built file of that target, and a machine with a row for its own target runs that file instead of building the engine. With no pin the launcher stops and says where to add one. `--engine <path>` points the launcher at the engine's own package directory in a checkout instead, the directory of the `homma-engine` package and not the top of the repository, which the launcher names when it is given the top, and which is for working on the engine itself.

Outside every workspace there is no pin to read. `homma search`, `homma read`, `homma more` and `homma diff` run there too, with the engine of a workspace you name once with `homma config set outside_workspace <path>`, an absolute path or one from `~`. That workspace serves the call: its settings hold, what is cut from a long answer is kept in its repository, and where its `[summary]` is on, a long prose file you read and a change you ask an abstract of go to its model. Put a flag of the command after it there, as in `homma search x --output json`. Until you name a workspace they stop and say so, and every other command of the engine needs one above you or one named by `HOMMA_ROOT`.

The manifest is the engine's as much as the launcher's, so the launcher reads its pin and rows from it and leaves every other key to the engine. Your own settings, the ones `homma workspace` reads and `outside_workspace`, sit in a file of their own that `homma config path` names, and a setting of that file written into the manifest is refused.

A launcher installed from a git branch looks at that branch at most once an hour and reinstalls itself where it has moved, and `HOMMA_NO_SELF_UPDATE` set turns that off. One installed from the registry stays as it is.

## License

> The project is licensed under the **Mozilla Public License 2.0**.

`SPDX-License-Identifier: MPL-2.0`

> You can check out the full license [here](https://github.com/orgrinrt/homma/blob/main/LICENSE)
