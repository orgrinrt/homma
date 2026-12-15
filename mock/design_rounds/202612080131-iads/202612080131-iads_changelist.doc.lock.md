# doc changelist

Descends from `202612080131-iads_topic.the-check-on-a-test-s-process-reads-what-it-refuses.md` and
`202612080131-iads_topic.what-the-check-says-of-a-file-it-cannot-parse-and-of-a-spelling.md`, the
round's two topics. No other flat topic is in `design_rounds/`.

Revised after the source was read against the locked text: the paragraph on the check said a write
is refused however the file spells the path and that a file that does not parse is a finding, and the
source did less on both. The second topic decides each, and the paragraph now says what is built:
- CHANGE the paragraph on the check: a raw identifier and a comment inside a path are read as the
  name and the path they spell; a path through a name a `use` of any file of the crate gave the
  module, or gave to such a name in turn, is refused; a bare call is refused with a turbofish or in
  parentheses; a macro body is read like the rest, a `use` in it included, and a function defined in
  it is no call. A file the parser returns nothing for, one that cannot be read as text, and one with
  a syntax error whose region holds a write's name or one of `env`, `panic`, `cfg`, `mod` and `use`,
  are findings; a syntax error elsewhere is none, and the paragraph says why.
- The paragraph on `OwnProcess` is as the first revision left it.

## homma-fixture

### `crates/homma-fixture/DESIGN.md.tmpl`, section "A test alone in a child"

- CHANGE the first sentence of the paragraph on `OwnProcess`: it is made once a process, and a
  second call in the child, from the test's own thread or from a thread the test body named for
  the test, fails, and the test with it where it was started. The sentence that it stays on the
  thread it was made on stays. The paragraph's other sentences, on the `unsafe` writes and the
  caller's promise, stay as the previous round locked them: the promise that no other thread
  touches the environment remains the caller's.
- CHANGE the paragraph on the check: what holds `test` in a gate (an atom not under a `not`, never
  a name-value pair, an inner `cfg` included); that a path is refused however the file spells it,
  through an alias a `use` gave the module; that a bare call is refused and that this includes a
  function of the file's own that shares the name; that a `use` is read whatever the shape of its
  groups; that the body of a macro definition and the arguments of a macro call are read by their
  tokens; and that the check never passes a tree it read nothing of. It still names no check.
- KEEP every other paragraph of the section as it is, among them the paragraph on what the check
  does not read.

## What the locked design already said, and so changes in no sentence

- A bare call of one of the five names is refused: the paragraph on the check says it, in the words
  "a call of one of those names bare". A function of the file's own that shares a name is such a
  call. The changelist makes it explicit in one clause and the source half holds it by a case; the
  behaviour stays.
- A `use` brings a write in "renamed or by a glob": a glob inside a group with `self` or a named
  item is a glob. The source reads it rightly; the sentence holds.

## Unchanged, and why

- Root `DESIGN.md.tmpl`, `homma-core` and `homma-engine` templates: none speaks of the witness or
  the check.
- The check's own file and the changelists of the earlier rounds keep the check's name; the template
  names none.

The source half changes the check's file and its tests, `own_process` in `homma-fixture` and its
tests, and each test of the tree that the stricter check newly refuses; it changes no production
code.
