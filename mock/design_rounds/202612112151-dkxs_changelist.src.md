# source changelist

Descends from the locked doc changelist of this round, `202612112151-dkxs_changelist.doc.lock.md`, whose "The source, in parts" orders seven parts of source.

## What this changelist builds and does not build

This changelist builds parts 1 and 2 of the doc changelist's "The source, in parts" and no other. Part 1 is the address of a file on a forge release; part 2 is the launcher and the engine moved to `renki 0.0.5-rc.7`, `renki-config 0.0.3-rc.2`, `renki-manifest 0.0.1-rc.2` and `renki-manifest-serde 0.0.1-rc.2`, and what the locked text orders with them, built under "What part 2 builds" below. Parts 3 to 7 are not built, and each is worded here as the doc changelist words it, with what it waits on:

- Part 3, the engine's reading of `homma_built` through `with_manifest` and `StackedBuilt`, wherever it loads its manifest, with its tests; the engine's manifest type passing the table over. Part 2, which it waited on, is built; the engine's type already accepts the table and reads none of it, so this part replaces that acceptance by the reading.
- Part 4, the rows written into the tag's message at step 6, each field through the crate of contracts' kinds, the address of part 1 where the run attaches, printed last and carried by `Released`; the two tests of the tag alone replaced. Waits on part 3.
- Part 5, `homma engine pin`, with its tests, a target with a dot in a segment written as one quoted segment and read back among them. Part 2, which it waited on for `Header::of_keys`, `stacked`, `<SHORT>_ENGINE_URL` and the store, is built; it waits on part 3 for the reading of a row and on part 4 for the message its fixture tags hold.
- Part 6, the run that finishes a release its tag began, reading its rows, those without `url` among them. Waits on part 4.
- Part 7, this repository's declaration of its engine in the root manifest, and the launcher's test of its built key against it. Part 2, which it waited on, is built; it waits on part 4, and on the engine's dependencies being reachable from the machine that releases.

## What part 1 builds, and who calls it

The composer has no caller outside its own tests. Its first caller is the writer of the rows at step 6, which is part 4; the doc changelist puts the address into the tag there and not here. Nothing in the run, the rows or `Released` changes in this part.

The deep dive's test that the name the attach uploads equals the last segment of the address belongs to the caller that holds both, the writer of the rows of part 4, and is not owed by part 1.

## Readings of the locked text that the source carries

- The composer lives in `forge/url.rs` beside `web`, which it calls, and is a free function over `ForgeConfig` like the others there. A search of the tree finds no other composition of a release download address, and `web` has no caller outside that file, so nothing the forge code already holds does part of this.
- One composer serves both forges, as the deep dive says one form is served by both; the forge's kind plays no part in it, and each test runs both kinds.
- The scheme is judged as written, lowercase `https://`, on the `base_url` after the one trailing slash `web` removes. A `base_url` that is not so gives no address, as the topic says an http base leaves `url` out.

## Silences of the locked text, not built

- A `tag` or a `file` holding a character an address does not carry as it stands (a space, `/`, `?`, `#`, `%`) is composed as given, with no escaping and no refusal. The locked text says what a tag and a file are named, not what an address does with an odd one.
- A `base_url` carrying user information (`https://user:pw@host`) is composed as given, so the address would carry it. The locked text is silent on it; the launcher library's address kind refuses user information, so such a row would be refused downstream.
- A `base_url` with an uppercase scheme (`HTTPS://`) gives no address, by the reading above.
- The words of an unread entry on a manifest the launcher library refuses to read, or whose pin is in a form the library adds after this reading, name no pin form and say to move the manifest's engine pin to an engine that lists the entries, as they do for a config built from a string and on a target the library does not build for. The locked text words the target without the library and says nothing of a manifest it refuses, so the refusal's own line is not carried into the words.
- The core crate's `rust-version` stays the workspace's 1.88, where `renki` declares 1.89 and the engine states 1.89 of its own. The locked text orders the core crate's edge to `renki` and says nothing of its floor, so a toolchain older than 1.89 fails inside `renki` on unix instead of at the core crate's manifest.
- The engine's workspace holds the mockspace trunk's `mockspace-registry`, which requires `renki-config` in the range `>=0.0.3-rc.1, <=0.0.3-rc.2`, so one resolution holds it beside `renki-config 0.0.3-rc.2`. The lock of that workspace moved to that trunk's revision in the same commit as the four renki versions, by `cargo update` naming `mockspace-registry` and the four renki crates, and no other locked package changed its version: the six `mockspace-*` packages of that trunk moved their revision with it, `mockspace-verdicts`, which that revision no longer holds, left the lock, and the packages the new versions need were added.

## What part 2 builds

- Both manifests' requirements: `launcher/Cargo.toml` takes `renki` at `=0.0.5-rc.7` and `renki-config` at `=0.0.3-rc.2`, the engine takes `renki` at `=0.0.5-rc.7`, and `homma-core` takes `renki`, `renki-config` and `renki-manifest` at `=0.0.5-rc.7`, `=0.0.3-rc.2` and `=0.0.1-rc.2` under `[target.'cfg(unix)'.dependencies]`. `renki-manifest-serde` is taken by none of them directly and resolves to `0.0.1-rc.2` through `renki`; the lock check below holds it.
- The words sit in the core crate, `config/pin.rs`, read by `Config::unread_advice`: the manifest's file is read by `renki::with_manifest`, so every layer beside it is read as the launcher reads it, and the pin by `renki::Header::of_keys` with `pin_keys!("homma")`. A branch or a range says `homma pin update`, a tag or a version `homma engine pin`, a revision neither, and no pin that none is set. A pin of `homma.local.toml` over the base's is the one named.
- The core crate's own manifest type, `Config`, accepts the five pin keys and `homma_built` as values it holds and reads none of; `Config` carries the path of the manifest it was loaded from for the words, set by `Config::from_path` and empty for a config built from a string.
- On a target `renki` does not build for, `config/pin.rs` has no reading at all, only the words that name no pin form, so no variant of the words is built there that nothing constructs.
- The launcher readme's line on pinning words the range, the lock, `homma pin update`, `homma engine pin` and `homma_built`; the verb is part 5 and the built-file half stays unbuilt in the design's sentence that says so.
- `launcher/tests/the_pin_survives_the_engine.rs` takes the launcher's reading through `renki::with_manifest` and `Header::parse` over the stack, destructures every key of `PinKeys` including `built`, and walks a row of the table by `StackedBuilt`; its assertions are kept and widened to the table.
- `tests/one_renki.rs` holds the lock of the engine's workspace equal to the launcher's for `renki`, `renki-config`, `renki-dirs`, `renki-manifest` and `renki-manifest-serde`, the core crate's and the engine's requirements exact, and the core crate's requirement for `renki` and `renki-config` equal to the launcher's.

## CHANGE: the address of a file on a forge release FROM none TO `release_download` beside `web`
File: `mock/crates/homma-core/src/forge/url.rs`
Verification: `grep -c "pub fn release_download" mock/crates/homma-core/src/forge/url.rs` returns 1; `cargo mock test --plain --read-only -p homma-core -- release_download` runs four tests, all passing.
- `release_download(forge, owner, name, tag, file) -> Option<String>` gives `{web}/releases/download/{tag}/{file}`, and nothing where the `web` address does not start with `https://`.
- Tests, each seen failing against a broken composer before it was kept: the address for a GitHub and a Forgejo `base_url`; a `base_url` ending in a slash, for each kind; the address following the `web` address it is composed beside; a `base_url` that is http, a bare host, another scheme or empty giving no address, for each kind.

## CHANGE: the launcher and the engine FROM `renki 0.0.5-rc.6` TO the release that carries the readers
Files: `launcher/Cargo.toml`, `mock/crates/homma-engine/Cargo.toml`, `mock/crates/homma-core/Cargo.toml`, `Cargo.lock`, `mock/Cargo.lock`
Verification: `cargo mock test --plain --read-only -p homma-engine -- renki` runs the four tests of `tests/one_renki.rs` that name renki, all passing.
- The requirements and the lock as under "What part 2 builds".
- The suite audit of the tests that hold the pin's words and `tests/one_renki.rs`, read whole before any edit: `the_words_name_the_entries_and_what_the_pin_asks` read the pin out of the engine type's own fields, which the design now says nothing reads, so it is rewritten over a manifest file; `the_engine_accepts_every_key_the_launcher_reads` asserted `Config::parse` returned `Ok`, which an entry taken as a newer engine's also does, so it now asserts the entry is not unread as well; `the_engine_and_the_launcher_resolve_one_renki` held two crates and now holds five; `the_engine_takes_its_renki_crates_exactly` held the engine's manifest and is `the_engine_and_its_core_crate_take_their_renki_crates_exactly`.
- `the_keys_left_opaque_are_the_named_values_of_two_spellings` names `homma_built` among the keys held as a raw value, as its own text asks of a new one.
- Tests seen failing against a broken source before they were kept: `the_engine_and_the_launcher_resolve_one_renki` against the lock of the engine's workspace before this change, which resolves each of `renki`, `renki-config`, `renki-manifest` and `renki-manifest-serde` at the older release; `the_core_crate_takes_the_renki_crates_it_reads_the_pin_with_at_the_launchers_versions` against a core manifest requiring `renki` at `=0.0.5-rc.6`; `the_engine_and_its_core_crate_take_their_renki_crates_exactly` against a core manifest requiring `renki` at `0.0.5-rc.7`, without the `=`.

## CHANGE: the words of an unread entry FROM the engine type's own pin fields TO `Header::of_keys`
Files: `mock/crates/homma-core/src/config/pin.rs`, `mock/crates/homma-core/src/config/unread.rs`, `mock/crates/homma-core/src/config.rs`
Verification: `cargo mock test --plain --read-only -p homma-core -- config::` passes, `pin_tests` among them.
- `Config::unread_advice` reads the pin through `pin::words` over `Config::manifest`; the five pin fields stay as the strings they were and nothing reads them, and `homma_built` joins them as a raw value.
- Tests of `config/pin_tests.rs` and `config/unread_tests.rs`, each seen failing against a broken source before it was kept. Broken sources: the tag's words made those of a branch; a manifest the launcher library refuses answered as if it held no pin; the check that a config built from a string has no file taken out; the base file read by `toml` alone, with no layer beside it; the field `homma_built` renamed.
  - `a_branch_or_a_range_is_moved_by_pin_update_and_a_tag_or_a_version_by_engine_pin` and `a_revision_is_moved_by_neither_verb_and_no_pin_says_none_is_set`: the first against the tag's words made a branch's, the second against the base read alone.
  - `a_pin_of_the_local_file_over_the_manifests_is_the_one_named` and `the_form_named_is_the_one_the_launcher_reads_when_a_manifest_holds_several`: against the base read alone and against the tag's words made a branch's.
  - `a_manifest_the_launcher_library_refuses_names_no_pin_form`: against the refused manifest answered as no pin.
  - `a_config_built_from_a_string_names_no_pin_form`: against the string check taken out.
  - `the_table_of_built_files_is_accepted_beside_each_pin_form_and_read_by_nothing` and `a_misspelt_table_of_built_files_is_refused`: against `homma_built` renamed.
  - `the_words_name_the_entries_and_what_the_pin_asks` is rewritten over a file. `an_entry_this_engine_does_not_read_is_named_with_what_to_do` of the engine's status, which built its config from a string, failed on the branch's words against this source and is moved to a file, as `report_of_file` gives it.
  - `the_words_name_the_pin_the_launcher_reads_with_the_local_file_over_the_manifest`, in `tests/unread_said_smoke.rs`, runs the engine's binary over a manifest file and names the branch of the manifest, then the tag of a `homma.local.toml` over it: seen failing against the tag's words made a branch's.
  - `where_the_launcher_library_does_not_build_no_pin_form_is_named` is written for a target `renki` does not build for and has not been run, since this machine is unix.

## CHANGE: the launcher's test of the pin FROM the five keys TO every key `PinKeys` holds
File: `launcher/tests/the_pin_survives_the_engine.rs`
Verification: `cargo test --all-features --test the_pin_survives_the_engine` passes at the repository root, five tests.
- It did not compile against `renki 0.0.5-rc.7`: it took `PinKeys` apart without the field `built` and handed `Header::parse` a text where a `Stack` is asked. It takes the stack through `renki::with_manifest` over a file, destructures `built` too, and walks a row of the table through `StackedBuilt`; no assertion is weakened and two are added: the engine takes no key of the file for an entry it does not read, and the descriptor's built key is `homma_built`. The descriptor's built key equal to the root manifest's declaration is part 7's.
- Seen failing: `the_engine_accepts_every_key_the_launcher_reads` and `a_key_that_is_not_a_pin_is_still_rejected_by_the_engine` against `homma_built` renamed in the engine's type; `the_built_key_of_the_descriptor_is_the_one_the_engine_is_told_of` against the descriptor's prefix changed; `the_launcher_reads_every_key_this_test_claims_it_does` against a row keyed by a name that is no target.
