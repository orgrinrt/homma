# Doc changelist: the first command of a small call is a mode of the engine

**Date:** 2026-12-22
**Phase:** DOC
**Source topics:** `202612222050-tsvu_topic.the-first-command-is-a-mode-of-the-engine.md`

No sketch: nothing here asks whether a bound solves or a feature compiles.

## CHANGE: `mock/DESIGN.md.tmpl`, "What exists"

- FROM `homma-oneshot` as a program the pass runs TO a library the engine's `oneshot` runs.

## CHANGE: `mock/DESIGN.md.tmpl`, "Summarising a large output", the paragraph on `first`

- `first` is a program and its arguments, a list, or a text that is a program with none; the empty ones are refused.
- FROM `homma-oneshot`, a program built from this repository's source which no release builds, TO `homma oneshot`, a mode of the engine, named by `first` with its model by `first_model`.
- NEW: a first item `homma` is the engine's own executable, and why it is not looked up on the path.
- FROM homma reads no credential TO the pass reads none, and the mode, in a process of its own, reads its key and no other command does.
- NEW: the mode starts no logging and reads no manifest.

## CHANGE: `mock/DESIGN.md.tmpl`, "Reading the command line"

- "What runs a command": the one command that starts no logging, whatever the line or the environment says.

## CHANGE: `mock/DESIGN.md.tmpl`, "The engine at a pin", "What the launcher does with a pin" and its tests

- NEW: the file placed is the engine whole, its modes with it, so the engine started again from its own file, in any directory, is the engine of the pin; the test of the launcher that holds it.

## CHANGE: `mock/crates/homma-oneshot/DESIGN.md.tmpl` and `README.md.tmpl`

- FROM a program TO a library the engine's `oneshot` runs. The crate reads the question from the model, the prompt's file and standard input, and gives the reply's line and status; the engine reads the line of the command.
- A line that cannot be read is the engine's refusal, exit `2`.
- The logger: the engine starts none for the mode.

## CHANGE: `mock/crates/homma-api/DESIGN.md.tmpl`, `SummaryConfig`

- `Argv`, from `homma-core`: a command as a manifest writes it, a program alone or a list.
- `FirstCommand`, new, what `first` holds: an `Argv` that names a program.
- `CANNOT_SERVE`, new, `69`, beside `ONESHOT_KEY_VAR` and `SUMMARY_LIMIT`.
- FROM the variable `homma-oneshot` finds its key in TO the variable `homma oneshot` does.

## The source, in an order in which each part lands green alone

1. The tests, the failing ones first among them.
2. `homma-api`: `Argv`, `FirstCommand`, `CANNOT_SERVE`. `homma-core`: `Argv` from there. `homma-oneshot`: a library alone. `homma-engine`: the command `oneshot`, the pass's first command with its arguments and the engine's own executable, the ask's keys.
3. The record.

## Comparison to deprecated changelist

It answers `202612222050-tsvu_changelist.doc.deprecated.md`, whose every section is kept but for these:

- NEW: the section on "What exists", which still said the crate is a program.
- `FirstCommand` was a type of its own over both spellings; it is an `Argv` that names a program, and `Argv` comes to `homma-api`. `SummaryConfig`, `ONESHOT_KEY_VAR`, `SUMMARY_LIMIT` and `CANNOT_SERVE` stay as they were there.
- The example names `first_model` beside `first`.
- A reply gives its line and its status as values, where it said itself.

### change: `mock/design.md.tmpl`, "summarising a large output", the paragraph on `first`

As it was, with the example's `first_model`.

### change: `mock/design.md.tmpl`, "reading the command line"

As it was.

### change: `mock/design.md.tmpl`, "the engine at a pin", "what the launcher does with a pin" and its tests

As it was.

### change: `mock/crates/homma-oneshot/design.md.tmpl` and `readme.md.tmpl`

As it was, with the reply's line and status as values.

### change: `mock/crates/homma-api/design.md.tmpl`, `summaryconfig`

As it was, with `Argv`.

### the source, in an order in which each part lands green alone

As it was, with `homma-core` in the second part.
