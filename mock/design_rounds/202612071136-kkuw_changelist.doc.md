# doc changelist

Descends from `202612071136-kkuw_topic.no-test-changes-what-its-binary-shares.md`, the round's one
topic. No other flat topic is in `design_rounds/`.

## homma-fixture

### `crates/homma-fixture/DESIGN.md.tmpl`, section "A test alone in a child"

- ADD after the section's paragraph, one paragraph: the rule, no test changes a state of its
  process that another test of its binary can see, an environment variable, the current
  directory or the panic hook, and a test that must change one runs its body in a process of
  its own.
- ADD after it, one paragraph: `own_process`, beside `alone` and `passed`. It takes the test's
  module path and name; in the child it starts, which runs that test alone and is given a
  variable holding the test's full path, it answers true and the test goes on; anywhere else it
  starts that child, checks it with `passed`, answers false, and the test returns; a child whose
  test fails fails the test that started it; the variable holds the path so a test starting a
  child of its own for another purpose is not taken for the child.
- KEEP the section's existing paragraph as it is: it already says an environment variable the
  code reads belongs to one test, that it leaks to every other test thread when set in the test
  process, what `alone` and `passed` do, and that a variable only the child is given tells the
  two runs apart.

## Unchanged, and why

- Root `DESIGN.md.tmpl`: its line on `homma-fixture` already says the crate runs a test alone in
  a child, and the rule is the fixture's to state.
- `homma-core` and `homma-engine` templates: neither speaks of how its tests are run. The
  helper that hands a test the variables of a hook, `hand_a_hook_s_variables`, is named in no
  template; the root design's account of the reader of git clearing those variables stays as it
  is, since no production behaviour changes.
- `homma-api`, `homma-store`, `homma-org`: no test of theirs moves.

The source half moves the tests the topic lists, adds `own_process` and its two tests, and
changes no production code.
