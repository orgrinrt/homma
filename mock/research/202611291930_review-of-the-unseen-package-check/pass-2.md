# Review of the check over packages the registry never answered for, pass 2

Branch `work/homma-release-check-unseen` at cf8eb1f against `dev` at 9f33964; the new part is 02eef4b..cf8eb1f. The repository declares no canon, so `DEEPDIVE_release.md.tmpl` stands in for it. Nothing was built or run in this pass.

## Verdict

No blockers. Two should-fix items, both about what the partial-clone tests prove.

## Pass 1

Both should-fix items and the three nits are answered: the jsr and npm case of the union, the round record, the `t-p` entry, the wording at `DEEPDIVE_release.md.tmpl:366-367`, and the `BTreeSet` import. The split of `check.rs`, now 613 lines, is recorded as owed.

## Findings

1. **should-fix**, `release/check_clone_tests.rs:113-124`. The check over the partial clone does not run over a partial clone: the `names_at(&part, ..)` loop lazily fetches the only blobs the clone lacked before the check runs, so the findings compare two clones holding the same objects, while the design sentence it pins (`DEEPDIVE_release.md.tmpl:360-362`) is about the check. Fix: a second `--filter=blob:none` clone nothing has read, asserting right before the check that `v0.1.0:Cargo.toml`'s blob is among `rev-list --missing=print`, then compare the check's findings over it with the full clone's. Keep the listing comparison on the first clone.
2. **should-fix**, `release/check_clone_tests.rs:132-153`. The unfetchable-blob test stops at `TreeAt::read` and `crates_in` and never reaches `check`, so `.unwrap_or_default()` in place of the `?` at `check.rs:402` leaves every test green. Fix: clone with `--origin up` so the promisor is `up`, add `origin` pointing at the bare, break only `up`, and call `check` with `remote: "origin"`, asserting `Err(GitError::Missing(..))` naming `v0.1.0:Cargo.toml`, through a non-unwrapping sibling of `Repo::check_at`.
3. **nit**, `release/check_members_tests.rs:49,58`. `root()` and `git()` were made `pub(super)` but the new module uses neither; put them back.
4. **nit**, `release/check_clone_tests.rs:94`. The test's git inherits the environment, so an exported `GIT_NO_LAZY_FETCH=1` fails it as if the code regressed. Remove the variable for its git calls, or say so in its comment.

## Settled by reading

The tests touch no network; `file://` makes a local clone honour `--filter` and the bare sets `uploadpack.allowFilter`; the `--missing=print` guard fails loudly if the filter is ignored. Cleanup is sound. The named mutations fail the listing assertions. The deep dive's two new sentences match `tree.rs:92-99` and `check.rs:401-402`. Nothing names anything outside the repository or quotes anyone.

## Still needing a run

The check over an unread partial clone passing, and the test of finding 2 failing under the `check.rs:402` mutation.
