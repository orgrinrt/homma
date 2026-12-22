# src changelist

The source of `202612221248-xsyn_changelist.doc.lock.md`.

## Part 1: the tests

- `mock/crates/homma-oneshot/tests/reply.rs`: a `429` of a contract's limit is a row. It fails against the source as it stands.
- `mock/crates/homma-oneshot/tests/program.rs`: an argument that is not text is a fault of one line and exit `1`, on unix. It fails against the source as it stands.
- `mock/crates/homma-oneshot/tests/ask.rs`: the key is in no line of a fault either, a `401` that repeats it; an answer cut off is a fault; the address is the API's. These hold already.

## Part 2: the code

- `mock/crates/homma-oneshot/src/reply.rs`: both codes read; the comment on a `400` by the corrected reason.
- `mock/crates/homma-oneshot/src/main.rs`: the arguments read as text, what does not read replaced.
- `mock/crates/homma-api/src/config/tables.rs` and `src/lib.rs`: `SUMMARY_LIMIT`, new; the comment on `ONESHOT_KEY_VAR`.
- `mock/crates/homma-engine/src/cmd/summary/call.rs`: its own constant gone for `SUMMARY_LIMIT`.
- `mock/crates/homma-oneshot/src/ask.rs`: the limit made from `SUMMARY_LIMIT`; the comment on the address says what the address holds; the comment on the header says no logger may be installed.

## Part 3: what a reading of the source changed

- `mock/crates/homma-oneshot/tests/program.rs`: a model that is not text, and a path that is not text beside a file of the name it would be read as, are faults that say so; an argument and a path with a line break are said in one line.
- `mock/crates/homma-oneshot/tests/ask.rs`: a value with a quotation mark or a backslash is no key; an error cut off means what its status means.
- `mock/crates/homma-oneshot/src/main.rs`: an argument that is not text is a fault, for part 2's replacement; a line said in one line.
- `mock/crates/homma-oneshot/src/ask.rs`: the two characters no key has; a cut body read by its status; the limit held under the pass's by an assertion of the build.
- `mock/crates/homma-engine/src/cmd/nudge/tests/guards.rs`: a hook of another type that carries a background mark still refuses the swap. It holds already.

## Part 4: the record

- `mock/test-history/`: the run's record of the crates touched.
