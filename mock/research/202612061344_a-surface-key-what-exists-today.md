# A surface key: what exists today, before the round that makes it one row

The gap between what the round owes and what the trunk and the content repository hold, read on 6 December 2026. Trunk read: `origin/dev` of this repository at `c6b6bea`; every remote branch listed by date, none newer than 1 December, none carrying a surface key or a settings generator. Upstream mockspace read on its `origin/dev` at `12e1bfb` for the registry. The content repository read on its `main` as checked out. Each claim below names the file and the function or the lines it rests on; a claim marked "not opened" rests on a name alone.

holds for: the seat of a cloud container whose role file reads `coordinator`, the cloud flag set; a helper's seat differs only where said.

## 1. The things the round builds, and what stands for each today

### The row

Nothing is a row. A key with a position lives in one of three tables of `.shared/scripts/remote/defaults.toml`, by where it is written rather than by what it is:

- `[container_env]`, 18 keys: a variable, written into the `env` block of the user settings file.
- `[container_settings]`, 18 keys: a settings key, written at the path its name spells, levels joined by a double underscore (`attribution__sessionUrl`), typed by its spelling.
- `[host_env]`, 4 keys: a variable only the cloud environment's own settings page can carry; written nowhere, compared by `host-env-drift`.

A fourth source holds one key: `.shared/configs/claude-overlay.json`, read by `config-apply`, one object a settings layer; it holds `user.enabledPlugins.cc-plugin-privacy@builtin = false`, the same key `container-config` also writes in code.

A fifth source is code: `container-config` writes keys whose values are literals in its own functions (section 2).

### Its fields

- The value: a TOML scalar of the table. Its type is not declared; `container-config`'s `container_settings` reads it from the spelling (`true`/`false` a boolean, digits a number, `<empty>` the empty string, the rest a string). A variable's value is always text.
- Its type: not held. The spelling convention above stands for it.
- The places: implied by the table, one place a table. No row says it lies in more than one.
- The writer of each place: implied by the table and the program that reads it. Not held.
- Where a probe saw it read: not held. The probe of 5 December read 40 keys in one hosted session and saw two read (`attribution.sessionUrl` at a running session, `skillListingMaxDescChars` at a skill listing after a start or a compaction), one partly (`CLAUDE_CODE_DISABLE_CLAUDE_API_SKILL`, an absence with no before and after), 37 written and not shown read; the four `[host_env]` keys unset in the session and not shown. The probe's record is a report in the content repository and no row points at it.
- The miss rule: not held. `host-env-drift` prints one line at a start when a `[host_env]` key differs; nothing stops a session on any miss.
- The reason: a comment above the key, free prose.

### The five places a key can lie

Established from the stated shape of the row and the probe's record. Each with its writer today:

1. The seat's user settings, the `settings.json` under `CLAUDE_CONFIG_DIR`, else `~/.claude`. Written today by four programs, each reading the file and writing it whole: the setup script pasted into the environment (`.shared/envs/kaski-helper.sh`, the `jq` merge at lines 106 to 110: allow lines, two `SessionStart` hooks, one `PreToolUse` hook, and `env.CLAUDE_CODE_DISABLE_AUTO_MEMORY`); `container-config settings` and `container-config hooks` (section 2); `config-apply`, both its overlay run and its `set` subcommand, through which `rules-load` writes `claudeMdExcludes` and `skills-load` writes `skillOverrides`; and the product itself (a plugin switch, a model chosen in the app). The live file on this container also holds hook entries `container-config` does not write (two `Stop`, two `PostToolUseFailure`, four `PostToolUse`, four `PreToolUse` entries against its one, one, three and three); their writer was not established.
2. The project settings, the `.claude/settings.local.json` of the clone a session opens in, and the shared `.claude/settings.json` beside it. The local file is written by `homma agent regen` (`cmd/aggregate_settings.rs`, `merge_settings`, lines 61 to 119: hook registrations only) and may be written by `config-apply`'s `local` layer (empty in the overlay today). The shared file is hand-written; `merge_settings` only sweeps its own old registrations out of it, and `config-apply`'s `project` layer may write it (empty today). No surface key is written into either.
3. The setup environment, the script field of the cloud environment. Its writer is the person who pastes it; its text is `.shared/envs/kaski-helper.sh`, printed per role by `setup-script`. A variable exported there reaches the setup's own processes, not a session.
4. The cloud environment's variables, set in its settings dialog. Writer: the person alone. `[host_env]` lists four of them; `host-env-drift` compares them with the session's process environment.
5. The account, the settings of the account a session runs under on the vendor's site. Writer: the person alone. Nothing lists a key of this place today.

### The writer of each place

No single writer for any place. The user settings file has four programs and the product writing it, and no lock: two programs reading it at once lose one's write. The project's local file has one writer of homma's, and `config-apply` able to write it too.

### The miss rule

Absent. A session starts whatever is missing. `session-standup` prints `host-env-drift`'s line where it differs and goes on.

### Atomic writing

- `container-config`: atomic. `rewrite` writes through `json_query` into a new file beside the settings file and renames it over it with the old mode (`replace_file`), only when the result parsed and is not empty.
- `config-apply`: atomic by the same shape (its header, lines 15 to 18).
- The setup script: writes `$s.new` and moves it over, with no mode kept and no check that the result is whole beyond `jq`'s exit.
- `homma agent regen`: not atomic. `write_settings` calls `Root::write` (`homma-api/src/contained.rs`, lines 186 to 189), which is `std::fs::write` followed by a containment proof: a reader meanwhile can see a half-written file, and a short write leaves one.
- None of them holds a lock against another.

### The refusal of a permission, sandbox or hook-registration key

Absent. Nothing refuses anything. `container-config`'s `permissions` merges `permissions.json`, `permissions-coordinator.json` for the `coordinator` role, and an allow line set generated from `tools/toolbox/tools.tsv` (`toolbox_allows`) into `permissions.allow` and `permissions.deny`; `cloud_settings` and `register_clone_hook` write hook registrations from lists in its own code. A surface table could carry a key under `permissions` or `hooks` today and `container_settings` would write it at its path.

### Printable names and non-string values

`homma-key --find <word>` prints keys with their values and comments, strings included. No printer of the surface exists. The probe compared values without printing them; nothing else holds that discipline.

## 2. What `container-config` writes today on a seat of the `coordinator` role, key by key

Names and types only; numbers and booleans shown.

`settings` half, written into the user settings file:

- `permissions.allow`, array of strings: the union of the two permission files' allows and the generated toolbox allows, every path rewritten to the container's root.
- `permissions.deny`, array of strings: the union of the two files' denies.
- `enabledPlugins."cc-plugin-privacy@builtin"`, boolean `false`, a literal in `cloud_settings`.
- `env.CLAUSE_CLOUD`, string (spelled `1`), a literal in `cloud_settings`.
- `env.CLAUDE_CODE_SIMPLE_SYSTEM_PROMPT`, string (spelled `1`), a literal in `lean_prompt`.
- `env.CLAUDE_CODE_SUBAGENT_PROMPT_CACHE_TTL`, string, a literal in `prompt_cache`.
- `env.CLAUDE_CODE_IDLE_COMPACT_MIN_TOKENS`, string spelling the number 250000, computed in `idle_compaction` as `self_compact.window_tokens` (1000000) times `self_compact.band_floor_pct` (25) over 100.
- `env.CLAUDE_AUTOCOMPACT_PCT_OVERRIDE` and `env.SELF_COMPACT_SEAMS`: taken out, in `compaction`.
- One `env` entry for each of the 18 keys of `[container_env]`, each a string: `CLAUDE_CODE_SKIP_PLUGIN_MCP_SERVERS` (1), `CLAUDE_CODE_DISABLE_GIT_INSTRUCTIONS` (1), `CLAUDE_CODE_SILENT_TURN_REMINDER` (0), `CLAUDE_CODE_TODO_REMINDER_MODE` (text), `CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS` (3), `CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH` (1), `CLAUDE_CODE_GLOB_NO_IGNORE` (spelled false), `CLAUDE_CODE_AUTO_COMPACT_WINDOW` (text), `ENABLE_PROMPT_CACHING_1H` (1), `CLAUDE_CODE_DISABLE_AGENT_PROGRESS_SUMMARIES` (1), `CLAUDE_CODE_DISABLE_ADVISOR_TOOL` (1), `CLAUDE_CODE_FILE_READ_MAX_OUTPUT_TOKENS` (20000), `MAX_MCP_OUTPUT_TOKENS` (15000), `MCP_TOOL_TIMEOUT` (600000), `CLAUDE_CODE_GLOB_TIMEOUT_SECONDS` (60), `CLAUDE_CODE_DISABLE_CLAUDE_API_SKILL` (1), `CLAUDE_CODE_DISABLE_CLAUDE_CODE_SKILL` (1), `CLAUDE_CODE_DISABLE_AUTO_MEMORY` (0).
- One key for each of the 18 keys of `[container_settings]`: `syncClaudeAiPlugins` boolean false, `syncClaudeAiSkills` boolean false, `disableClaudeAiConnectors` boolean true, `includeGitInstructions` boolean false, `attribution.commit` string, `attribution.pr` string, `attribution.sessionUrl` boolean false, `feedbackDrafts` string, `skillListingMaxDescChars` number 240, `bashOutputMaxChars` number 16000, `totalTokensReminder` string, `totalTokensReminderAfterUserTurn` boolean false, `promptSuggestionEnabled` boolean false, `spinnerTipsEnabled` boolean false, `awaySummaryEnabled` boolean false, `feedbackSurveyRate` number 0, `todoFeatureEnabled` boolean false, `autoDreamEnabled` boolean false.
- `allowedMcpServers`, array of two objects each with one string field `serverName`, the list a literal array `MCP_SERVERS` in the script.
- `effortLevel`, string, and `model`, string: the `coordinator` role only, literals in `effort`.
- `hooks.SessionStart`: the git identity, `config-apply` behind `nested-run`, `rules-load` behind `nested-run` on `startup|resume|clear`.
- `hooks.PreCompact`: `rules-load` behind `nested-run`.
- `hooks.PostToolUse`: on `Bash`, `rules-load` when the worktrees changed; on the add-repo and register-root tools, `attach-standup`.
- `hooks.PreToolUse`: the stand-up gate, with no matcher.

`settings` half, outside the settings file: a block putting `~/.local/bin` and `~/.cargo/bin` on the path at the top of `~/.bashrc` and `~/.profile`.

`hooks` half, into the user settings file, once the clone is pulled: `PreToolUse` on `Bash`, the identity guard; `PreToolUse` on `Agent|Bash`, the saturation guard; `SessionStart` on `compact`, `compacted`; `InstructionsLoaded`, the load log, async with a timeout of 30; `Stop`, the wake's stop hook, with `asyncRewake` true and a timeout of 86400; `PostToolUse` on `Bash`, the drop hook; `PostToolUseFailure` on `Bash`, the drop hook; `PermissionDenied`, the drop hook. Outside the settings file: the clone's git hooks registered with git-shook.

`cargo` half: takes five retired keys out of the user cargo config; writes no settings key.

A helper's seat differs by: no `permissions-coordinator.json`, no `effortLevel` or `model`, the toolbox allows of the helper's rows, and the wake hook's `--role` argument.

## 3. What is missing

- A row kind with typed fields, and a source of rows read through the registry. This repository has no dependency on upstream mockspace's registry; its only use of mockspace is `mockspace-template` and `mockspace-config` (`homma-core/Cargo.toml`, `homma-org/Cargo.toml`).
- One writer for each reachable place, with one atomic write under a lock.
- The writer of the place outside the workspace root: `Root` is contained to the workspace, and the user settings file is not under it.
- The miss rule and its stop, the drift check over every key and place, the printer, the refusal of the three key classes, the change list a commit carries.
- A proof that a generated seat equals today's.

## 4. What the present generators do that nothing asks for, and what stands against a stated intent

Against the intent that every value comes from the config:

- `container-config` holds values in code: `env.CLAUSE_CLOUD`, `env.CLAUDE_CODE_SIMPLE_SYSTEM_PROMPT`, `env.CLAUDE_CODE_SUBAGENT_PROMPT_CACHE_TTL`, `enabledPlugins."cc-plugin-privacy@builtin"`, `allowedMcpServers`, `effortLevel`, `model`, the two keys it takes out.
- The setup script holds `env.CLAUDE_CODE_DISABLE_AUTO_MEMORY` in its own text, a second definition of a `[container_env]` key.
- `enabledPlugins."cc-plugin-privacy@builtin"` is defined twice, in `container-config` and in the overlay.

Against the intent that each place has one writer: the user settings file has four writers of ours and the product (section 1).

Against the intent that the row widens the tables the present generator reads: nothing yet. The three tables and the overlay are what is widened; a reading that they are replaced is not carried.

Done with no stated intent found in the code's own comments (the comments were read; no further search): the hour of prompt cache for sub-agents cites a measurement and no decision; the `PostToolUse` run of `rules-load` after a worktree change cites a mechanism and no decision.

## 5. Where the work lies, against where it was said to lie

- `cmd/config.rs` is `homma repo config`: it compares and places the shared tool configs of member repositories (`deny.toml`, `rustfmt.toml` and the like, from `.shared/configs/`). It reads and writes no settings key and no place of a surface key (its module comment, lines 6 to 17; `collect`, `init`). It is not extended by this work.
- `cmd/aggregate_settings.rs` is the writer of the project's local settings file, and is widened: the file it writes is one of the five places.
- The generator that writes the user settings file today is a script of the content repository, `container-config`, and its settings half is what this work replaces with a verb of this repository; its `hooks` half's git-shook registration and its `cargo` half are not surface keys and are not touched.
- The row kind lies in this repository's own set of kinds, not in upstream mockspace: a mockspace has no settings of a seat to hold.
