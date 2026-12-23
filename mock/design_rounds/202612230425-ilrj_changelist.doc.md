# Doc changelist: a read gives what a reader needs first

**Date:** 2026-12-23
**Phase:** DOC
**Source topics:** `202612230425-ilrj_topic.a-read-gives-what-a-reader-needs-first.md`

No sketch: nothing here asks whether a bound solves.

## CHANGE: `mock/DESIGN.md.tmpl`, "The command surface"

- NEW: the line of `homma read`.

## CHANGE: `mock/DESIGN.md.tmpl`, a new section "Reading a file", after "Asking a question over a command's output"

- NEW: what comes whole; what a file over the threshold gives, by its name's ending, and where an outline will hang; the abstract, the summary and how each is made; what is kept, where, and under what name; the three flags, the choices, the JSON form and each refusal; the tests that hold it.

## CHANGE: `mock/DESIGN.md.tmpl`, "Asking a question over a command's output"

- FROM the numbers of `[ask]` bounding what `ask` keeps TO their bounding what `ask` and `read` keep in the clone.

## CHANGE: `mock/crates/homma-api/DESIGN.md.tmpl`, the paths and the config tables

- NEW: `summaries` under `[paths]`, and `ReadConfig`, the `[read]` table: `whole_bytes`, `prose`, `members`.

## CHANGE: `mock/crates/homma-engine/README.md.tmpl`

- NEW: `read` among the commands, in the ten lines it had.

## The source

One part, its tests first and failing: the two config keys, the clone store taken out of `ask`, `read`.
