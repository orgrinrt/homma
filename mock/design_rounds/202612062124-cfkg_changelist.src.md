# src changelist

Descends from `202612062124-cfkg_changelist.doc.lock.md` and from the design `202612061520-q9u4` locked, whose first source half is closed. This changelist covers the second source half, the surface of a seat, with the sentences this round adds to the seat: the config table, the place types and the place writer, the layer's surface kinds, the guard, the layout, the printer, the write record, the verbs of `homma surface`, and the first half's code those sentences change.

The order: one commit takes down what `the-surface-half-and-for-the-source` section 2 and `the-surface-of-a-seat-revised` section 11 with its appended section list, with every reader they name, built by `cargo check` in `mock/` before it is committed; then each test of the second half's plan, `the-laws-as-tests-and-for-the-source` "The second half, as it now runs" and tests 29 to 36 of `the-surface-half-and-for-the-source`, committed failing and then the code that turns it. Test 35 and its code come before the commit in which homma's layer gains `surface_key` and `surface_value` (test 8). The tests of the second half keep the plan's numbers: test 4, the stop miss with no place, is dropped, and tests 5 to 24 are numbered as the first plan numbers them.

## DELETE: the in-place write, the settings merge and the agent hooks table as they stand

File: `mock/crates/homma-api/src/contained.rs`, `mock/crates/homma-api/src/agent_hooks.rs`, `mock/crates/homma-api/src/agent_nudges.rs`, `mock/crates/homma-api/src/lib.rs`, `mock/crates/homma-core/src/config.rs`, `mock/crates/homma-core/src/layers.rs`, `mock/crates/homma-engine/src/cmd/aggregate.rs`, `mock/crates/homma-engine/src/cmd/aggregate_settings.rs`, `mock/crates/homma-engine/src/cmd/aggregate_settings_tests.rs`, `mock/crates/homma-engine/src/cmd/aggregate_settings_shared_tests.rs`, `mock/crates/homma-engine/src/cmd/aggregate_tests.rs`, `mock/crates/homma-engine/src/cmd/aggregate_chains_tests.rs`, `mock/crates/homma-engine/src/cmd/agent.rs`, `mock/crates/homma-engine/src/cmd/declared.rs`, `mock/crates/homma-engine/src/cmd/declared_tests.rs`, `mock/crates/homma-engine/src/cmd/gates.rs`, `mock/crates/homma-engine/src/cmd/gates/tests.rs`, `mock/crates/homma-engine/src/cmd/aggregate_wrapper.rs`, `mock/crates/homma-engine/src/cmd/aggregate_registration_tests.rs`, `mock/crates/homma-engine/src/cmd/nudge/tests/wrappers.rs`, `mock/crates/homma-engine/tests/regen_writes_smoke.rs`

Verification: `Root::write` keeps its signature and is written again in the same commit, its callers untouched. `read_settings`, `write_settings` and `merge_settings` are gone with the helpers only they call (`is_aggregated_command`, `is_retired_aggregated_command`, `is_workspace_gate_command`, `is_declared_command`, `hook_file_named` and the entry's `to_json`), the merge in the regen of `cmd/agent.rs` that called them, `aggregate_settings_tests.rs` and `aggregate_settings_shared_tests.rs` whole, and every test of `aggregate_tests.rs`, `aggregate_chains_tests.rs` and `declared_tests.rs` that called the merge. `AgentHooks`, `AgentHook` and `InvalidAgentHooks` are written again in one commit with every reader of them, each reader keeping the accessors it calls, and their tests go. `cargo check --workspace --all-targets` in `mock/` passes on the commit.

## CREATE: the printer and the names only a row read builds

File: `mock/crates/homma-org/src/surface_keys/`, `mock/crates/homma-org/src/lib.rs`, `mock/crates/homma-org/tests/compile_fail.rs`, `mock/crates/homma-org/tests/compile_fail/`, `mock/crates/homma-org/tests/compile_pass/`

Verification: test 1. `Shown`, the printer's line type, is built from a key's levels, a row's place, a row's id, a place of the five, a form, a number, a flag, a count and the fixed words `text`, `items`, `secret`, `absent`, `produced`, `differs`, `missing`, `stale`, and from no text. `KeyLevels`, `RowPlace` and `RowId` are built only by the read of a row. A `KeyLevels` built from a text fails with E0277 beside a control taking one from a row read; `Default`, `Deserialize` and a `From` of a text on `Shown`, `KeyLevels`, `RowPlace`, `RowId` and `Writable` each fail beside its control.

## CREATE: the places, as the two types of who writes them

File: `mock/crates/homma-api/src/surface_keys.rs`, `mock/crates/homma-api/src/lib.rs`, `mock/crates/homma-api/tests/compile_fail.rs`, `mock/crates/homma-api/tests/compile_fail/`

Verification: test 2. `Reachable` holds `user_settings` and `project_settings`, `ByHand` holds `setup_env`, `env_dialog` and `account`. A `ByHand` place handed where the writer takes a `Reachable` one fails with E0308 beside the control `Reachable::UserSettings`.

## CREATE: a key the guard passed

File: `mock/crates/homma-org/src/surface_keys/`, `mock/crates/homma-org/tests/compile_fail/`

Verification: test 3. A `Writable` key built by hand fails with E0451, its field private, beside the value the guard returns.

## CHANGE: `Root::write` FROM a write in place TO the replacing write

File: `mock/crates/homma-api/src/contained.rs`, `mock/crates/homma-api/tests/`

Verification: test 5. The new file is `<name>.homma-new` beside the old, made after any leftover of that name is removed, flushed, renamed over the old with its mode, and the directory synced. The mode is kept and the inode is new; a failed rename leaves the old bytes; a leftover new file is replaced; a link inside the root is written at its target and one leading out refused; a missing directory under an existing parent is made and one under a missing parent refused.

## CREATE: `[surface]`

File: `mock/crates/homma-api/src/config/`, `mock/crates/homma-api/src/surface_keys.rs`, `mock/crates/homma-api/src/lib.rs`, `mock/crates/homma-core/src/config.rs`, `mock/crates/homma-core/src/layers.rs`, `mock/crates/homma-api/tests/`

Verification: test 6. `[surface]` reads `guarded`, `lists` and `blessing` and refuses any other key, `rows` among them.

## CHANGE: a hook row FROM no place TO the place it is registered in

File: `mock/crates/homma-api/src/agent_hooks.rs`, `mock/crates/homma-api/src/hooks.rs`, `mock/crates/homma-api/tests/`

Verification: test 7. A hook row reads `place`, `user` or `project`, with `args` and `handler` on the user place only and `repos` on the project place only, each refused where it does not belong.

## CHANGE: a refusal of the registry FROM its own words TO its kind, key, field and place, and homma's kinds FROM three names TO the layer

File: `mock/crates/homma-org/src/seats/`, `mock/crates/homma-org/tests/seats.rs`, `mock/crates/homma-org/tests/seats/`

Verification: test 35. A refusal of the registry carrying a written value is printed without it, by its kind, key, field and place, never by its `Debug`. Every kind homma's layer declares is a kind the comparison of folds, the reference check, the head check and the overlay check run over, the list read from the layer and the test generated from it. Committed before the layer gains the surface's kinds.

## CREATE: the surface's kinds in homma's layer

File: `mock/crates/homma-org/data/kinds.toml`, `mock/crates/homma-org/src/surface_keys/`, `mock/crates/homma-org/src/seats/`, `mock/crates/homma-org/tests/surface_keys.rs`, `mock/crates/homma-org/tests/fixtures/`

Verification: tests 8, 28. The layer adds `surface_key` and `surface_value`, the class's `values` and `lists`, and the seat's `answers`. Every row form is read into its types: each value field, none, two, `item_field` alone, a flag on a variable, a stop with no by-hand place, `seen_read` outside the key's places, a secret with a value field or with a place the generator reaches. A `surface_value` holding `produced` or `secret` is refused by name.

## CREATE: the guard

File: `mock/crates/homma-org/src/surface_keys/`, `mock/crates/homma-org/data/`, `mock/crates/homma-org/tests/`, `mock/crates/homma-engine/src/cli.rs`, `mock/crates/homma-engine/src/cmd/surface/`

Verification: test 9. Every default entry, and an added one, refuses a row under it, by levels and exactly; a variable by its name; a row beside each passes; `homma surface guarded` prints the whole list. The list is a data file of homma's naming the host version it was taken at.

## CREATE: the surface's families

File: `mock/crates/homma-org/src/seats/`, `mock/crates/homma-org/src/surface_keys/`, `mock/crates/homma-org/tests/composition_law.rs`, `mock/crates/homma-org/tests/surface_lists.rs`, `mock/crates/homma-org/Cargo.toml`

Verification: tests 10, 33, 34. The matrix is instantiated for the surface values over every value type and for the guarded lists with their deny side. Two answers of one seat at one key are refused naming the seat and the key; an answer whose value none of the clashing classes gives is refused naming the seat and the key, values compared as the family's value type compares them; both generated in the matrix for every value type, and the case that took such an answer replaced.

## CREATE: the layout of a write

File: `mock/crates/homma-org/src/surface_keys/`, `mock/crates/homma-org/tests/`

Verification: test 11. Every row times every place: the places the generator reaches hold the value, a by-hand place nothing but the `env` copy of a variable, a secret nowhere.

## CREATE: what is printed and what is not

File: `mock/crates/homma-org/src/surface_keys/`, `mock/crates/homma-engine/src/main.rs`, `mock/crates/homma-engine/src/cmd/surface/`, `mock/crates/homma-engine/tests/`

Verification: test 12. A sentinel text in a row and a secret's value set in the fixture's environment appear in no output of any verb in either format, nor in a registry refusal of a written value, a row file that does not parse, or a panic in a verb.

## CREATE: the place writer and the write record

File: `mock/crates/homma-engine/src/cmd/surface/`, `mock/crates/homma-engine/src/cmd/mod.rs`, `mock/crates/homma-engine/tests/`

Verification: tests 13, 14. Run in separate processes at once both land; every key not homma's, nested objects included, comes back unchanged; a file that is no JSON object is refused by path, line and column and left as it was; the lists are owned whole and a withdrawn line is gone; a user hook registration of homma's that no row gives is taken away and every other kept; a second run renames nothing. The record of the user settings lies in the home under the host's config directory and that of a clone's local settings under its common git directory; a key homma set that no row gives is taken away and named `stale` by `check` before; a key homma never set is never taken away.

## CREATE: `homma surface`

File: `mock/crates/homma-engine/src/cli.rs`, `mock/crates/homma-engine/src/cmd/mod.rs`, `mock/crates/homma-engine/src/cmd/surface/`, `mock/crates/homma-engine/src/cmd/agent.rs`, `mock/crates/homma-engine/src/cmd/aggregate.rs`, `mock/crates/homma-engine/src/cmd/seat/`, `mock/crates/homma-engine/tests/surface.rs`, `mock/crates/homma-engine/tests/surface_present.rs`, `mock/crates/homma-engine/tests/surface_check.rs`, `mock/crates/homma-engine/tests/support/`, `mock/crates/homma-engine/tests/fixtures/surface/`, `README.md`

Verification: tests 15 to 27. Twice equal on a fixture seat. Equal to the present writer's seat, one fixture a role, the lists compared as sets. Its fixture, `tests/fixtures/surface/`, is this repository's own and invented whole, with the user settings file a present chain would write for its one role written out by hand beside the rows, since a capture of a real seat is the data of a repository that uses this one and is shown there. The migration case over a seat the present chain wrote. It runs over that same fixture, the chain's file written into the home before the write, for the same reason. Every leaf traces. Drift over every key and place. Misses over every key of each miss value, ids stable over two runs, a produced row no `put` wrote a miss, a secret present and missing by name only. `changes` and `--check` over every route of the guard, every field of a user hook row and every field of a surface row, with no blessing configured too. `agent regen` and `surface write` in either order leave both. `put` writes a produced row and refuses any other row and a guarded key, never echoing the value. `unlisted` over a list of n keys with m rows, and a row whose key the list lacks. Two clones on one home bound to two seats: the second start's lines in force, exactly the keys the first's seat gave and its own does not taken away, the first clone's next verb printing its line, a start there restoring its own. A write with no binding: every key the records hold taken away and the records emptied, every other key unchanged. A start on a host newer than the guarded list's version prints its line once; an unlisted key is reported and nothing refused. The root `README.md` gains its `homma surface` row.

## CHANGE: a bind FROM refusing with no role and keeping the record when refused TO a session with no binding

File: `mock/crates/homma-engine/src/cmd/seat.rs`, `mock/crates/homma-engine/tests/seat.rs`

Verification: tests 29, 30. A bind that finds no role prints one line, exits 0 and removes a record there, and `may-dispatch` then refuses as for a session with no binding. Every refusal of `bind`, over a standing record, removes the record and exits 1: a layer that does not read, a file differing from the head, an untracked layer's table, a role no row answers, an empty variable and a clash.

## CHANGE: the digest FROM written only TO read first

File: `mock/crates/homma-engine/src/cmd/seat.rs`, `mock/crates/homma-org/src/seats/`, `mock/crates/homma-engine/tests/seat.rs`

Verification: test 31. Over unchanged files a verb prints no line; a changed description changes the digest and prints no line; a changed value prints the one line; a changed list file changes the digest.

## CHANGE: the ids of a seat and a role row FROM any name TO any name but `formed` and `any`

File: `mock/crates/homma-org/src/seats/`, `mock/crates/homma-org/tests/seats.rs`

Verification: test 32. A seat row and a role row whose id is `formed` or `any` are each refused by name in their own line, beside a row whose id only begins with either word, which passes.

## CHANGE: homma's reader of git FROM passing its caller's variables TO clearing them for a read that names its repository

File: `mock/crates/homma-core/src/release/git.rs`, `mock/crates/homma-core/src/release/git_tests.rs`, `mock/crates/homma-core/src/hooks/`, `mock/crates/homma-engine/tests/seat.rs`

Verification: test 36. The reader of git with `GIT_DIR`, `GIT_WORK_TREE` and `GIT_INDEX_FILE` set to another repository gives the same status, common directory and head copy as with none set, every variable `git rev-parse --local-env-vars` names cleared before each git it starts; `homma seat bind` run so binds the clone it names. The clearing is not put in `release::sh::run`: in a commit hook of a commit made with `git commit -a` and with `git commit <paths>`, the staged paths `homma hook run` matches entries against are those of the index the commit is made from.
