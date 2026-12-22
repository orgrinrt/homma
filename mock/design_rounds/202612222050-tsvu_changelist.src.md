# src changelist

The source of `202612222050-tsvu_changelist.doc.lock.md`.

## Part 1: the tests

- `mock/crates/homma-api/src/config/first.rs`: a list, a text and a text with a space read as written and are written back so; an empty list, an empty program and a value of another kind are refused.
- `mock/crates/homma-engine/tests/oneshot.rs`: what `mock/crates/homma-oneshot/tests/program.rs` held of the program, over the engine's command; a line that cannot be read exits `2`. The old file goes.
- `mock/crates/homma-engine/tests/summary_oneshot.rs`: the engine placed alone under another name, with no `homma` on its path, asks its own mode for `first`; with no key the line says so and `command` answers; with a value that is no key it is a fault and `command` is not asked.
- `mock/crates/homma-engine/tests/summary_first.rs`: the arguments of a list come before the call's.
- `mock/crates/homma-engine/src/cmd/ask/cache_tests.rs`: two lists that differ in an argument have keys of their own.
- `mock/crates/homma-engine/src/cmd/runs/oneshot.rs`: the command starts no logging, and one beside it does.
- `mock/crates/homma-engine/src/cli/tests.rs`: the command and its flags read, off the screen as the engine's other children are.
- `launcher/tests/the_engine_starts_its_own_file_again.rs`: the launcher's half.

## Part 2: the code

- `mock/crates/homma-api/src/config/first.rs`, new: `FirstCommand`. `src/config/tables.rs`: `SummaryConfig::first` holds one, `asked_first` gives it, `CANNOT_SERVE`. `src/lib.rs`: both exported.
- `mock/crates/homma-oneshot`: `src/main.rs` goes; `src/answer.rs`, new, reads the question and the key; `src/reply.rs`: a reply says itself and gives its status. `Cargo.toml` loses what the binary's tests took.
- `mock/crates/homma-engine/Cargo.toml`: `homma-oneshot`.
- `mock/crates/homma-engine/src/cli/oneshot.rs`, new, and `src/cli/mod.rs`: the command, unlisted. `src/cli/recording/commands.rs`: its row.
- `mock/crates/homma-engine/src/cmd/runs/oneshot.rs`, new: its body.
- `mock/crates/homma-engine/src/cmd/summary/call.rs`: the first command's arguments, the engine's own executable, the shared status.
- `mock/crates/homma-engine/src/cmd/ask/cache.rs`: the arguments in the keys.

## Part 3: the record

- `mock/test-history/`: the run's record of the crates touched.
