# doc changelist

Files the round of the topics `a-surface-key-is-one-row` and `one-generator-writes-every-place-twice-equal`, the only two topics filed for it. Four templates change; every other template is untouched.

## mock/DESIGN.md.tmpl

- ADD `## The surface of a seat`, a new section after `## The agent hooks` and before `## A nudge`: the kind `surface_key` homma ships and the content repository's rows of it; its fields; the five places and the writer of each, worked out from the form and the places only a person writes; a key the generator cannot reach and the list of what a person sets; the guarded prefixes and the line of a refusal; what is printable; the verb family `homma surface` (`write`, `check`, `show`, `by-hand`, `put`, `changes`); the place writer, its lock, its replacing write and its leaving every other key as it was; twice equal and equal to today, on a seat of one role until a value can differ by class; the change list a commit carries and the words of the blessing it ends on; drift and misses at a start; each law named as the test that holds it.
- CHANGE `## The agent hooks`: the registrations go to the project's local file through the place writer, beside the surface keys, under its lock and by its replacing write; a hook row's `place` puts it in the user settings instead. The rest of the section stands.
- CHANGE `## The command surface`: the listing gains `homma surface`.

## mock/crates/homma-api/DESIGN.md.tmpl

- CHANGE `## Configuration`: the `[agent]` paragraph says a hook row reads `place`, `project` unless set, `user` the other; the `[surface]` table is read as the configuration of the surface keys: `rows`, `guarded`, `permissions`, `blessing`, their defaults, a key it does not know refused.
- ADD `## Writing under a root`, after `## Where the files are`: a write under a root replaces the file, by a new file beside it renamed over it with its mode, and a root over the host's config directory is contained as the workspace's root is.

## mock/crates/homma-org/DESIGN.md.tmpl

- CHANGE `## Generation`: ADD a sub-section `### The surface keys`: homma's layer of kinds and the kind it declares, read through upstream mockspace's registry crate; the checks over the whole set of rows; the layout of a write, a function from rows to the keys of each place; the printer and what it never prints.

## mock/crates/homma-engine/README.md.tmpl

- CHANGE: the list of command families gains `surface`, which writes the surface keys of a seat to every place homma reaches, checks each place at a start, and lists what a person sets.

## Not changed, and why

- `mock/crates/homma-core`, `homma-store`, `homma-fixture`: the surface touches none of them.
- `cmd/config.rs` has no design text of its own to change; the topic finds it has no part in the surface.

## Sketches

None. No probe was needed: the registry crate's kind declarations and field types are read from its design on its trunk, and the round claims nothing about them that its source has to be run to show.
