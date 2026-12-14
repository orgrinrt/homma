# source changelist

Descends from the locked doc changelist of this round, `202612112151-dkxs_changelist.doc.lock.md`, whose "The source, in parts" orders seven parts of source.

## What this changelist builds and does not build

This changelist builds part 1 of the doc changelist's "The source, in parts" and no other. Parts 2 to 7 are not built, and each is worded here as the doc changelist words it, with what it waits on:

- Part 2, the launcher and the engine moved to the release of the launcher library that carries its trunk's pins, lock and built files and the readers of its locked design, `renki`, `renki-config`, `renki-manifest` and `renki-manifest-serde` at the versions it is released at, the two requirements together; the launcher readme's line on pinning, with the range, the lock, `homma pin update`, `homma engine pin` and `homma_built`; the words of an unread entry read by `Header::of_keys` under each pin form, and the engine's type reading no pin key, with their tests; `homma-core` taking `renki`, `renki-config` and `renki-manifest` under `[target.'cfg(unix)'.dependencies]`, as `homma-engine` takes `renki`, at the exact versions the launcher takes, held equal by `tests/one_renki.rs` widened to it; on a target renki does not build for, the core crate reading neither the table nor the pin, and the words naming no pin form. Waits on that release of renki and of its members, served by the registry, which it now is: `renki 0.0.5-rc.7`, `renki-config 0.0.3-rc.2`, `renki-manifest 0.0.1-rc.2` and `renki-manifest-serde 0.0.1-rc.2`. It is not built because the engine's workspace cannot resolve them, as the silence below says.
- Part 3, the engine's reading of `homma_built` through `with_manifest` and `StackedBuilt`, wherever it loads its manifest, with its tests; the engine's manifest type passing the table over. Waits on part 2.
- Part 4, the rows written into the tag's message at step 6, each field through the crate of contracts' kinds, the address of part 1 where the run attaches, printed last and carried by `Released`; the two tests of the tag alone replaced. Waits on part 3.
- Part 5, `homma engine pin`, with its tests, a target with a dot in a segment written as one quoted segment and read back among them. Waits on part 2 for `Header::of_keys`, `stacked`, `<SHORT>_ENGINE_URL` and the store, on part 3 for the reading of a row, and on part 4 for the message its fixture tags hold.
- Part 6, the run that finishes a release its tag began, reading its rows, those without `url` among them. Waits on part 4.
- Part 7, this repository's declaration of its engine in the root manifest, and the launcher's test of its built key against it. Waits on parts 2 and 4, and on the engine's dependencies being reachable from the machine that releases.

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
- The locked text orders the launcher and the engine onto the four renki versions together and says nothing of the other crates the engine's workspace resolves with them. `mockspace-registry`, which `homma-org` takes from the mockspace trunk, requires `renki-config` exactly at `0.0.3-rc.1`, so no resolution holds it beside `renki-config 0.0.3-rc.2`, which the engine needs through the core crate, the launcher and `renki 0.0.5-rc.7` alike: cargo refuses with `failed to select a version for renki-config`. Part 2 is not built on a decision of this changelist to hold either side back, to patch the requirement or to take a source other than the registry; it waits on the mockspace trunk requiring `renki-config 0.0.3-rc.2`.

## CHANGE: the address of a file on a forge release FROM none TO `release_download` beside `web`
File: `mock/crates/homma-core/src/forge/url.rs`
Verification: `grep -c "pub fn release_download" mock/crates/homma-core/src/forge/url.rs` returns 1; `cargo mock test --plain --read-only -p homma-core -- release_download` runs four tests, all passing.
- `release_download(forge, owner, name, tag, file) -> Option<String>` gives `{web}/releases/download/{tag}/{file}`, and nothing where the `web` address does not start with `https://`.
- Tests, each seen failing against a broken composer before it was kept: the address for a GitHub and a Forgejo `base_url`; a `base_url` ending in a slash, for each kind; the address following the `web` address it is composed beside; a `base_url` that is http, a bare host, another scheme or empty giving no address, for each kind.
