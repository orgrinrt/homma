# Review of the member check, pass 2

Branch `work/homma-release-check-member` at bb0d1a2 against `dev` at 9f5c112. Read against the release deep dive, since the repository declares no canon and the design stands in for it. The suite was not run in this pass; where a claim needs a run, it says so.

## Verdict

No blockers. Both pass-1 blockers are fixed in the code, not only in the tests: presence is decided by package name read through the tag's own tree, and a rev git cannot read is an error. Two narrower ways for a tag to read as holding nothing remain, and the jsr and npm path has no test guarding it.

## Findings

1. **should-fix**, `release/git.rs:465` under `tree.rs:84`. `tracked_at` runs `git ls-tree -r --name-only` without `-z`, so with the default `core.quotePath` a path with non-ASCII characters comes back quoted, and `TreeAt::holds` and `TreeAt::dirs` never match it. A member in such a directory is missing from every tag's list and its `reg.unpublished` is skipped in silence, which also contradicts `DEEPDIVE_release.md.tmpl:357`. Fix: `ls-tree -r -z --name-only`, split on NUL, and a test with a non-ASCII member directory.
2. **should-fix**, `packages.rs:256`. `read_toml` turns a manifest git returned but that does not parse into `None`, so at a tag the root (and every member with it) or one member drops out and a blocking error goes silent. Fix: in `crates_in`, a held manifest that does not parse is an error, through an error type that also carries a parse failure; say so in the design beside the unreadable-tree sentence; test with an unparseable manifest committed at a tag.
3. **should-fix**, `check.rs:448`. The `*reg == Registry::CratesIo` guard alone keeps jsr and npm packages read against every tag, and no test fails without it. Fix: a test with a crate plus `deno.json` where the jsr package lacks the newest tag, asserting the error.
4. **should-fix**, `check_members_tests.rs:316`. The unreadable-rev test covers `TreeAt::read` only; nothing tests that `check()` returns the error, so `.ok()` at `check.rs:401` would stay green. Fix: a check-level test with a tag whose tree object is missing, asserting `check` is `Err`.
5. **should-fix**, `packages.rs:85-151`. `crate_names` and `members` remain a second working-tree reader of the same manifests beside `crates_in`. Fix: build both from `crates_in(&WorkingTree)`, keeping the `.` entry its callers rely on.
6. **nit**, `check.rs:398-408` and `check.rs:555-576`. Each tag costs one `ls-tree -r` plus one `git show` per manifest, and the root manifest is shown twice per tag (also at `check.rs:329`). Unpriced; a `BTreeSet` for the paths, building the listing only when a crates-io package survives the filters, and one read of the root per tag would cut it.
7. **nit**, `tree.rs:124`, `tree.rs:130`. `join` and `normal` are `pub` and used only by `packages.rs`; make them `pub(super)`.
8. **nit**, `check.rs` is 602 lines (578 on `dev`). The registry block at `check.rs:394-480` is the seam for the split.

## Verified

- The callers of `crates` and `member_manifests` in the engine and in core get the same answers, for plain, `./`, trailing `/` and `/*` entries.
- `TreeAt::read` errors on a listed file `git show` cannot produce; a path the tree does not hold is `None`.
- The primary exemption and `workspace::holds_at` are gone, and the primary is read at older tags through the root's `[package]`.
- The design paragraph and the code agree on which crates are read, and the round records match the source.
- No file, commit message or added line names anything outside the repository or quotes anyone.

## Disposition

The branch goes up at bb0d1a2. Findings 1 to 8 are carried as follow-ups.
