# src changelist

The source of `202612221534-eeig_changelist.doc.lock.md`. The tests first, seen failing against the guards as they are read.

## Part 1: the tests

- `mock/crates/homma-engine/src/cmd/nudge/tests/guard_rules.rs`: an object the verb cannot parse, a refusal cut in the middle of a character among them, keeps the swap under every rule; objects of a wrong shape under each rule, a refusal in one read; an object printed by a guard that leaves a process on its output; a line that holds under `bash` alone; a limit of a part of a second; and two hooks that differ in their limit alone.

## Part 2: the source

- `mock/crates/homma-engine/src/cmd/util/bounded.rs`: `Ran` says whether a pipe was still held when it was given up.
- `mock/crates/homma-engine/src/cmd/nudge/guards/answer.rs`: an object that does not parse, one of a wrong shape with its fields kept, and the shape held.
- `mock/crates/homma-engine/src/cmd/nudge/guards.rs`: what follows each, the shell a hook names and its limit.

## Part 3: the record

- `mock/test-history/`: what the runs record.
