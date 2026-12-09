# source changelist

Descends from `202612090433-enhd_changelist.doc.lock.md`.

## mock/crates/homma-core/src/hooks/install.rs

- CHANGE `hooks_path`: the value it returns is resolved as the paragraph on the hooks path says. A
  relative value is joined to the root, then the longest ancestor of the result that exists is
  resolved through links and the rest is kept after it. A path with no existing ancestor is returned
  as it was joined.
- ADD a private function `resolved` that does the resolving, used by `hooks_path` only.
- ADD tests in the same file's test module, each committed failing before the change:
  - `a_path_whose_parent_is_missing_is_read_inside_the_clone`: a relative value `tooling/hooks` and an
    absolute one under a directory that is not made, on a clone reached through a link; the reach
    names the file under the clone's own resolved path.
  - `a_path_through_a_link_to_the_clone_is_the_one_git_shook_generates`: the dispatcher directory set
    relative and absolute, on a clone reached through a link and with `.git/shook` not made yet; the
    reach is the unregistered kind, and an install in the clone takes the route through git-shook.

## mock/crates/homma-core/src/hooks/install.rs and install/tests.rs

- MOVE the test module of `install.rs` into `install/tests.rs`, declared as `#[cfg(test)] mod tests;`
  the way `shook.rs` declares its own, so `install.rs` counts under the file-size line. The text of
  the tests moves alone: no test is added, removed or changed, and no behaviour changes. A name a
  moved test needs from the parent is raised only as far as `pub(super)`.

## Nothing else

`homma hook run`, the readiness gate script and the nudge marker are not changed. No dependency is
added, and no test is removed, ignored or weakened.
