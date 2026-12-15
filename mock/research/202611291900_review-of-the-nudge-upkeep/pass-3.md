# Review of the nudge upkeep branch, pass 3

Branch `work/homma-nudge-upkeep` at 5b0c8b3 against `dev`. The repository declares no canon, so `mock/DESIGN.md.tmpl` stands in for it; every code change of round 202611292056 is named in its doc changelist first. No suite was run in this pass; every test body the pass adds or changes was read, and each asserts something the code could get wrong.

## Verdict

Clear to land. No blockers.

## Pass 2

All findings are answered. The no-repository match is `not a git repository (or any`, asked under `LC_ALL=C`, with a smoke test over a dangling gitfile. `cmd/dirs.rs` resolves both kinds of root and its tests run every case over both. The payload is piped on (`wrapper.rs:104`); under `ulimit -f 0` the earlier here-string dies of `SIGXFSZ`, so the new test is a real mutation check; where the engine is missing the wrapper exits 0 before the pipe, and where it exits early the wrapper's status is the engine's. The screen lives in `agent_nudges/screen.rs`. The research note is renamed after its subject. Both builders take the line terminator.

## Findings

1. **should-fix**, `mock/crates/homma-engine/tests/version_smoke.rs:19`. The expected value treats an empty `RENKI_REVISION` as a revision while `version_of` (`cli.rs:34`) treats it as none, so a correct binary built with the variable set and empty fails the test. Fix: filter out the empty value before the fallback.
2. **should-fix**, a follow-up. The mutation the smoke test names is caught only in a run with `RENKI_REVISION` set; neither the gate nor the recorded history runs so. Cargo rebuilds correctly on a change, since the compiler records the variable as an input; the stale result that needed `--no-cache` points at the test-result cache leaving those inputs out of its key. Fix: one run with the variable set in the gate, and the cache key taking the compiler's recorded environment inputs.
3. **nit**, `cli.rs:34-38`. The revision is used as given; trim it, and treat a value of whitespace alone as none.
4. **nit**, `mock/DESIGN.md.tmpl:1558`. One line of about 120 columns; rewrap the paragraph.

## The marker key

`FIXME(<key>)` at `cmd/dirs.rs:42` names an item of a tracker kept outside the repository, but follows a convention already on `dev` in several places and says no more than the comment beside it. It does not block landing; whether the convention should change is a decision outside this branch.

## Names and quotes

Nothing in the non-merge commits' messages, the review files, the round's records, the design diff or the test history names anything outside the repository or quotes anyone.
