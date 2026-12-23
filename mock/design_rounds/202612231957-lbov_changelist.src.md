# src changelist

The source of `202612231957-lbov_changelist.doc.lock.md`. Tests first, each seen failing over the source before it.

## CHANGE: `mock/crates/homma-core/src/release/git/destination.rs`

- NEW `PushedTo::named`, the destination of a remote the caller names. `PushedTo::of` finds the remote a branch is pushed to and answers through it.

## CHANGE: `mock/crates/homma-core/src/swap.rs`

- `swap_file` pushes through `PushedTo`, and where the push does not go through it asks where the branch is, FROM three phrases looked for in the push's words. `refused_as_moved` is gone.

## CHANGE: `mock/crates/homma-core/src/swap/tests.rs`

- NEW: a push refused by a remote whose address holds the words of a lost race is a refusal; a push that says it failed after the write landed is landed.

## CHANGE: `mock/crates/homma-core/src/release/git/remote.rs`

- NEW `tag_object`, the object a tag names on a remote.

## CHANGE: `mock/crates/homma-core/src/release/git.rs`

- `fetch_tag_object` answers what `tag_object` says and fetches it with `FETCH_HEAD` neither read nor written.

## CHANGE: `mock/crates/homma-core/src/release/git_tests.rs`

- NEW: the tag's object beside what another session's fetch wrote, and a tag the remote has not got.

## CHANGE: `mock/crates/homma-core/src/release/writes.rs`

- NEW `BodyFile`, the body as a new file of the clone's git directory, taken away when it is dropped. `ByRoute::release` hands its path to the route, FROM the variable `FR_NOTES`, and `ByRoute::ask` takes no variables any more.

## CHANGE: `mock/crates/homma-core/src/release/run_route_body_tests.rs`

- NEW: a route that is run is handed a body no variable holds, with the file gone after it whether the route went through or failed; and a file already there is refused and left.

## CHANGE: `mock/crates/homma-core/src/release/run_tests.rs`

- The stand-in for the route reads the body from the file it is handed; the new module is declared.

## CHANGE: `mock/crates/homma-core/src/release/history.rs`

- `retarget` reads the old tag's message through `git::tag_message`.

## CHANGE: `mock/crates/homma-core/src/release/history_tests.rs`

- NEW: a signed orphan is tagged again with its message and not its signature.

## CHANGE: `mock/crates/homma-core/src/release/run_route_refusal_tests.rs`

- A route that says it made a tag and made none is refused by the remote's answer that it has no such tag, FROM by the fetch.

## CHANGE: `mock/crates/homma-engine/src/cmd/release/route_tests.rs`

- The release asked of the route is asked in a repository, since the body is a file of its git directory, and the call is held to naming that file.
