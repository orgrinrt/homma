# Review of the member check, pass 1

Branch `work/homma-release-check-member` at 6248165 against `dev` at 9f5c112.

## Verdict

Blockers found.

## Findings

1. **blocker**, `mock/crates/homma-core/src/release/workspace.rs:132` over `git.rs:474`. Where git cannot read a tag's tree, the error is swallowed, and an error at the newest tag goes silent. `git::show` maps any non-zero exit to `None`, and a bad or unreadable rev exits 128 just as a missing path does (`git show v-nope:Cargo.toml` and `git show HEAD:no/such/Cargo.toml` both exit 128). So `holds_at` returns `Ok(false)`, and `check.rs:441` skips the member. Before this branch a `None` here muted only `man.version.matches`; now it turns a blocking `reg.unpublished` into silence. Fix: decide presence with `git::tracked_at` (`git.rs:464`), which errors on a bad rev, since `git ls-tree <rev> -- <path>` exits 0 with nothing for a missing path. Read it once per tag, outside the package loop. Add a test that a rev git cannot read is an error.
2. **blocker**, `check.rs:434-442`. Whether a tag released a member is decided by the member's current manifest path, which is wrong both ways. A member at `m-macros/` in `v0.1.1`, never published and since moved to `crates/m-macros/`, is absent at its current path at that tag, so the half-done release goes unreported. A directory that held `m-mac` at `v0.1.1` (published) and holds `m-macros` now is present at the tag, so the check reports "`v0.1.1` is not on crates-io as m-macros" as an error and blocks every release, the deadlock this branch is meant to end. The same gap covers a root `Cargo.toml` present at a tag without the `[package]` it holds now. Fix: key on the package, not the path. Ask whether the tag's tree holds a publishable manifest whose package name is the name being checked, by giving `packages::crates` a source (the working tree, or a rev read through `tracked_at` and `show`), never a second manifest reader in the check.
3. **should-fix**, `check.rs:437`. No test covers the primary exemption: the only virtual-workspace fixture tags once with `crates/w/Cargo.toml` already present, so removing the filter likely leaves the suite green. Add a test for a repository released at `v0.1.0` as a root package that then became virtual with its primary at `crates/w`, the primary unpublished at `v0.1.0`, asserting the warning stands.
4. **should-fix**, `check_members_tests.rs:199`. The test covers only a root that is a `[package]`. Add the `[workspace.package] version` root with no `[package]`, where every crate passes through the new filter, and the move and rename cases of finding 2.
5. **nit**, `DEEPDIVE_release.md.tmpl:352`. "A member is read only against the tags whose tree holds it" reads as every member, but riders and own-line members never reach this loop. Say it is the members of a workspace whose root carries the version, and, once finding 2 is fixed, "holds the package" rather than "holds its manifest".
6. **nit**, `check.rs` was past 500 lines before this branch (578) and is 596 now. The split is owed regardless.

The round records, commit subjects and added lines name nothing outside the repository and quote nobody.
