# Sketch findings: a place the generator reaches and the shared file can be built by code that is neither homma-org nor homma-api

**Date:** 2026-12-09
**Outcome:** FAILS WITH "Expected test case to fail to compile, but it succeeded." for both probes. The compiler gives no refusal, so the locked guarantee that no other code builds these two types cannot be shown at `homma-api`'s current types.
**Unblocks:** the decision on the locked sentence for these types. What closes it is named below.

## Hypothesis
The locked design says the key, the place and the shared file are each a type no other code builds, with the key built only by the guard, the place by the layout's read, and the shared file by the regen's read of the clone. A crate that is neither `homma-org` nor `homma-api` should fail to compile when it builds the place or the shared file by hand.

## What was tried, in order
1. `a_place_built_by_hand.rs`: `let _place = Reachable::UserSettings;` using `homma_api::surface_keys::Reachable`, in a trybuild compile-fail case run from a test of `homma-org`. Result: "Expected test case to fail to compile, but it succeeded."
2. `the_shared_file_built_by_hand.rs`: `let _file = SharedSettings;` using `homma_api::surface_keys::SharedSettings`, in the same harness. Result: the same error.
3. The full run was "2 of 2 tests failed". The compiler output for each case is kept in `attempt-compile-fail-output.txt`.
4. Control: the key type `Writable` already has a compile-fail test and a compile-pass control in `homma-org`, so the harness does refuse a type that is made unbuildable.

## The result
`Reachable` is a plain enum and `SharedSettings` a unit struct, both in `homma-api`. Any crate can name their variants and value, and the engine does so in many places. So, with the types as they are, a place or the shared file built outside `homma-org` is accepted by the compiler. A test expecting a refusal cannot be green, and none was committed.

## What is NOT established
- Whether the locked sentence can be kept by moving the two types, or a gating type for each, into `homma-org`. `homma-api` would need to stop exposing them, and the engine's own uses would need to change. Nothing was changed in `homma-api` or the writer for this sketch.
- Whether a private field or a sealed constructor in `homma-api` would give the same refusal. That was not tried.
- Neither case was shown to refuse under any change; only the current types were probed.
