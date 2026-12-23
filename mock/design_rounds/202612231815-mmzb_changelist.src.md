# src changelist

The source of `202612231815-mmzb_changelist.doc.lock.md`. Tests first, each seen failing, the one of `cli_release.rs` over a handler that drops the flag, since it pins what held.

## Part 1: what a release is on a forge

- `mock/crates/homma-core/src/forge/trait_def.rs`: `ReleaseBody` holds whether the release is a pre-release and is made of a tag, a version and a text; `create_release` takes it whole.
- `mock/crates/homma-core/src/forge/github.rs`, `forgejo.rs`: the body posted as it is given.
- `mock/crates/homma-core/src/forge/mod.rs`: `ReleaseBody` given out beside the contract.
- `mock/crates/homma-core/src/release/writes.rs`: `ReleaseForge::release` handed the version; `ByClient` makes the body of it, `ByRoute` hands the command what it did.
- `mock/crates/homma-core/src/release/run.rs`, `resume.rs`: the version of each release handed on.

## Part 2: the flags

- `mock/crates/homma-engine/src/cli/release/versions.rs`: `--manifest` the group's alone, and one of their own on `plan` and `tag`.
- `mock/crates/homma-engine/src/cli/release/auth.rs`: `--no-browser` the group's alone, and one of its own on `fix`.
- `mock/crates/homma-engine/src/cmd/runs/release.rs`, `cmd/release/versions.rs`, `cmd/release/auth.rs`: each verb's own flag read where the verb is run and carried with what else its line gave.
- `mock/crates/homma-engine/src/cli/recording/releases.rs`: the same, for the tests that read a line without running it.

## Part 3: tests

- `mock/crates/homma-core/src/forge/github_wire_tests.rs`, `forgejo_wire_tests.rs`: what is sent for a stable version and for a candidate.
- `mock/crates/homma-core/src/release/run_kind_tests.rs`: new, the kind of the release a run, a line of its own and a finishing run make.
- `mock/crates/homma-core/src/release/run_tests.rs`, `run_attach_tests.rs`, `run_finish_tests.rs`, `status.rs`, `mock/crates/homma-core/tests/forge_smoke.rs`, `mock/crates/homma-engine/src/cmd/verify.rs`, `cmd/release/route_tests.rs`: the forges that stand in take what the contract hands them.
- `mock/crates/homma-engine/tests/command_line.rs`, `command_line/stated.rs`: who takes `--manifest` and `--no-browser`, and where.
- `mock/crates/homma-engine/tests/cli_release.rs`: the manifest named to each of the three is the one read.
- `mock/crates/homma-engine/src/cmd/release/config_tests.rs`: a borrow clippy names.
