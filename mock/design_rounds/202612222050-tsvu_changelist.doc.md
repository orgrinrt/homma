# Doc changelist: the first command of a small call is a mode of the engine

**Date:** 2026-12-22
**Phase:** DOC
**Source topics:** `202612222050-tsvu_topic.the-first-command-is-a-mode-of-the-engine.md`

No sketch: nothing here asks whether a bound solves or a feature compiles.

## CHANGE: `mock/DESIGN.md.tmpl`, "Summarising a large output", the paragraph on `first`

- `first` is a program and its arguments, a list, or a text that is a program with none; the empty ones are refused.
- FROM `homma-oneshot`, a program built from this repository's source which no release builds, TO `homma oneshot`, a mode of the engine, named `first = ["homma", "oneshot"]`.
- NEW: a first item `homma` is the engine's own executable, and why it is not looked up on the path.
- FROM homma reads no credential TO the pass reads none, and the mode, in a process of its own, reads its key and no other command does.
- NEW: the mode starts no logging and reads no manifest.

## CHANGE: `mock/DESIGN.md.tmpl`, "Reading the command line"

- "What runs a command": the one command that starts no logging, whatever the line or the environment says.

## CHANGE: `mock/DESIGN.md.tmpl`, "The engine at a pin", "What the launcher does with a pin" and its tests

- NEW: the file placed is the engine whole, its modes with it, so the engine started again from its own file, in any directory, is the engine of the pin; the test of the launcher that holds it.

## CHANGE: `mock/crates/homma-oneshot/DESIGN.md.tmpl` and `README.md.tmpl`

- FROM a program TO a library the engine's `oneshot` runs. The crate reads the question from the model, the prompt's file and standard input, and prints the reply; the engine reads the line.
- A line that cannot be read is the engine's refusal, exit `2`.
- The logger: the engine starts none for the mode.

## CHANGE: `mock/crates/homma-api/DESIGN.md.tmpl`, `SummaryConfig`

- `FirstCommand`, new, what `first` holds: a program and its arguments, read from a list or a text.
- `CANNOT_SERVE`, new, `69`, beside `ONESHOT_KEY_VAR` and `SUMMARY_LIMIT`.
- FROM the variable `homma-oneshot` finds its key in TO the variable `homma oneshot` does.

## CHANGE: `mock/crates/homma-tls/README.md.tmpl`

- FROM `homma-oneshot` as a program TO the crate, where its words call it one.

## The source, in an order in which each part lands green alone

1. The tests, the failing ones first among them.
2. `homma-api`: `FirstCommand`, `CANNOT_SERVE`. `homma-oneshot`: a library alone. `homma-engine`: the command `oneshot`, the pass's first command with its arguments and the engine's own executable, the ask's keys.
3. The record.
