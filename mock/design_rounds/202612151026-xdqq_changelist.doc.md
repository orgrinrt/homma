# doc changelist

The round of the one flat topic in this tree, `the-launcher-over-its-engines-manifest`, the only flat file in `mock/design_rounds/`. It changes what the launcher's descriptor declares of the repository's file: that `homma.toml` is the engine's manifest too, so the launcher refuses none of its keys for naming no setting of its own. It moves the launcher and the engine to the `renki` release that offers that declaration. Nothing wider. No sketch: nothing here asks whether a bound solves or a feature compiles.

- The design gate. Read whole at the head: the root design's paragraph on the launcher's settings, `### What homma needs of renki` and `### The tests that hold it` under `## The engine at a pin`, and `## A manifest entry an engine does not know`; `launcher/README.md`; `launcher/src/lib.rs` and `launcher/src/settings.rs`; the rustdoc of `renki` `0.0.5-rc.8` on `Tool::repo_file` and `RepoFile`, and its readme's paragraph on a tool whose engine reads keys of its own out of the same file. The three `renki` requirements read at `=0.0.5-rc.7`.

## The design

### `mock/DESIGN.md.tmpl`, the paragraph opening "What that command needs to know is the person's"

FROM: the descriptor declares four keys through renki's configuration surface, all user scope, and `homma config` reads and writes the file; nothing is said of what the launcher asks of `homma.toml`.

TO: the same, and a sentence after the four keys: the manifest the launcher reads its pin from is the engine's manifest whole, so the descriptor declares the repository's file the engine's too, and the launcher refuses no key of `homma.toml` or of its layers for naming no setting: those keys are the engine's, and the engine judges them as the section on a manifest entry an engine does not know says. What the launcher still refuses is its own: a setting of the person's scope set in `homma.toml`, a value a setting's kind refuses from either file, and a key of the person's file that is no setting.

### `mock/DESIGN.md.tmpl`, `### What homma needs of renki`

FROM: the list of what the launcher takes by the renki version that carries it, its descriptor declaring no more than renki asks of a tool that takes built files.

TO: the same list with one entry more: a declaration on the descriptor that the repository's file is the engine's manifest too, under which renki asks no key of the repository's files to be a setting, still refuses a setting of the person's scope set there and a value a setting's kind refuses, and checks the person's file whole. The opening sentence says the descriptor declares no more than renki asks of a tool that takes built files and whose repository file is its engine's manifest.

### `mock/DESIGN.md.tmpl`, `### The tests that hold it`, the launcher's paragraph

FROM: the launcher, in `launcher/tests/`: its descriptor's built pin key is `homma_built`, and it equals the `pin_key` this repository's root manifest declares for its engine.

TO: the same, and: the built launcher, run over a manifest that holds keys of the engine beside the pin, reaches the engine a row of `homma.local.toml` names, once with a key of the manifest's top level and once with a table; over such a manifest it refuses a key of the person's file that is no setting, naming that file, and a setting of the person's scope set in `homma.toml`, and reaches the engine over the same manifest without either.

## The published text

### `launcher/README.md`

FROM: the readme names `homma config` among the launcher's own commands and says nothing of the person's settings or of what the launcher reads of the manifest.

TO: one sentence after the paragraph on the pin: the manifest is the engine's as much as the launcher's, so the launcher reads its pin and rows from it and leaves every other key to the engine; the person's own settings, which `homma workspace` reads, are in their own file, `homma config path` names it, and a setting of that file written into the manifest is refused.

### `launcher/src/lib.rs`, the crate's rustdoc, and `launcher/Cargo.toml`, the comment on the renki requirements

Changed with the source, since both are in the source's files: the rustdoc says the descriptor declares the repository's file the engine's manifest too, and the comment above the requirements names the release the launcher takes. Listed in the source changelist.

## Tests owed

In `launcher/tests/`, a new file, `the_launcher_reaches_the_engine_over_its_manifest.rs`, each test running the built launcher in a temporary repository whose `homma.toml` pins a full `homma_rev` and whose `homma.local.toml` holds a `homma_built` row of the launcher's target with a `file:` address of a script standing in for the engine, so the launcher places the script by its digest and runs it, with no build and no network; the cache, the config directory and the home all temporary, self-update off:

- `a_top_level_key_of_the_engine_beside_the_pin_reaches_the_engine`: `content_repo` at the top level; the script's line on standard output, exit 0. Fails while the descriptor leaves the repository's file the launcher's alone, with the launcher's refusal naming `content_repo`.
- `a_table_of_the_engine_beside_the_pin_reaches_the_engine`: a `[workspace]` table and no other key of the engine; the same. Fails the same way naming `workspace`.
- `a_key_of_the_persons_file_that_is_no_setting_is_refused`: the person's file holds a key that is no setting; refused, naming that file and the key, the script not run; and the same manifest with the person's file emptied reaches the engine. Fails where the repository's file is the launcher's alone, since the manifest's keys are refused first.
- `a_setting_of_the_persons_scope_in_the_manifest_is_refused`: `homma.toml` sets `workspaces_root` beside keys of the engine; refused as a user setting that does not belong in a repository file, the script not run; and the same manifest without it reaches the engine. Fails where the repository's file is the launcher's alone.

Every process a test starts ends before it returns: the launcher runs to its end, and the script it runs ends at once.

## What does not change

- `## A manifest entry an engine does not know`: the engine's reading of a key it does not know is as it was; the round only stops the launcher refusing that key before the engine reads it.
- The four settings, their scope, defaults and `homma workspace`.
- `### The pin and its built file`, `### What the launcher does with a pin`: the pin, the rows and the order of the cases are read as before.
- The launcher's version, `0.0.2-rc.1`, and the changelog: both are a release's.

## Open

- The locked text does not say whether the engine should refuse a key of the person's scope, one the launcher declares, that it finds in its own manifest; the launcher refuses it before the engine runs, and where the engine is reached another way the engine reads it as any entry of its top level it does not know. Not decided here.

## The source, in an order in which each part lands green alone

1. The three `renki` requirements at `=0.0.5-rc.8`, the root `Cargo.lock` and `mock/Cargo.lock` brought to it, with anything the move breaks in the launcher or the engine mended.
2. The new test file, its tests failing against a descriptor that takes `repo_file` from `Tool::CONVENTIONS`.
3. The descriptor's `repo_file: RepoFile::EngineReadsToo`, the rustdoc and the comment above, the tests passing.
4. The whole run's record.
