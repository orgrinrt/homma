# doc changelist

The round of the eight flat topics in this tree, each with its section "At the head, 14 December 2026": `the-address-of-a-forge-releases-downloads`, `the-launchers-side-of-a-pin`, `the-release-table-in-a-manifest`, `the-repositorys-own-declaration-of-its-engine`, `the-rows-a-release-writes`, `the-rows-the-engine-manifest-reads`, `the-run-that-finishes-a-release-its-tag-began` and `what-the-design-leaves-open-of-a-built-file`. It brings the design of the engine at a pin to what renki's trunk gives and to the release's order of steps, and orders the four parts of source the closed round `202612090325-l3aw` designed and did not build, with the address of a forge release's downloads, which it left unbuilt too.

The design it changes: `mock/DESIGN.md.tmpl` under "## A manifest entry an engine does not know" and "## The engine at a pin", and `mock/crates/homma-core/DEEPDIVE_release.md.tmpl` under "## A built file". The sketch it rests on is `202612141226_a-row-read-over-borrowed-text-through-the-manifests-toml-reader`, its probe and its output committed on this branch.

## The gates

- The design gate: no topic wants what a locked sentence forbids. Two locked sentences meet badly once renki's trunk is read: the deep dive's lines 893-894, the rows written through the manifest's own type, and its lines 899-900, a row of a file not attached leaving `url` out, which that type refuses. Both are changed below. The design's lines 5808-5810 and 5718-5722 say a branch pin follows its branch on every run, which renki's lock makes untrue of a pin of the committed manifest; both are changed below.
- The suite: the manifest's reading of an entry it does not know is held by `mock/crates/homma-core/src/config/unread_tests.rs`, each test with a failing control, and `the_words_name_the_entries_and_what_the_pin_asks` (lines 58-77) asserts the branch words this round changes. The release's steps from the tag to the publish are held by `the_whole_release_bumps_merges_tags_releases_publishes_and_writes_badges` (`release/run_tests.rs:328`) and the order of the forge release, the attach and the publish by `release/run_attach_tests.rs`, each test naming in a comment the mutation that fails it. Two of them, at lines 19-31 and 79-124, assert the tag's message is the tag alone, the source changelist's interim reading, and are replaced when the rows are written. The attach in each forge is held by `forge/attach_wire_tests.rs`. The launcher's descriptor is held by `launcher/tests/descriptor_names_the_tree.rs`, with no test of a pin key. No sentence of parts 4 to 7 has a test yet.

## renki's trunk against what homma needs of it

At renki `4593166`, unreleased; renki's last release is `0.0.5-rc.6`, which the launcher and the engine take.

| homma needs | renki gives | where they differ |
|---|---|---|
| a pin key for the built file beside the five, from the manifest and the local file | `PinKeys::built`, `<prefix>_built` by `pin_keys!`, read from the layered read of the manifest, `Header` saying whether the layer is untracked | none in the key; the descriptor gets it with no edit. A `file:` row is judged by the layer's word, `meta.overlays.untracked`, `local`, `secret` and `private` by default, where homma said the local file |
| the row as one type in a crate the engine's manifest can take | `Built` in `renki-config`, `no_std`, every target, exactly `rev`, `url` and `sha256`, with `BuiltTable`, `Built::may_sit_in`, a parser for each kind and `serde` over borrowed text | the type borrows its text and `toml` 0.8 hands it none (the sketch); `url` is required, so a row with no `url` is no row of it; the crate keeps `0.0.3-rc.1` on its trunk while the published `0.0.3-rc.1` has none of it |
| a tag and a version resolved to a commit, an annotated tag peeled | `Resolved`, `Resolved::key_rev`, `Resolved::label`; a range under the version key; the lock `homma.lock`, `Locked`; `homma pin`, `pin check`, `pin update` | renki adds the range and the lock; a pin of the committed manifest, a branch among them, moves only with its lock |
| the target the launcher was built for | `TARGET`, from `RENKI_TARGET` by a build script | none |
| an engine materialised from a row beside the build from source | `BuiltFile`, a `Backend` with `BuiltPlan`, under `builds/<digest>/bin/<engine>`, read by `curl` or from a `file:` path, under `Tool::built_limit` and `Tool::built_deadline`, a look at the executable format, eviction on an `exec` that fails as the file's, `HOMMA_NO_BUILT_ENGINE` | renki adds the format look, the eviction and the switch; it reads https by `curl` on the path |
| the order of the cases | steps 1 to 5 of "An engine read as a built file" | the same order, with the look as part of step 5 |

renki also says whoever writes a row computes its digest by the same crate it does; the release computes it with `ring`. SHA-256 is one function and the values agree, so nothing changes here; the sentence is renki's to word.

## mock/DESIGN.md.tmpl

- CHANGE `## A manifest entry an engine does not know`, the paragraph on the words: FROM "on a branch, a run with the network builds the branch's tip, and an entry that tip does not list either is one no engine of the branch reads yet, or is misspelt" TO on a branch or a range, `homma pin update` moves the lock to the newest engine of it, and an entry that engine does not list either is one no engine of it reads yet, or is misspelt. Test: `the_words_name_the_entries_and_what_the_pin_asks` asserts `homma pin update` for a branch pin and a range pin, and not for a rev.
- CHANGE `### The pin and its built file`, the first paragraph: ADD a range under `homma_version`, resolved to the commit of the highest version inside it; ADD that a pin of the committed manifest is resolved once and kept in `homma.lock` beside it, which the repository commits and which moves only where the pin changes or by `homma pin update`, and that a pin of a layer git does not track is resolved on every run and locked nowhere; the lock, the range and the query are the launcher library's. Test: none of homma's; renki's tests hold it.
- CHANGE `### The pin and its built file`, the paragraph on `file:` rows: FROM the local file TO a layer git does not track, `homma.local.toml` among them, as the launcher library judges a layer by its word; ADD that a target's row is read whole from the highest layer holding it. Test: the manifest's `file:` test below.
- CHANGE `### The pin and its built file`, the paragraph on the row's type: the row is one type, held in the launcher library's crate of contracts, which builds on every target; the engine's manifest and its layers hold `homma_built` as a table and read each row through the kinds of that crate, since the type borrows its text and the manifest's reader hands it none; a `file:` row refused in a layer git tracks. Tests: the four of the manifest below, and a row with no `url` refused.
- CHANGE `### What a row is trusted for`, the last paragraph: FROM a landing reaching a clone when the pin moves, and at the next run under a branch pin, TO when the lock of its pin moves, by a change of the pin or by `homma pin update`, committed; a pin of an untracked layer reaching the branch's head at the next run with the network. Test: none of homma's; renki's lock tests hold it.
- CHANGE `### What the launcher does with a pin`: ADD to the second case a file this machine cannot run; ADD that `HOMMA_NO_BUILT_ENGINE`, set, takes no row, as for a manifest with no table. Test: none of homma's; renki's.
- CHANGE `### What homma needs of renki`: each item says what renki gives for it: `homma_built` by `pin_keys!`; the crate of contracts with a parser for each kind and the answer of whether a layer may hold a `file:` row; a tag, a version and a range resolved and locked; the target read from the launcher's own build; ADD that renki's trunk holds every item and homma takes them by the first release of renki and of its crate of contracts a registry serves with them, the launcher's and the engine's requirements moved together. Test: the launcher's below, and `tests/one_renki.rs` as it is.
- CHANGE `### What a consumer owes`: FROM it moves the two together TO it moves its rows with its lock, a lock moved to another release taking no row until that release's rows are written beside it; ADD that the launcher reads an https row with `curl`, so a machine to be served the file has it on its path and one without builds from source. Test: none; a consumer's.
- CHANGE `### Open`: ADD how a consumer's rows come to be the rows of the release its lock moved to; they are in the release's tag and nothing here writes them into a manifest.
- CHANGE `### The tests that hold it`: the `file:` test FROM the local file TO a layer git tracks refused and `homma.local.toml` taken; ADD a row with no `url` refused; ADD the words of an unread entry under a branch or a range pin; the launcher's test FROM its descriptor naming the built key TO its descriptor's built pin key being `homma_built` and equal to the `pin_key` the root manifest declares.

## mock/crates/homma-core/DEEPDIVE_release.md.tmpl

- CHANGE `### The rows, and the tag that holds them`, the first paragraph: `url` FROM the forge release's address of the file where it is attached TO, where the workspace attaches, the address the file will have on the forge release, the repository's web address followed by `/releases/download/<tag>/<file>`, the one form both forges serve a release's file at; FROM the rows written through the manifest's own type TO each field written through the kind the launcher library's crate of contracts holds for it, the kinds the engine's manifest reads a row with. Tests: the address for a GitHub and a Forgejo `base_url` and one ending in a slash; the tag's message read back field by field through those kinds; the same rows printed last.
- CHANGE the same section, the second paragraph: a row of a file the run does not attach, or whose address is not https, leaves `url` out, and is no whole row, refused by every reader until its `url` is added; ADD that `url` is written at step 6, before step 7 attaches, so a file whose attach fails is named by an address that serves nothing until a run naming the tag's version attaches it, the launcher building from source meanwhile. Tests: no `[release] attach` leaving every `url` out; an http `base_url` leaving `url` out; an attach that fails leaving the tag's rows as written.
- CHANGE `### A release the tag began`: ADD that the rows it reads include a row without `url`. Test: a resumed run over a tag whose rows have no `url`, attaching nothing and finishing the release.

## What does not change

- `### When it is built, and from what`, `### Whether a workspace attaches`, the declaration and its refusals, the deep dive's `### Open` and `## What a release is`: read against renki's trunk and the trunk here, nothing of them is untrue.
- The later rounds on the trunk wrote two sentences beside the section, `### Every seat` (`mock/DESIGN.md.tmpl:3906-3914`), a start doing the same whether or not a built file can be had, and `### What a start takes away` (lines 4716-4718), the fetched file and its directory protected. Both agree with it, and renki's directory of a placed file, `builds/<digest>`, is the directory the second names. `diff` of the two governing sections at the closing of `202612090325-l3aw` against the head is empty.

## The topics

- `the-address-of-a-forge-releases-downloads`: the deep dive's rows paragraph, as above. The forge's address form is a fact of the two forges, not read from this tree.
- `the-launchers-side-of-a-pin`: `### What homma needs of renki`, `### What the launcher does with a pin`, the trust paragraph and the launcher's test, as above.
- `the-release-table-in-a-manifest`: nothing. The design holds it whole; writing it is a workspace's.
- `the-repositorys-own-declaration-of-its-engine`: nothing in the design; its source part and its test are ordered below.
- `the-rows-a-release-writes`: the deep dive's rows paragraphs, as above.
- `the-rows-the-engine-manifest-reads`: the row's type paragraph, the `file:` paragraph and the tests, as above.
- `the-run-that-finishes-a-release-its-tag-began`: the one sentence on a row without `url`.
- `what-the-design-leaves-open-of-a-built-file`: the open list gains a consumer's rows; the other items stay open as the topic says.

## A consumer's rows when its lock moves

The design says a consumer copies its rows from the release's tag and moves them with its pin (`### What a consumer owes`), and is silent on any step that writes them. renki moves the lock and writes no row. Searched: `cargo mock search` over the design for the pin moving, the rows copied from the tag and the consumer's rows, which found only this section and the closed round's sentence that a consumer's rows are the consumer's.

A choice of intent, left open here: who writes a consumer's rows.

- A verb of the engine: given the pin's url and the tag of the locked commit, it fetches the tag alone, reads its message's rows through the kinds of renki's crate of contracts, and writes the whole rows into the manifest, a row without `url` named and not written, a tag of another commit refused. The consumer's own step runs it after `homma pin update` and commits the two. Its tests: a fixture remote with an annotated tag holding rows, a tag that is not annotated, a tag of another commit than the lock's, a row without `url`.
- The launcher library: it reads the rows from the tag when it resolves the pin and keeps them in the lock, so no consumer writes a row. This is renki's to design, and it moves what is trusted from the consumer's commit to whoever may write the tag.
- The consumer: its own step copies them, and nothing of homma or renki writes them.

## The tests the source owes

The forge address, in `homma-core`: the address for a GitHub and a Forgejo `base_url`, a `base_url` ending in a slash, and an http `base_url` giving no address.

The engine's manifest, in `homma-core`:

- `homma_built` with rows parses beside each pin form, a version pin, a range and a tag pin among them;
- each malformed row refused naming its key: a key that is no target triple, a missing field, a row with no `url` among them, an unknown field, a `rev` that is no full commit, a `sha256` that is no digest, a `url` neither https nor an absolute `file:`;
- a `file:` row refused in a layer git tracks and taken in `homma.local.toml`;
- a misspelt `homma_bulit` refused;
- the words of an unread entry naming `homma pin update` under a branch and a range pin, and not under a rev.

The release, in `homma-core`: the tag's message holding the rows after the tag's name, read back field by field, and the same rows printed last; with no `[release] attach` every `url` left out; an http `base_url` leaving `url` out; a resumed run over a tag whose rows have no `url`, and the tests of part 5 the closed round listed.

The launcher, in `launcher/tests/`: `homma::TOOL.pin_keys.built` is `homma_built` and equals the `pin_key` of the root manifest's declaration.

## The source, in parts

In an order in which each part lands green alone.

1. The address of a file on a forge release, composed beside `forge::url::web`, with its tests. Waits on nothing.
2. The launcher and the engine moved to the release of renki that carries its trunk's pins, lock and built files, `renki`, `renki-config` and `renki-dirs` at the versions it is released at, the two requirements together; the launcher readme's line on pinning, with the range, the lock, `homma pin update` and `homma_built`; the words of an unread entry under a branch or a range pin, with their test. Waits on that release of renki and of its crate of contracts, served by the registry.
3. The engine's manifest holding `homma_built` raw and reading each row through the crate of contracts, a `file:` row judged by `Built::may_sit_in`, with its tests. Waits on part 2.
4. The rows written into the tag's message at step 6, the address of part 1 where the workspace attaches, printed last and carried by `Released`; the two tests of the tag alone replaced. Waits on parts 1 and 3.
5. The run that finishes a release its tag began, reading its rows, those without `url` among them. Waits on part 4.
6. This repository's declaration of its engine in the root manifest, and the launcher's test of its built key against it. Waits on parts 2 and 4, and on the engine's dependencies being reachable from the machine that releases.

## Another repository's part

- A release of renki, and of `renki-config`, carrying what its trunk holds at `4593166`, served by the registry: every part from 2 on waits on it.
- renki's sentence on the crate a row's digest is computed by.
- What the launcher says and refuses in each case, the lock, the range, the format look and their tests.
- A consumer's rows, pin form, lock and floor, and its install of the launcher on a fresh machine.
