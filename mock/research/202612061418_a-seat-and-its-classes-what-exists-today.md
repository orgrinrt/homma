# A seat and its classes: what exists today, before the round that makes them rows

The gap between what round `202612061418-o6l4` owes and what the trunk and the content repository hold, read on 6 December 2026. Trunk read: `origin/dev` of this repository at `c6b6bea`. Every remote branch was listed by date: the newest is the surface key round's (`work/rw-06a-...`, 6 December, read and not merged here); `work/identity-lane-2` (23 November) carries a locked round, `202611231720`, on the git identity of internal trees, never landed on `dev` (section 6). Upstream mockspace read on its `origin/dev` at `12e1bfb` for the registry. The content repository read on its `main` as checked out. Each claim names the file and the function or lines it rests on.

holds for: this repository at `c6b6bea`; the content repository's cloud seat of either role; a desk seat only where said.

## 1. The seat beside the identity, the role and the staffing

There is no seat in this repository. The word appears nowhere in `mock/crates/*/src`. What a session is, as homma reads it, is spread over four things, none of them a row:

- The identity. `Identity` in `homma-api/src/config/identity.rs`: one `[org.<handle>]` table of the manifest, with `role`, `handle`, `aliases`, `staffed`, names, the git author and committer, `workspace`, `session`, `repos`. Read by serde from the manifest, checked across entries by `check_catalogue` (`homma-org/src/catalogue.rs`), resolved by handle or alias by `resolve` there. It is a person or an agent, not a running session: the design says so ("Identity is a configuration entry, never a running process", `homma-org/DESIGN.md.tmpl`, "The registry").
- The organisational role. `Role` in the same file: `King`, `Hand`, `Expert`, `General`, `Journeyman`, a closed enum, with `has_workspace` and `has_memory` decided by `matches!` over it. `OrgRegistry::in_role` (`homma-org/src/lib.rs`) filters by it; `RoleArg` (`homma-engine/src/cli.rs`, the enum above `OrgOp`) mirrors it for the command line; `role_word` (`cmd/identity.rs`) spells it into the identity index. The root design says the opposite of the code: "Nothing about the workspace homma was born in is compiled in, which is why layout, roles and record kinds are data rather than code" (`mock/DESIGN.md.tmpl`, "What it must be").
- The staffing. `Staffing` in the same file (`NoWorkspace`, `Mapped`, `Incomplete`, `Staffed`), worked out by `Identity::staffing` from the role and three fields; `stand_up` (`cmd/stand.rs`) refuses an identity that is not `Staffed`. Staffing answers whether an identity owns a workspace on disk. It says nothing about a session.
- The session's role. `SessionRole` in `homma-api/src/session.rs`: `Coordinator`, `Helper`, a closed enum with `ALL`, `word` and a `FromStr` that refuses any other word. `Session` there holds `role: Option<SessionRole>` and `place: Place`. Its only consumer is the rule corpus: `RuleMeta.roles: Vec<SessionRole>` (`homma-api/src/rule.rs`, the `roles` key, read in its parse), `Session::admits`, `same_role`.

Beside these, the offices: `Office` in `homma-api/src/catalogue.rs`, `[offices.<name>]` with `holder` and `counted`, checked by `check_catalogue` (a holder the catalogue holds, one office a person). An office is a standing job pinged by name. The manifest holds six.

So the seat today is the pair (session role, place) for the rules, and an identity for the definition a launch renders. Nothing binds a session to an identity: `Identity.session` pins one session id, and the lease (`homma-org/src/lease.rs`, `decide`) records which session holds an identity, both by a session id given on the command line.

## 2. What `homma identity` does

`cmd/identity.rs`, with the verbs in `cli.rs`:

- `render [<name>...]`: `render_into` loads the personas, refuses a persona and an identity of one name (`refuse_collisions`), and has `character::render` write each identity's definition from its `character.md` in the hands place: front matter, the character body verbatim, the standing discipline, the memory list.
- `launch <name>`: `launch` renders that one, then replaces the process with `claude --agent <name>` in the workspace root (`launch_command`; `HOMMA_CLAUDE` names another program).
- `index`: `write_index` writes every agent address with handle and organisational role to `[paths] identities`.
- `match <address>`: `match_line`, through `OrgRegistry::agent_at`, the plus tag stripped (`normalise`).
- `lease take|renew|release|show`: the lease of section 1.

Every one of them is about an identity. None knows a seat, a class, or which session runs where.

## 3. Where coordinator-or-helper is a closed choice

In this repository:

- `SessionRole` (`homma-api/src/session.rs`), its `ALL` of two, `word`, `FromStr` and `UnknownWord` for "a role".
- `role_file` there: `.config/<workspace name>/role` under the home directory, one word, read by `resolve_session` (`homma-engine/src/cmd/rules.rs`); a file holding any other word is refused.
- `SessionArgs.role: Option<SessionRole>` (`cli.rs`, the `--role` option of `rules render` and `rules load`).
- `RuleMeta.roles` (`homma-api/src/rule.rs`) and `Session::admits` with `same_role` (`session.rs`).
- `role_word` and the loop over `[None, Some(Coordinator), Some(Helper)]` in `cmd/rules.rs` (the report of what each role loads).
- The tests that name the two: `homma-api/tests/session.rs`, `homma-api/tests/rule_meta.rs`, `homma-org/tests/rules_corpus.rs`.
- `mock/DESIGN.md.tmpl`, "The rule corpus": "`roles` is a list of `coordinator` and `helper`".

In the content repository, the same two words, written in each program that needs them:

- `.shared/scripts/remote/container-config`, lines 94 to 99: the role from `BOOTSTRAP_ROLE`, else the role file, else `helper`; any other word exits 2.
- `.shared/envs/kaski-helper.sh`: the role baked into the pasted copy as a literal, printed per role by `setup-script`.
- `tools/toolbox/tools.tsv`, the `who` column: `coordinator`, `helper` or `both` on each of 149 rows.

`Place` (`Cloud`, `Local`) is a closed enum as well, read from the cloud variable by `Place::from_cloud_var`. It is a reading of the machine and not a choice made of a session; it is listed here because the settled intent that opened the kinds a seat can hold to rows named the place beside the roles as a scope the code already has.

## 4. What is summed today, and what clashes in silence

Summed:

- The permission lists. `container-config`'s `permissions` merges `permissions.json` for every role and `permissions-coordinator.json` for the coordinator, plus an allow line per toolbox row for the role, into `permissions.allow` and `permissions.deny` of the user settings, each list made unique. A line in both an allow and a deny list is left in both; the product's own reading makes the deny win.
- The rule cards: every card whose `roles` is empty or names the session's role, and whose `where` fits (`Session::admits`).
- The agent hook registrations: `homma agent regen` gathers the members' rows and the manifest's into the project's local settings (`cmd/aggregate_settings.rs`, `merge_settings`).

Clashing in silence:

- `container-config`'s `effort`: for the coordinator only, `.effortLevel = "medium" | .model = "opus"` overwrites whatever the file held. A helper's value is whatever its session was started with. No row says either; a value set in the app is overwritten for one role and kept for the other.
- Every `rewrite` of `container-config` is a `jq` merge where the right side wins, and four programs write the user settings file (the surface key round's note, section "The five places"). Two writers of one key do not meet: the last one wins and nothing says so.
- A persona and an identity of one name: refused (`refuse_collisions`). That is the one clash checked.
- Nothing checks which personas a session may dispatch: every generated agent file under `.claude/agents/` is offered to every session.

## 5. What is missing

- A seat: a standing row a session is bound to, naming what it is given.
- A class: a row a seat lists, giving values, offers and agent facets, summed with others.
- A role as a row: `coordinator` and `helper` are words in code.
- A layer of kinds homma ships. None exists on `dev`. The surface key round (on its branch) declares one for `surface_key`, read through upstream mockspace's registry crate; this repository does not depend on that crate on `dev`.
- A composition law and a check that runs before a session starts.
- Any relation between an identity and what a session is given. The identity side is generated (the definition) and the session side is generated (the settings, by the content repository's script), by two programs from two sources.
- A bound on dispatch: which sub-agent types a session may start.

## 6. What stands against a settled intent

The intents are the content repository's, stated here as this round reads them and quoted nowhere.

- The closed `SessionRole` against the intent that the kinds a seat can hold are an open set declared as rows, with the closed coordinator-or-helper choice in homma removed (settled 1 December, among an open set, a fixed set of six, and a fixed set of four).
- The role written in a file and in the setup script against the intent that a session's role is set for it in the local overlay of the manifest, a variable overriding it, and that roles are content a workspace defines (25 November).
- The coordinator's model and effort written by a script's literal against the intent that no value of setup or start lives anywhere but the config (1 December).
- Two generations of one session (the identity's definition here, the settings in the content repository) against the intent that a seat's classes are generated into a main-thread agent of its own with the identity side tied into the same generation (4 December).
- Every persona offered to every session against the intent that a sub-agent type is a class with no seat, and that which classes a seat may dispatch is said on the seat's classes (4 December).
- `Role` as a closed enum stands against the root design's sentence quoted in section 1, while `homma-api`'s design, "The catalogue", calls the five roles "homma's vocabulary and fixed here". The code follows the crate's design; the two designs disagree with each other. No settled intent names the organisational roles, and this round leaves them as they are.

The locked round on `work/identity-lane-2` (`202611231720`, topic "session-identity-on-internal-trees") designs `homma identity git-config`, the include file that gives an internal tree's commits an agent author and a coordinator committer, from the catalogue. It is not on `dev` and this round does not take it in; where a seat names an identity, that verb is what would write the identity's git side.
