# Review of every registry row reading a package at the tags that hold it, pass 1

Branch `work/homma-release-check-sandwiched` at 775c050 against `dev`. Checked against the release deep dive's registry and sequence paragraphs, which the round's topic and both changelists descend from. No suite was run; every new and changed test body was read, and none is tautological.

## Verdict

Merge after fixes. No blockers.

## Findings

1. **should-fix**, `mock/crates/homma-core/src/release/held.rs:277`. The short-circuit that reads a jsr or npm package at every tag is never reached by a test. The only jsr and npm check test builds a repository with no crate, where nothing is listed and every package is read at every tag anyway. Deleting the short-circuit leaves every test green, yet in a repository shipping both a crate and an npm or jsr package it would make every npm version a `reg.orphan` and drop its `reg.unpublished` and `reg.sandwiched`. Fix: a red-first test with a crate beside `deno.json` and `package.json` and tags holding no crate of the npm name, asserting no `reg.orphan` for an npm version and a `reg.sandwiched` for an npm version skipped there, the crate's warning the control.
2. **should-fix**, landing. The branch sits on an older `dev`; a trial merge is clean but drops homma-core's recorded green in `mock/test-history/default/homma-core.json`. Merge `dev` and run the suite again so the record is made afresh.
3. **nit**, `held.rs:245`. `#[derive(Default)]` on a public type makes reading every package at every tag a production constructor. It cannot reach production today (`check.rs:482` is the only builder of `Seen` outside tests, and it passes the real listing), but gate the empty constructor behind tests or name it for what it does.

## Verified

`Held::reads` answers as the earlier predicate did for crates.io. `reg.orphan`, `reg.unpublished`, `semver.gaps.closable` and `reg.sandwiched` read each package against `Held::versions`; `semver.gaps.tags` still reads every tag. A package added later and one removed and added back are both covered, and each control fails under the opposite mutation. The rows reported free of the gap are: `order.ascends` and `semver.gaps`, which read registry versions; `both.sameset`, which reads the two sets; and `tag.order.matches`, which reads tags. That list is right. The design text matches the code. The round's records are complete. Nothing names anything outside the repository or quotes anyone.
