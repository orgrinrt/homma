# src changelist

The source of `202612222050-tsvu_changelist.doc.lock.md`.

## Part 1: the tests

- `mock/crates/homma-core/src/config/keys_tests.rs`: `summary.first` is a key of two spellings.
- `mock/crates/homma-engine/src/cmd/summary/call_tests.rs`: the line and the status of each of the mode's replies, through the pass.
- `mock/crates/homma-api/src/config/first.rs`: a list, a text and a text with a space read as written and are written back so; an empty list, an empty program and a value of another kind are refused.
- `mock/crates/homma-engine/tests/oneshot.rs`: what `mock/crates/homma-oneshot/tests/program.rs` held of the program, over the engine's command, but for two cases. A line that cannot be read is the engine's refusal and exits `2`, and an argument that is not text is refused for every command alike, which `tests/command_line.rs` holds. That refusal repeats a flag as it was written, so a break in a flag's name is a second line, where the program said one; the pass reads the first. The old file goes.
- `mock/crates/homma-oneshot/src/reply.rs`: an answer is on standard output with `0`, any other reply on standard error with its status, and an answer that cannot be written is a fault that says so.
- `mock/crates/homma-engine/tests/summary_oneshot.rs`: the engine placed alone under another name, with a `homma` first on its path that writes down it was asked, asks its own mode for `first`; with no key the line says so and `command` answers; with a value that is no key it is a fault and `command` is not asked.
- `mock/crates/homma-engine/tests/summary_first.rs`: the arguments of a list come before the call's.
- `mock/crates/homma-engine/src/cmd/ask/cache_tests.rs`: two lists that differ in an argument have keys of their own. `src/cmd/what/brief_tests.rs`: the brief's key by the new type.
- `mock/crates/homma-engine/src/cmd/runs/oneshot.rs`: the command starts no logging, and one beside it does.
- `mock/crates/homma-engine/src/cli/tests.rs`: the command and its flags read, off the screen as the engine's other children are.
- `launcher/tests/the_engine_starts_its_own_file_again.rs`: the launcher's half. `launcher/tests/support/placed.rs`, new: the repository that pins an engine by a built file, which it and `the_launcher_reaches_the_engine_over_its_manifest.rs` run the launcher over.

## Part 2: the code

- `mock/crates/homma-api/src/argv.rs`, new: `Argv`, from `mock/crates/homma-core/src/inject.rs`, which takes it from there.
- `mock/crates/homma-api/src/config/first.rs`, new: `FirstCommand`. `src/config/tables.rs`: `SummaryConfig::first` holds one, `asked_first` gives it, `CANNOT_SERVE`. `src/lib.rs`: the three exported.
- `mock/crates/homma-oneshot`: `src/main.rs` goes; `src/answer.rs`, new, reads the question and the key; `src/reply.rs`: a reply gives its line and its status, and says them. `Cargo.toml` loses what the binary's tests took.
- `mock/crates/homma-engine/Cargo.toml`: `homma-oneshot`.
- `mock/crates/homma-engine/src/cli/oneshot.rs`, new, and `src/cli/mod.rs`: the command, unlisted. `src/cli/recording/commands.rs`: its row.
- `mock/crates/homma-engine/src/cmd/runs/oneshot.rs`, new: its body.
- `mock/crates/homma-engine/src/cmd/summary/call.rs`: the first command's arguments, the engine's own executable, the shared status.
- `mock/crates/homma-engine/src/cmd/ask/cache.rs`: the arguments in the keys.

## Part 3: the record

- `mock/test-history/`: the run's record of the crates touched.
