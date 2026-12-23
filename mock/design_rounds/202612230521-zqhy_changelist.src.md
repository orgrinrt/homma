# src changelist

The source of `202612230521-zqhy_changelist.doc.lock.md`, one part, its tests first.

## The tests

- `mock/crates/homma-engine/tests/ask_files.rs`: by the built engine over planted files and a stand-in for the model.
- `mock/crates/homma-engine/tests/ask_stopped.rs`: the engine killed while the model runs, and a call that ends as it should.
- `mock/crates/homma-engine/src/cmd/ask/files_tests.rs`: how a quote and an answer are held, and inputs of more than one call.
- `mock/crates/homma-engine/tests/made_quoted.rs`: an answer over a file, and a reason that holds what a model said.
- `mock/crates/homma-engine/tests/line_refused.rs` and its fixtures: a group said to be a root, and a counted flag refused where the line is begun.

## The code

- `mock/crates/homma-engine/src/cli/ask.rs`, `cli/recording/commands.rs`, `cmd/runs/find.rs`: `--of` and `--kept`.
- `mock/crates/homma-engine/src/cmd/ask/files.rs`, `cmd/ask/mod.rs`: the inputs, the calls, what is printed.
- `mock/crates/homma-engine/src/cmd/ask/check.rs`, `check_tests.rs`: an answer taken apart, and each part held.
- `mock/crates/homma-engine/src/cmd/read/mod.rs`: the text of a file, read by both.
- `mock/crates/homma-engine/src/cmd/read/store.rs`: an entry of the content written by one run at a time, since a run that lost the race looked for an entry the other had not finished.
- `mock/crates/homma-engine/src/cmd/util/bounded.rs`, `bounded/guard.rs`, `cmd/summary/call.rs`: the guard of a call's group.
- `mock/crates/homma-engine/src/cmd/more/line.rs`, `line_tests.rs`, `cmd/more/mod.rs`: a root said with the handler it is of, a counted flag refused at the start of a line, the tests beside the module.
- `mock/crates/homma-engine/src/cmd/more/mod.rs`, `more/quoted.rs`: words of homma after a made text, and a reason held to one line.
- `README.md`: what `ask` is over.
