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

## Part 3: the record

- `mock/test-history/`: the run's record of the crates touched.
