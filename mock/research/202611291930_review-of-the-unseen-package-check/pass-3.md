# Review of the check over packages the registry never answered for, pass 3

Branch `work/homma-release-check-unseen` at 2364938 against `dev` at 9f33964; the new part is cf8eb1f..2364938. Round 202611291919 changes no design document; its tests are held to the deep dive's existing sentence on partial clones. Nothing was built or run in this pass.

## Verdict

Clean. Nothing blocks landing. One should-fix item for a follow-up, and one nit.

## Pass 2

All four findings are answered. The check runs over a fresh `--filter=blob:none` clone nothing has read, asserting both tag manifests missing right before it and comparing every finding with a full clone's (`check_clone_tests.rs:150-156`); the listing comparison runs over its own partial clone. `the_check_over_a_tag_it_cannot_fetch_is_an_error` breaks only the promisor remote and asserts `check`, through `Repo::try_check_at`, is `GitError::Missing` naming `v0.1.0:Cargo.toml`, which the oldest-first walk makes deterministic. `Repo::root` and `Repo::git` are private again. The tests' own git calls remove `GIT_NO_LAZY_FETCH`, and the helper says the check's own calls still inherit it.

## The fixture change

The added `description` in `m-macros`'s manifest on `dev` is used only by the partial-clone fixture, and it makes the test stronger: the blob `v0.1.1` holds for that manifest is now reachable only through the tag, so a read of local objects alone no longer finds it.

## Findings

1. **should-fix**, `check_clone_tests.rs:81`. Every lazy fetch in these tests runs over `file://` against a bare that sets only `uploadpack.allowFilter`. Fetching a blob by id works because protocol v2, the default, accepts any want; a machine whose git config pins `protocol.version=0` would refuse the lazy fetches, and the partial-clone test would fail as if the code had regressed. Fix: set `uploadpack.allowAnySHA1InWant true` on the bare beside `allowFilter`. This follows from upload-pack's behaviour and has not been observed.
2. **nit**, `check_clone_tests.rs:134`. The mutation comment says the listing runs over the first partial clone; it now runs over the second.

The split of `check.rs`, 613 lines, is still owed, as recorded before.

## Settled by reading

The tests use no network; each clone has its own temporary directory; `lacks` reads only trees and `rev-list --missing=print`, neither of which fetches. Commit subjects follow the convention. Nothing names anything outside the repository or quotes anyone.

## Still needing a run

The 801-pass suite, the lint gate, and the two recorded mutations.
