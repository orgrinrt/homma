# doc changelist

Descends from `202612071136-kkuw_topic.no-test-changes-what-its-binary-shares.md`, the round's one
topic. No other flat topic is in `design_rounds/`.

Revised after a read of the first source. What the read found, each tested against the source as
it stood, and what this design now says of it:

- A test of the fixture could not fail: nothing in it showed the body ran, or ran in another
  process. Now the parent holds the child to a mark only `own_process` writes there, and the
  fixture's tests show both a body that ran nowhere and a body that ran in the test process.
- A wrong name passed: given another test's name, that test ran in the child and the caller's
  body ran nowhere. Now `own_process` takes no name; it reads the test's path from its thread,
  and the mark is written only by the call that answered.
- The contract of the helper that hands a test the variables of a hook was a comment, and the
  writes were `unsafe` blocks in each test. Now every write goes through an `OwnProcess`, which
  only `own_process` makes, and the helper hands back the values and writes nothing.
- Nothing refused a new write in a test. Now a lint does, in the test code of every crate.
- The design did not say which way a variable that is the code's input goes. Now it does.

## homma-fixture

### `crates/homma-fixture/DESIGN.md.tmpl`, section "A test alone in a child"

- KEEP the section's first paragraph as it is: it already says an environment variable the code
  reads belongs to one test, that it leaks to every other test thread when set in the test
  process, what `alone` and `passed` do, and that a variable only the child is given tells the
  two runs apart.
- ADD after it, one paragraph: the rule, no test writes a state of its process that another
  test of its binary can see, an environment variable, the current directory or the panic hook;
  a test that must change one runs its body in a process of its own and makes the change through
  what that process hands it.
- ADD after it, one paragraph: `own_process` takes no argument. It is called on the test's own
  thread, which the runner names by the test's path, with one test thread as with many, and
  that path is the test it runs again, so a test cannot name another and a call from a thread
  that is no test's fails. In the child, given a variable holding the path, it answers with an
  `OwnProcess`; elsewhere it starts the child, waits, answers nothing, and the test returns. The
  parent fails the test unless the child passed, its output names the path as passed, and it
  left a mark naming its own process, written only where `own_process` answered.
- ADD after it, one paragraph: an `OwnProcess` is made only there and stays on its thread; every
  write of the shared state goes through its `set_var`, `remove_var`, `set_panic_hook` and
  `take_panic_hook`, and the fixture holds the one `unsafe` write. A helper hands back values
  and writes nothing. A variable that is the input of the code under test is set in the child
  through it, not given on the child's command, because one test sets, empties and takes away
  its variable in turn and a command's environment is fixed before the child starts.
- ADD after it, one paragraph: the lint `a-test-changes-its-process-only-in-its-own`, what it
  reads (a crate's `tests/`, `tests.rs` and `*_tests.rs` files, and every `#[cfg(test)]`
  module), what it refuses (a call of `set_var`, `remove_var` or `set_current_dir` of `std::env`
  and of `set_hook` or `take_hook` of `std::panic`), that a binary of one test is test code like
  the rest, and what it does not see: production code that changes such a state when a test
  calls it.
- ADD after it, one paragraph: a test that changes nothing of its own process and needs the
  child for something else still calls `alone` and `passed` itself. The five that do so now
  stay as they are, as none writes its own process's state: in `homma-core`, the end-to-end
  test of a layer-only hook in `hooks/shook/tests.rs` installs the hook's entrypoints in the
  child, which then runs them on a commit; in `homma-engine`, `cmd/answers/tests/mod.rs` places
  and modes the answers hook in the child and runs it here, `cmd/ask/cache_tests.rs` hands
  `GIT_DIR` to the child on its command alone, `cmd/surface/place_tests.rs` runs two children at
  once as two writers, each in a directory of its own, and `files_tests.rs` has the child hold a
  lock that the test then kills.

## Unchanged, and why

- Root `DESIGN.md.tmpl`: its line on `homma-fixture` already says the crate runs a test alone in
  a child, and the rule is the fixture's to state.
- `homma-core` and `homma-engine` templates: neither speaks of how its tests are run. The
  helper of `homma-core` that names the variables git hands a hook is named in no template; the
  root design's account of the reader of git clearing those variables stays as it is, since no
  production behaviour changes.
- `homma-api`, `homma-store`, `homma-org`: no template speaks of their tests.

The source half adds `own_process` and `OwnProcess` with their tests, moves every test the topic
lists and the two binaries of one test onto them, turns the helper of the hook's variables into
one that writes nothing, adds the lint with its failing cases, and changes no production code.
