# source changelist

Descends from `202612090433-enhd_changelist.doc.lock.md`.

## mock/crates/homma-core/src/hooks/install.rs

- CHANGE `hooks_path`: the value it returns is resolved as the paragraph on the hooks path says. A
  relative value is joined to the root, then the longest ancestor of the result that exists is
  resolved through links and the rest is kept after it. A path with no existing ancestor is returned
  as it was joined.
- ADD a private function `resolved` that does the resolving, used by `hooks_path` only.
- ADD tests in the test module, each committed failing before the change:
  - `a_path_whose_parent_is_missing_is_read_inside_the_clone`: a relative value `tooling/hooks` and an
    absolute one under a directory that is not made, on a clone reached through a link; the reach
    names the file under the clone's own resolved path.
  - `a_path_through_a_link_to_the_clone_is_the_one_git_shook_generates`: the dispatcher directory set
    relative and absolute, on a clone reached through a link and with `.git/shook` not made yet; the
    reach is the unregistered kind.

## mock/crates/homma-core/src/hooks/install.rs and install/tests.rs

- MOVE the test module of `install.rs` into `install/tests.rs`, declared as `#[cfg(test)] mod tests;`
  the way `shook.rs` declares its own, so `install.rs` counts under the file-size line. The text of
  the tests moves alone: no test is added, removed or changed, and no behaviour changes. A name a
  moved test needs from the parent is raised only as far as `pub(super)`.

## mock/crates/homma-engine/src/cmd/gates.rs and gates/tests.rs

Before this change the gate held the paragraph on the hooks path for one spelling of the dispatcher
directory only: it compared the configured value with the directory as text, so a relative value, a
trailing slash, a `/./` step and a clone reached through a link all read as another tool's directory.
- CHANGE the check in the gate script: the configured value is resolved in the script the way
  `hooks_path` resolves it, a relative value against the repository's root, the longest existing
  ancestor through links, the rest kept after it, and the result is compared with the directory
  git-shook generates inside git's common directory. The script resolves it itself and does not ask
  `homma agent status`, since a gate generated for one version of homma is run against another, and a
  status without the fact would leave the gate refusing every commit. The comment over the comparison
  says this.
- ADD tests in `gates/tests.rs`, committed before the change and run against the script as it was.
  The first and the third loop over their spellings and stop at the first that fails, so only the
  relative spelling was seen failing; the others were not run alone against the old script. In the
  third, the reader's side of the trailing slash and the current directory step holds without the
  resolving, since a path comparison already takes those as equal, so those two spellings test the
  gate. The control passes before the change too:
  - `gate_e2e_a_spelling_of_git_shooks_directory_is_git_shooks_in_a_repo_with_neither_surface`: a
    relative value, a trailing slash, a `/./` step and a clone reached through a link, each in a
    repository with neither the mock directory nor the pin, each allowed.
  - `gate_e2e_git_shooks_directory_with_the_pin_and_no_mock_dir_names_the_mock_dir`: the control, with
    the pin and the dispatcher path and no mock directory, refused for the mock directory and not for
    the hooks path. It passes before the change too and holds the case as it was.
  - `the_gate_and_the_hooks_reader_agree_over_every_spelling`: for each of nine spellings, the gate
    counts the path as a surface exactly when `hooks_path` does not read it as git-shook's directory.
    The four above, the dispatcher directory as git-shook writes it, a link in the middle of the
    value, a value outside the clone with no link, a lookalike relative value and a relative value
    whose parent is not made.
- The four existing gate tests of the dispatcher directory are not changed.

## mock/crates/homma-core/src/hooks/install/tests.rs

- CHANGE `a_path_through_a_link_to_the_clone_is_the_one_git_shook_generates` to assert the install
  route through `install_on`, with a stand-in for git-shook that records its call: for the dispatcher
  directory the stand-in is called, for a value outside the clone it is not.
- ADD tests the paragraph covers and nothing held, each passing on the change above:
  - `a_link_in_the_middle_of_the_value_that_reaches_the_dispatcher_directory_is_git_shooks`
  - `a_value_outside_the_clone_with_no_link_is_not_git_shooks`
  - `a_linked_worktree_reads_the_value_against_its_own_root_and_shares_the_dispatcher_directory`

## mock/crates/homma-core/src/release/git_named_tests.rs

- CHANGE the two assertions on `hooks_dir` and `hooks_path` to compare against the canonical form of
  the temporary directory, since the value is now read as the directory it names. On a host with no
  link in the temporary directory's path the test passes before and after.

## mock/design_rounds/202612090433-enhd_topic.a-hooks-path-is-read-as-the-directory-it-names.md

- APPEND one section to the round's one topic, headed `What this topic withdraws, corrects and adds
  after the source was read`. The text above it is as it stood at the doc lock. The section withdraws
  the opening paragraph, the quoted words of a fault description and the sentences on a spread of
  commands; corrects what the topic says of the stop message; and adds that the gate reads the
  configured value as the directory it names, in its own script, with the decision not to ask
  `homma agent status` and the test that holds the gate and `hooks_path` to one answer.

## mock/test-history/default/homma-core.json and homma-engine.json

- The record a whole run of each crate leaves, committed after the tests above stand.

## Nothing else

`homma hook run` and the nudge marker are not changed. No dependency is added, and no test is
removed, ignored or weakened.
