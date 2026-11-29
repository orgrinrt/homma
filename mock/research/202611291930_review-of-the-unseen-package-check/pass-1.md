# Review of the check over packages the registry never answered for, pass 1

Branch `work/homma-release-check-unseen` at 02eef4b against `dev` at 9f33964. The repository declares no canon, so the design stands in for it; the change matches `DEEPDIVE_release.md.tmpl` as amended. Nothing was built or run in this pass.

## Verdict

Clean. No blockers.

## Settled by reading

- No package is read twice or under the wrong key: `asked` is a set of registry and name, so a crates-io, jsr and npm name that match stay three keys, and a shipped package the registry also answered for is read once.
- An empty set leaves `order.ascends`, `semver.gaps` and `reg.orphan` nothing to read; `highest_published` and `both.sameset` read the published map directly and do not change.
- A package with `publish = false` is left out by `publishable`, both in `packages()` and at each tag. Riders and own-line members still reach the `continue` before the orphan and unpublished reads.
- The `run_lines_tests.rs` stand-in is right: the fixture writes `t` and `t-s` at 0.1.0 and tags `v0.1.0`, and the old stand-in left `t` without an answer.

## Findings

1. **should-fix**, `release/check.rs:414`. No test covers the jsr or npm half of the union; cutting `asked.extend(shipped.each())` back to crates only would leave every test green. Fix: a deno-kind case whose answers leave out the `deno.json` (and `package.json`) name, asserting `reg.unpublished` at the newest tag.
2. **should-fix**, commit c087369 and the src changelist. In the engine, the published map is built only through `fetch_published(&packages(root, kind))`, and `packages.rs:296-298` gives every shipped package an entry, empty on a 404, so the gap cannot occur in production. The topic says so, the commit body does not, and a run over another repository proves nothing either way. Fix: say in the round record that the change makes the check independent of how the fetch fills its map, and that the outside run is no evidence for it.
3. **nit**, `release/run_lines_tests.rs:23-30`. `released()` leaves out `t-p`, which the fetch would give an empty entry. Insert it.
4. **nit**, `DEEPDIVE_release.md.tmpl:363-366`. "a tag whose tree holds it is reported" is true of crates only; a jsr or npm package with no answer is reported at every tag. Say "is reported at the tags it is read against".
5. **nit**, `release/check.rs` grows from 602 to 609 lines, past the tripwire; the registry rows (394-487) are the seam for a later split. `std::collections::BTreeSet` is written in full while `BTreeMap` is imported; import it.

Still needing a run: the red test failing at 9f33964, the three own-line tests failing with the old stand-in under the fix, and the suite and lint totals.
