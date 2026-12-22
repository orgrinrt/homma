# src changelist

The source of `202612221521-wczq_changelist.doc.lock.md`. The tests first, seen failing against the guards as they are read.

## Part 1: the tests

- `mock/crates/homma-engine/src/cmd/nudge/tests/guard_rules.rs`: new. A guard whose failure refuses, in each way it fails, with the rule unset and set to go on beside it; one of that rule that does not fail; one that prints a decision and ends with another exit; one with an argument list, an empty one and one naming the project; one the verb cannot start as the host does; and two of one line that differ in their list or their rule, in both orders.
- `mock/crates/homma-engine/src/cmd/nudge/tests.rs` and `tests/guards.rs`: the module, and the helper it shares.

## Part 2: the source

- `mock/crates/homma-engine/src/cmd/nudge/guards.rs`: `Hook` holds its list and its rule and is compared whole; `one` starts it by its list; `run` refuses on a failure where the rule says so.
- `mock/crates/homma-engine/src/cmd/nudge/guards/answer.rs`: new, what a guard's exit and output say, out of `guards.rs`, with what an object that is none the host would take is told by.

## Part 3: the record

- `mock/test-history/`: what the runs record.
