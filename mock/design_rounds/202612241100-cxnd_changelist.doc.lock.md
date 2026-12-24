# doc changelist

**Source topic:** `202612241100-cxnd_topic.a-function-named-enable-and-a-name-that-is-locked.md`.

## CHANGE: `mock/DESIGN.md.tmpl`, "The agent hooks"

- FROM a function named `builtin` taken away, TO that and one named `enable`, which is used only where the word does not work without it.
- NEW: the question whether the word works is a line of its own, and why.
- FROM the shell's options as they were, TO that where the startup file set none, and what is not where it did.
- NEW, in the tests: a function `enable` that ends the shell and one that prints, and a read-only `POSIXLY_CORRECT` alone and beside a function `builtin`.
