# src changelist

The source of `202612151026-xdqq_changelist.doc.lock.md`, in the order its last section gives, each part landed green alone. Every new test is seen failing against a descriptor that takes `repo_file` from `Tool::CONVENTIONS`, then kept.

## Part 1: renki 0.0.5-rc.8

- `launcher/Cargo.toml`, `mock/crates/homma-core/Cargo.toml`, `mock/crates/homma-engine/Cargo.toml`: `renki = "=0.0.5-rc.8"`. `renki-config`, `renki-dirs` and `renki-manifest` stay where they are, the versions the release takes. The comment above the launcher's requirements names the release by what it gives the launcher.
- `Cargo.lock` and `mock/Cargo.lock`: `renki` at `0.0.5-rc.8`, nothing else moved.
- `launcher/tests/support/renki_requirements.rs`, `mock/crates/homma-engine/tests/one_renki.rs`: unchanged; they hold the three requirements together and read no version.

## Part 2: the tests

- `launcher/tests/the_launcher_reaches_the_engine_over_its_manifest.rs`, new: a fixture of a temporary repository, its `homma.toml` pinning a full `homma_rev` of no remote, its `homma.local.toml` holding the `homma_built` row of `renki::TARGET` whose `file:` address names a script standing in for the engine and whose `sha256` is the script's digest; the built launcher run there with the environment cleared to `PATH`, `HOME`, `HOMMA_CACHE`, `HOMMA_CONFIG` and `HOMMA_NO_SELF_UPDATE`, all temporary. The script prints one line and ends. The digest is taken by `sha256sum`, as no crate of the launcher's tests computes one. The four tests the doc changelist names.

## Part 3: the descriptor

- `launcher/src/lib.rs`, `TOOL`: `repo_file: RepoFile::EngineReadsToo`, with the reason in a comment beside it, and `RepoFile` imported from `renki`. The crate's rustdoc says the repository's file is the engine's manifest too and the launcher leaves its keys to the engine.

## Part 4: the record

- `mock/test-history/`: the whole run's record.
