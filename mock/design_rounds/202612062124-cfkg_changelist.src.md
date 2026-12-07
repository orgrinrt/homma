# src changelist

Descends from `202612062124-cfkg_changelist.doc.lock.md` and from the design `202612061520-q9u4` locked, whose first source half is closed. This changelist covers the second source half, the surface of a seat, with the sentences this round adds to the seat: the config table, the place types and the place writer, the layer's surface kinds, the guard, the layout, the printer, the write record, the verbs of `homma surface`, and the first half's code those sentences change.

The order: one commit takes down what `the-surface-half-and-for-the-source` section 2 and `the-surface-of-a-seat-revised` section 11 with its appended section list, with every reader they name, built by `cargo check` in `mock/` before it is committed; then each test of the second half's plan, `the-laws-as-tests-and-for-the-source` "The second half, as it now runs" and tests 29 to 36 of `the-surface-half-and-for-the-source`, committed failing and then the code that turns it. Test 35 and its code come before the commit in which homma's layer gains `surface_key` and `surface_value` (test 8). The tests of the second half keep the plan's numbers: test 4, the stop miss with no place, is dropped, and tests 5 to 24 are numbered as the first plan numbers them.

Not built, or built short of the design's words, each said at its entry: test 21 (`changes` and `--check`), test 27 (a start on a host newer than the guarded list's version), and the allow lines made for verbs are not built; `unlisted` counts the vendor's keys no row names and does not name them; `check` counts a stale key whose row is gone and does not name it.

## DELETE: the in-place write, the settings merge and the agent hooks table as they stand

File: `mock/crates/homma-api/src/contained.rs`, `mock/crates/homma-api/src/agent_hooks.rs`, `mock/crates/homma-core/src/config.rs`, `mock/crates/homma-engine/src/cmd/aggregate.rs`, `mock/crates/homma-engine/src/cmd/aggregate_settings.rs`, `mock/crates/homma-engine/src/cmd/aggregate_settings_tests.rs`, `mock/crates/homma-engine/src/cmd/aggregate_settings_shared_tests.rs`, `mock/crates/homma-engine/src/cmd/aggregate_tests.rs`, `mock/crates/homma-engine/src/cmd/aggregate_chains_tests.rs`, `mock/crates/homma-engine/src/cmd/agent.rs`, `mock/crates/homma-engine/src/cmd/declared.rs`, `mock/crates/homma-engine/src/cmd/declared_tests.rs`, `mock/crates/homma-engine/src/cmd/gates.rs`, `mock/crates/homma-engine/src/cmd/gates/tests.rs`, `mock/crates/homma-engine/src/cmd/aggregate_wrapper.rs`, `mock/crates/homma-engine/src/cmd/aggregate_registration_tests.rs`, `mock/crates/homma-engine/src/cmd/nudge/tests/wrappers.rs`, `mock/crates/homma-engine/tests/regen_writes_smoke.rs`

Verification: `Root::write` keeps its signature and is written again in the same commit, its callers untouched. `read_settings`, `write_settings` and `merge_settings` are gone with the helpers only they call (`is_aggregated_command`, `is_retired_aggregated_command`, `is_workspace_gate_command`, `is_declared_command`, `hook_file_named` and the entry's `to_json`), the merge in the regen of `cmd/agent.rs` that called them, `aggregate_settings_tests.rs` and `aggregate_settings_shared_tests.rs` whole, and every test of `aggregate_tests.rs`, `aggregate_chains_tests.rs` and `declared_tests.rs` that called the merge. `AgentHooks`, `AgentHook` and `InvalidAgentHooks` are written again in one commit with every reader of them, each reader keeping the accessors it calls, and their tests go; `homma-api/src/agent_nudges.rs`, the re-export in `homma-api/src/lib.rs` and `homma-core/src/layers.rs` read them through the accessors kept and are unchanged by it. `cargo check --workspace --all-targets` in `mock/` passes on the commit.

## CREATE: the printer and the names only a row read builds

File: `mock/crates/homma-org/src/surface_keys/mod.rs`, `mock/crates/homma-org/src/surface_keys/names.rs`, `mock/crates/homma-org/src/surface_keys/shown.rs`, `mock/crates/homma-org/src/seats/load.rs`, `mock/crates/homma-org/src/seats/rows.rs`, `mock/crates/homma-org/src/lib.rs`, `mock/crates/homma-org/tests/compile_fail.rs`, `mock/crates/homma-org/tests/compile_fail/`, `mock/crates/homma-org/tests/compile_pass/a_row_read_gives_the_names_a_line_is_built_from.rs`, `mock/crates/homma-org/tests/compile_pass/a_line_takes_homma_s_own_sentences_and_marks.rs`, `mock/crates/homma-engine/src/cmd/surface/mod.rs`, `mock/crates/homma-engine/src/cmd/surface/check.rs`, `mock/crates/homma-engine/src/cmd/surface/put.rs`, `mock/crates/homma-engine/src/cmd/surface/unlisted.rs`

Verification: test 1. `Shown`, the printer's line type, is built from a key's levels, a row's place, a row's id, a place of the five, a form, a number, a flag, a count and the fixed words `text`, `items`, `secret`, `absent`, `produced`, `differs`, `missing`, `stale`, and from no text. `KeyLevels`, `RowPlace` and `RowId` are built only by the read of a row. A `KeyLevels` built from a text fails with E0277 beside a control taking one from a row read; `Default`, `Deserialize` and a `From` of a text on `Shown`, `KeyLevels`, `RowPlace`, `RowId` and `Writable` each fail beside its control. The sentences and the marks of punctuation a line carries are `Said` and `Mark`, each a closed set of constants of homma's own with a private field, the host version of homma's guarded list among the sentences: a text handed to `said`, `open` or `close` fails with E0308 and one built by hand with E0423, beside the control (`a_printed_sentence_made_from_a_text.rs`, `a_printed_sentence_built_by_hand.rs`).

## CREATE: the places, as the two types of who writes them

File: `mock/crates/homma-api/src/surface_keys.rs`, `mock/crates/homma-api/src/lib.rs`, `mock/crates/homma-api/tests/compile_fail.rs`, `mock/crates/homma-api/tests/compile_fail/places/`, `mock/crates/homma-api/tests/compile_pass/a_reachable_place_handed_to_the_writer.rs`

Verification: test 2. `Reachable` holds `user_settings` and `project_settings`, `ByHand` holds `setup_env`, `env_dialog` and `account`. A `ByHand` place handed where the writer takes a `Reachable` one fails with E0308 beside the control `Reachable::UserSettings`.

## CREATE: a key the guard passed

File: `mock/crates/homma-org/src/surface_keys/guard.rs`, `mock/crates/homma-org/src/surface_keys/mod.rs`, `mock/crates/homma-org/tests/compile_fail.rs`, `mock/crates/homma-org/tests/compile_fail/a_writable_key_built_by_hand.rs`, `mock/crates/homma-org/tests/compile_pass/the_guard_gives_a_writable_key.rs`

Verification: test 3. A `Writable` key built by hand fails with E0451, its field private, beside the value the guard returns.

## CHANGE: `Root::write` FROM a write in place TO the replacing write

File: `mock/crates/homma-api/src/contained.rs`, `mock/crates/homma-api/tests/root_write.rs`

Verification: test 5. The new file is `<name>.homma-new` beside the old, made after any leftover of that name is removed, flushed, renamed over the old with its mode, and the directory synced. The mode is kept and the inode is new; a failed rename leaves the old bytes; a leftover new file is replaced; a link inside the root is written at its target and one leading out refused; a missing directory under an existing parent is made and one under a missing parent refused.

## CREATE: `[surface]`

File: `mock/crates/homma-api/src/config/mod.rs`, `mock/crates/homma-api/src/config/surface.rs`, `mock/crates/homma-api/src/lib.rs`, `mock/crates/homma-core/src/config.rs`, `mock/crates/homma-api/tests/surface_table.rs`

Verification: test 6. `[surface]` reads `guarded`, `lists` and `blessing` and refuses any other key, `rows` among them. Each entry of `guarded` is read into `AddedEntry`, which only that read makes, and an entry with no level is refused.

## CHANGE: a hook row FROM no place TO the place it is registered in

File: `mock/crates/homma-api/src/agent_hooks.rs`, `mock/crates/homma-api/src/lib.rs`, `mock/crates/homma-core/src/config/keys_tests.rs`, `mock/crates/homma-engine/src/cmd/declared.rs`, `mock/crates/homma-api/tests/agent_hook_place.rs`

Verification: test 7. A hook row reads `place`, `user` or `project`, with `args` and `handler` on the user place only and `repos` on the project place only, each refused where it does not belong.

## CHANGE: a refusal of the registry FROM its own words TO its kind, key, field and place, and homma's kinds FROM three names TO the layer

File: `mock/crates/homma-org/src/seats/fields.rs`, `mock/crates/homma-org/src/seats/load.rs`, `mock/crates/homma-org/src/seats/mod.rs`, `mock/crates/homma-org/src/seats/refused.rs`, `mock/crates/homma-org/tests/seats.rs`, `mock/crates/homma-org/tests/seats/head.rs`, `mock/crates/homma-org/tests/seats/layer_kinds.rs`

Verification: test 35. A refusal of the registry carrying a written value is printed without it, by its kind, key, field and place, never by its `Debug`. Every kind homma's layer declares is a kind the comparison of folds, the reference check, the head check and the overlay check run over, the list read from the layer and the test generated from it. Committed before the layer gains the surface's kinds.

## CREATE: the surface's kinds in homma's layer

File: `mock/crates/homma-org/data/kinds.toml`, `mock/crates/homma-org/src/surface_keys/mod.rs`, `mock/crates/homma-org/src/surface_keys/read.rs`, `mock/crates/homma-org/src/surface_keys/value.rs`, `mock/crates/homma-org/src/seats/content.rs`, `mock/crates/homma-org/src/seats/load.rs`, `mock/crates/homma-org/src/seats/mod.rs`, `mock/crates/homma-org/src/seats/rows.rs`, `mock/crates/homma-api/src/surface_keys.rs`, `mock/crates/homma-api/src/lib.rs`, `mock/crates/homma-org/tests/seats.rs`, `mock/crates/homma-org/tests/surface_keys.rs`

Verification: tests 8, 28. The layer adds `surface_key` and `surface_value`, the class's `values` and `lists`, and the seat's `answers`. Every row form is read into its types: each value field, none, two, `item_field` alone, a flag on a variable, a stop with no by-hand place, `seen_read` outside the key's places, a secret with a value field or with a place the generator reaches, a `key` with no level, and a variable whose `key` names more than one. A `surface_value` holding `produced` or `secret` is refused by name.

## CREATE: the guard

File: `mock/crates/homma-org/src/surface_keys/guard.rs`, `mock/crates/homma-org/src/surface_keys/shown.rs`, `mock/crates/homma-org/src/surface_keys/mod.rs`, `mock/crates/homma-org/data/guarded.toml`, `mock/crates/homma-org/tests/surface_guard.rs`, `mock/crates/homma-engine/src/cli.rs`, `mock/crates/homma-engine/src/cmd/mod.rs`, `mock/crates/homma-engine/src/cmd/surface/mod.rs`, `mock/crates/homma-engine/src/cmd/tools/groups_tests.rs`, `mock/crates/homma-engine/tests/surface.rs`, `README.md`, `mock/crates/homma-org/src/surface_keys/lists.rs`, `mock/crates/homma-org/src/seats/content.rs`, `mock/crates/homma-org/src/seats/load.rs`, `mock/crates/homma-org/tests/surface_lists.rs`, `mock/crates/homma-engine/src/cmd/seat.rs`, `mock/crates/homma-api/src/config/surface.rs`, `mock/crates/homma-api/src/lib.rs`, `mock/crates/homma-org/tests/compile_fail.rs`, `mock/crates/homma-org/tests/compile_fail/a_guard_entry_made_from_a_text.rs`, `mock/crates/homma-org/tests/compile_fail/guard_entries_added_from_a_text.rs`, `mock/crates/homma-org/tests/compile_fail/an_added_guard_entry_built_by_hand.rs`, `mock/crates/homma-org/tests/compile_pass/the_config_read_adds_guard_entries.rs`

Verification: test 9. Every default entry, and an added one, refuses a row under it, by levels and exactly; a variable by its name; a row beside each passes; `homma surface guarded` prints the whole list. The list is a data file of homma's naming the host version it was taken at. The root `README.md` gains its `homma surface` row here. A setting row whose key lies under `env`, where the user settings hold the variables, is refused as lying under `env`, for every guarded variable, for `env` itself and beside a variable row of the same name. A guarded list is read under the guard of the content repository, homma's list and the entries `[surface] guarded` adds, and a key of it that lies under no entry is refused by the file and its levels. A guard entry is made only by the read of homma's list and of `[surface] guarded`: one made from a text fails with E0624, bare levels of text handed to `with_added` with E0308, and an `AddedEntry` built by hand with E0423 and by default with E0599, beside the control taking the entries from the read of `[surface]`.

## CREATE: the surface's families

File: `mock/crates/homma-org/src/seats/families.rs`, `mock/crates/homma-org/src/seats/compose.rs`, `mock/crates/homma-org/src/seats/check.rs`, `mock/crates/homma-org/src/seats/clash.rs`, `mock/crates/homma-org/src/seats/mod.rs`, `mock/crates/homma-org/src/surface_keys/mod.rs`, `mock/crates/homma-org/src/surface_keys/value.rs`, `mock/crates/homma-org/tests/composition_law.rs`, `mock/crates/homma-org/tests/seats/check.rs`, `mock/crates/homma-org/tests/surface_lists.rs`, `mock/crates/homma-org/Cargo.toml`

Verification: tests 10, 33, 34. The matrix is instantiated for the surface values over every value type and for the guarded lists with their deny side. Each keyed family of the list carries a key and three values, every two different, a flag's third of another type since a flag has two values. Two answers of one seat at one key are refused, whatever the classes give there, and neither is taken (`KeyedRefusal::TwoAnswers`); an answer whose value none of the clashing classes gives is refused (`KeyedRefusal::AnswerNoClassGives`), values compared as the family's value type compares them; both are in the matrix for every value type, over two and three classes in every order, and the case that took such an answer with no class it came from is replaced by them. The check names the seat and the key in each line and prints no value, held by `tests/seats/check.rs` over every value type of a surface value with a control that one answer of what a class gives is taken.

## CREATE: the layout of a write

File: `mock/crates/homma-org/src/surface_keys/layout.rs`, `mock/crates/homma-org/src/surface_keys/mod.rs`, `mock/crates/homma-org/tests/surface_layout.rs`

Verification: test 11. Every row times every place: the places the generator reaches hold the value, a by-hand place nothing but the `env` copy of a variable, a secret nowhere.

## CREATE: what is printed and what is not

File: `mock/crates/homma-org/src/surface_keys/mod.rs`, `mock/crates/homma-org/src/surface_keys/names.rs`, `mock/crates/homma-org/src/surface_keys/shown.rs`, `mock/crates/homma-org/src/surface_keys/layout.rs`, `mock/crates/homma-org/src/seats/refused.rs`, `mock/crates/homma-engine/src/main.rs`, `mock/crates/homma-engine/src/panicked.rs`, `mock/crates/homma-engine/src/panicked_tests.rs`, `mock/crates/homma-engine/src/cli.rs`, `mock/crates/homma-engine/src/cmd/mod.rs`, `mock/crates/homma-engine/src/cmd/surface/mod.rs`, `mock/crates/homma-engine/tests/surface_printed.rs`

Verification: test 12. A sentinel text in a row and a secret's value set in the fixture's environment appear in no output of any verb in either format, nor in a registry refusal of a written value, a row file that does not parse, or a panic in a verb.

## CREATE: the place writer and the write record

File: `mock/crates/homma-engine/src/cmd/surface/place.rs`, `mock/crates/homma-engine/src/cmd/surface/mod.rs`, `mock/crates/homma-engine/src/cmd/surface/place_tests.rs`, `mock/crates/homma-engine/src/cmd/surface/record_tests.rs`

Verification: tests 13, 14. Run in separate processes at once both land; every key not homma's, nested objects included, comes back unchanged; a file that is no JSON object is refused by path, line and column and left as it was; the lists are owned whole and a withdrawn line is gone; a user hook registration of homma's that no row gives is taken away and every other kept; a second run renames nothing. The record of the user settings lies in the home under the host's config directory and that of a clone's local settings under its common git directory; a key homma set that no row gives is taken away and named `stale` by `check` before; a key homma never set is never taken away.

## CREATE: `homma surface`

File: `mock/crates/homma-engine/src/cli.rs`, `mock/crates/homma-engine/src/cmd/mod.rs`, `mock/crates/homma-engine/src/cmd/surface/mod.rs`, `mock/crates/homma-engine/src/cmd/surface/check.rs`, `mock/crates/homma-engine/src/cmd/surface/place.rs`, `mock/crates/homma-engine/src/cmd/surface/put.rs`, `mock/crates/homma-engine/src/cmd/surface/unlisted.rs`, `mock/crates/homma-engine/src/cmd/surface/write.rs`, `mock/crates/homma-engine/src/cmd/agent.rs`, `mock/crates/homma-engine/src/cmd/seat.rs`, `mock/crates/homma-engine/src/cmd/seat/record.rs`, `mock/crates/homma-api/src/agent_hooks.rs`, `mock/crates/homma-api/src/hooks.rs`, `mock/crates/homma-org/src/seats/composed.rs`, `mock/crates/homma-org/src/seats/check.rs`, `mock/crates/homma-org/src/surface_keys/lists.rs`, `mock/crates/homma-engine/tests/surface.rs`, `mock/crates/homma-engine/tests/surface_present.rs`, `mock/crates/homma-engine/tests/surface_check.rs`, `mock/crates/homma-engine/tests/surface_regen.rs`, `mock/crates/homma-engine/tests/surface_put.rs`, `mock/crates/homma-engine/tests/surface_unlisted.rs`, `mock/crates/homma-engine/tests/surface_home.rs`, `mock/crates/homma-engine/tests/support/mod.rs`, `mock/crates/homma-engine/tests/support/surface.rs`, `mock/crates/homma-engine/tests/fixtures/surface/`, `mock/crates/homma-org/tests/compile_fail/a_composed_seat_made_outside_the_check.rs`

Verification: tests 15 to 20 and 22 to 26; tests 21 and 27 are not built. Twice equal on a fixture seat (`tests/surface.rs`). Equal to the present writer's seat, one fixture a role, the lists compared as sets, the migration case over a seat the present chain wrote, and every leaf traced (`tests/surface_present.rs`). Its fixture, `tests/fixtures/surface/`, is this repository's own and invented whole, with the user settings file a present chain would write for its one role written out by hand beside the rows, since a capture of a real seat is the data of a repository that uses this one and is shown there. Drift over every key and place, misses over every key of each miss value with ids stable over two runs, a produced row no `put` wrote a miss, a secret present and missing by name only, a stale key, a list key and a hook registration each named by its row or its guarded entry (`tests/surface_check.rs`). `agent regen` and `surface write` in either order leave both (`tests/surface_regen.rs`). `put` writes a produced row and refuses any other row and a guarded key, never echoing the value (`tests/surface_put.rs`). `unlisted` over a list of n keys with m rows, and a row whose key the list lacks (`tests/surface_unlisted.rs`). Two clones on one home bound to two seats: the second start's lines in force, exactly the keys the first's seat gave and its own does not taken away, the first clone's next verb printing its line, a start there restoring its own (`tests/surface_home.rs`). A write with no binding: every key the records hold taken away and the records emptied, every other key unchanged (`tests/surface.rs`).

Not built, test 21: `changes <rev>..<rev>` and `--check <file>`, and with them the allow lines made for verbs. The design's section on the verb and its section on what a seat is allowed have `changes` list each permission line added or taken out and each user hook registration, and `--check` refuse a message that does not carry that list; its section on what is printable has every output of every surface verb go through the one printer, no constructor of which takes a text value or an item of a list, and a permission line and a hook registration are both. The allow lines made for verbs are named as a route in the sections on what is refused and on what a seat is allowed and in their tests, and no sentence says which verbs get one or how a line is spelled.

Not built, test 27: a start on a host newer than the guarded list's version saying so once, and a start reporting each key of the vendor's list that no row names. The section on what is refused says a start does both and no sentence says where a start reads the host's version or the vendor's list from; only `unlisted` takes that list, as its argument.

Built short, `unlisted`: it names every row whose key the list does not hold, passing over a row marked `own`, and counts the keys of the list that no row names and no guarded entry covers, without naming them. The section on the verb asks it to print each such key, and the section on what is printable lets a key's levels reach a line only from the read of a row, which such a key has none of.

Built short, `check` and a stale key: a key the record holds whose row still exists, a class taken off or a value given only by a class no longer held, is named `stale` by its row's levels, or by its guarded entry; a key whose row is gone is counted, `<place> stale <n>`, and not named. The section on one writer a place has `check` name each such key `stale`, and the section on what is printable lets a key's levels reach a line only from the read of a row, which a removed row no longer gives.

## CHANGE: a bind FROM refusing with no role and keeping the record when refused TO a session with no binding

File: `mock/crates/homma-engine/src/cmd/seat.rs`, `mock/crates/homma-engine/tests/seat.rs`, `mock/crates/homma-engine/tests/seat_refused.rs`

Verification: tests 29, 30. A bind that finds no role prints one line, exits 0 and removes a record there, and `may-dispatch` then refuses as for a session with no binding. Every refusal of `bind`, over a standing record, removes the record and exits 1: a layer that does not read, a file differing from the head, an untracked layer's table, a role no row answers, an empty variable and a clash. The two cases of `tests/seat.rs` that held the record kept and the bind with no role refused are changed to the new behaviour.

## CHANGE: the digest FROM written only TO read first

File: `mock/crates/homma-engine/src/cmd/seat.rs`, `mock/crates/homma-engine/src/cmd/seat/record.rs`, `mock/crates/homma-engine/tests/seat_digest.rs`

Verification: test 31. Over unchanged files a verb prints no line; a changed description changes the digest and prints no line; a changed value prints the one line; a changed list file changes the digest.

## CHANGE: the ids of a seat and a role row FROM any name TO any name but `formed` and `any`

File: `mock/crates/homma-org/src/seats/check.rs`, `mock/crates/homma-org/tests/seats/check.rs`

Verification: test 32. A seat row and a role row whose id is `formed` or `any` are each refused by name in their own line, beside a row whose id only begins with either word, which passes.

## CHANGE: homma's reader of git FROM passing its caller's variables TO clearing them for a read that names its repository

File: `mock/crates/homma-core/src/release/git.rs`, `mock/crates/homma-core/src/release/sh.rs`, `mock/crates/homma-core/src/release/git_tests.rs`, `mock/crates/homma-core/src/hooks/run.rs`, `mock/crates/homma-engine/tests/seat_git.rs`

Verification: test 36. Every git the reader `release::git` starts has each variable `git rev-parse --local-env-vars` names cleared before it starts, through `sh::run_clearing`; with `GIT_DIR`, `GIT_WORK_TREE` and `GIT_INDEX_FILE` set to another repository it gives the same status, common directory, head, file at the head and tracked paths as with none set, and a git started with them reaches the other repository; `homma seat bind` run so binds the clone it names and writes nothing to the other. The clearing is not put in `release::sh::run`, which still hands a program the caller's environment whole: in a pre-commit hook of a commit made with `git commit -a` and with `git commit <paths>`, the staged paths `homma hook run` matches entries against, read by `hooks::run::touched`, are those of the index the commit is made from and not the repository's own. The side of the same sentence that speaks of the change `homma surface changes --check` lists is not built, since `changes` is not (test 21). The reads of git that other modules make by starting git themselves, and not through `release::git`, are left as they are.
