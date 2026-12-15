# src changelist

The source of `202612151026-xdqq_changelist.doc.lock.md`, in the order its last section gives, each part landed green alone. Every new test is seen failing against a descriptor that takes `repo_file` from `Tool::CONVENTIONS`, then kept.

## Part 1: renki 0.0.5-rc.8

- `launcher/Cargo.toml`, `mock/crates/homma-core/Cargo.toml`, `mock/crates/homma-engine/Cargo.toml`: `renki = "=0.0.5-rc.8"`. `renki-config`, `renki-dirs` and `renki-manifest` stay where they are, the versions the release takes. The comment above the launcher's requirements names the release by what it gives the launcher.
- `Cargo.lock` and `mock/Cargo.lock`: `renki` at `0.0.5-rc.8`, nothing else moved.
- `launcher/tests/support/renki_requirements.rs`, `mock/crates/homma-engine/tests/one_renki.rs`: unchanged; they hold the three requirements together and read no version.

## Part 2: the tests

- `launcher/tests/the_launcher_reaches_the_engine_over_its_manifest.rs`, new: a fixture of a temporary repository, its `homma.toml` pinning a full `homma_rev` of no remote, its `homma.local.toml` holding the `homma_built` row of `renki::TARGET` whose `file:` address names a script standing in for the engine and whose `sha256` is the script's digest; the built launcher run there with the environment cleared to `PATH`, `HOME`, `HOMMA_CACHE`, `HOMMA_CONFIG` and `HOMMA_NO_SELF_UPDATE`, all temporary. The script prints one line and ends. The digest is taken by `sha256sum`, as no crate of the launcher's tests computes one. The four tests the doc changelist names.

The four failed, all of them, against the moved requirements with the descriptor as it was: the two that reach the engine and the control half of the person's file's test on the launcher's refusal of `content_repo` or `workspace.name`, and the test of a setting in the manifest on the refusal of `content_repo` where it looks for that of `workspaces_root`. Red alone, they landed with part 3 in one commit.

The person's file shares its name, `homma.toml`, with the manifest, and renki's refusal of a key of it names the file by that name alone. The test tells the two refusals apart by what the person's leaves out, the words "reads for no pin". The doc changelist's "naming that file" is met only to that extent; a refusal naming the person's file by its path is renki's to give.

## Part 3: the descriptor

- `launcher/src/lib.rs`, `TOOL`: `repo_file: RepoFile::EngineReadsToo`, with the reason in a comment beside it, and `RepoFile` imported from `renki`. The crate's rustdoc says the repository's file is the engine's manifest too and the launcher leaves its keys to the engine.

## Part 4: the record

- `mock/test-history/`: the whole run's record.
