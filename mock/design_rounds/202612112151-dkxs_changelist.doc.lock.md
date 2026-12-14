# doc changelist

The round of the eight flat topics in this tree, each with its section "At the head, 14 December 2026", and `what-the-design-leaves-open-of-a-built-file` with its section "Taking a release's rows, designed" too: `the-address-of-a-forge-releases-downloads`, `the-launchers-side-of-a-pin`, `the-release-table-in-a-manifest`, `the-repositorys-own-declaration-of-its-engine`, `the-rows-a-release-writes`, `the-rows-the-engine-manifest-reads`, `the-run-that-finishes-a-release-its-tag-began` and `what-the-design-leaves-open-of-a-built-file`. It answers `202612112151-dkxs_changelist.doc.deprecated.md`. It brings the design of the engine at a pin to what renki's trunk gives and to the release's order of steps, designs the verb that takes a release's rows into a consumer's manifest, and orders the parts of source the closed round `202612090325-l3aw` designed and did not build, with the address of a forge release's downloads and the verb.

The design it changes: `mock/DESIGN.md.tmpl` under "## A manifest entry an engine does not know" and "## The engine at a pin", and `mock/crates/homma-core/DEEPDIVE_release.md.tmpl` under "## A built file". The sketch it rests on is `202612141226_a-row-read-over-borrowed-text-through-the-manifests-toml-reader`, its probe, its output and its findings committed on this branch.

## The gates

- The design gate: no topic wants what a locked sentence forbids. Two locked sentences meet badly once renki's trunk is read: the deep dive's lines 893-894 at the round's start, the rows written through the manifest's own type, and its lines 899-900, a row of a file not attached leaving `url` out, which that type refuses. Both are changed below. The design's lines 5808-5810 and 5718-5722 at the round's start say a branch pin follows its branch on every run, which renki's lock makes untrue of a pin of the committed manifest; both are changed below.
- The design gate for the verb: the sentences on a consumer's rows (`### What a consumer owes`), on what a release's tag holds (the deep dive's `### The rows, and the tag that holds them`) and on trust (`### What a row is trusted for`) stand beside a verb that writes rows from a tag: the consumer still writes its own rows, by running the verb and committing what it wrote, and taking them from the tag trusts whoever may write the tags. One sentence becomes untrue, the open item that nothing here writes a consumer's rows into a manifest, and it is changed below.
- The suite: the manifest's reading of an entry it does not know is held by `mock/crates/homma-core/src/config/unread_tests.rs`, each test with a failing control, and `the_words_name_the_entries_and_what_the_pin_asks` (lines 58-77) asserts the branch words this round changes. The release's steps from the tag to the publish are held by `the_whole_release_bumps_merges_tags_releases_publishes_and_writes_badges` (`release/run_tests.rs:328`) and the order of the forge release, the attach and the publish by `release/run_attach_tests.rs`, each test naming in a comment the mutation that fails it. Two of them, at lines 19-31 and 79-124, assert the tag's message is the tag alone, the source changelist's interim reading, and are replaced when the rows are written. The attach in each forge is held by `forge/attach_wire_tests.rs`. The launcher's descriptor is held by `launcher/tests/descriptor_names_the_tree.rs`, with no test of a pin key. No sentence of parts 4 to 7 of the closed round, and none of the verb, has a test yet.

## renki's trunk against what homma needs of it

At renki `4593166`, unreleased, and `e1b9f2b`, which moves its member crates to their next release candidates, `renki-config` to `0.0.3-rc.2`, and changes no design sentence read here. renki's last release is `0.0.5-rc.6`, which the launcher and the engine take.

| homma needs | renki gives | where they differ |
|---|---|---|
| a pin key for the built file beside the five, from the manifest and the local file | `PinKeys::built`, `<prefix>_built` by `pin_keys!`, read from the layered read of the manifest, `Header` saying whether the layer is untracked | none in the key; the descriptor gets it with no edit. A `file:` row is judged by the layer's word, `meta.overlays.untracked`, `local`, `secret` and `private` by default, where homma said the local file |
| the row as one type in a crate the engine's manifest can take | `Built` in `renki-config`, `no_std`, every target, exactly `rev`, `url` and `sha256`, with `BuiltTable`, `Built::may_sit_in`, a parser for each kind and `serde` over borrowed text | the type borrows its text and `toml` 0.8 hands it none (the sketch); `url` is required, so a row with no `url` is no row of it; no release a registry serves holds it yet |
| a tag and a version resolved to a commit, an annotated tag peeled | `Resolved`, `Resolved::key_rev`, `Resolved::label`; a range under the version key; the lock `homma.lock`, `Locked` with a public `Locked::parse`; `homma pin`, `pin check`, `pin update` | renki adds the range and the lock; a pin of the committed manifest, a branch among them, moves only with its lock |
| the target the launcher was built for | `TARGET`, from `RENKI_TARGET` by a build script | none |
| an engine materialised from a row beside the build from source | `BuiltFile`, a `Backend` with `BuiltPlan`, under `builds/<digest>/bin/<engine>`, read by `curl` or from a `file:` path, under `Tool::built_limit` and `Tool::built_deadline`, a look at the executable format, eviction on an `exec` that fails as the file's, `HOMMA_NO_BUILT_ENGINE` | renki adds the format look, the eviction and the switch; it reads https by `curl` on the path |
| the order of the cases | steps 1 to 5 of "An engine read as a built file" | the same order, with the look as part of step 5 |

renki also says whoever writes a row computes its digest by the same crate it does; the release computes it with `ring`. SHA-256 is one function and the values agree, so nothing changes here; the sentence is renki's to word.

The launcher answers `homma pin` before any engine runs and refuses any third word but `check` and `update` (renki `mock/crates/renki/src/pin_query.rs:232-236`), so no engine verb can sit under `pin`.

## mock/DESIGN.md.tmpl

- CHANGE `## A manifest entry an engine does not know`, the paragraph on the words: FROM "on a branch, a run with the network builds the branch's tip, and an entry that tip does not list either is one no engine of the branch reads yet, or is misspelt" TO on a branch or a range, `homma pin update` moves the lock to the newest engine of it, and an entry that engine does not list either is one no engine of it reads yet, or is misspelt. Test: `the_words_name_the_entries_and_what_the_pin_asks` asserts `homma pin update` for a branch pin and a range pin, and not for a rev.
- CHANGE `### The pin and its built file`, the first paragraph: ADD a range under `homma_version`, resolved to the commit of the highest version inside it; ADD that a pin of the committed manifest is resolved once and kept in `homma.lock` beside it, which the repository commits and which moves only where the pin changes or by `homma pin update`, and that a pin of a layer git does not track is resolved on every run and locked nowhere; the lock, the range and the query are the launcher library's. Test: none of homma's; renki's tests hold it.
- CHANGE `### The pin and its built file`, the paragraph on `file:` rows: FROM the local file TO a layer git does not track, `homma.local.toml` among them, as the launcher library judges a layer by its word; ADD that a target's row is read whole from the highest layer holding it. Test: the manifest's `file:` test below.
- CHANGE `### The pin and its built file`, the paragraph on the row's type: the row is one type, held in the launcher library's crate of contracts, which builds on every target; the engine's manifest and its layers hold `homma_built` as a table and read each row through the kinds of that crate, since the type borrows its text and the manifest's reader hands it none; a `file:` row refused in a layer git tracks. Tests: the four of the manifest below, and a row with no `url` refused.
- CHANGE `### What a row is trusted for`, the last paragraph: FROM a landing reaching a clone when the pin moves, and at the next run under a branch pin, TO when the lock of its pin moves, by a change of the pin or by `homma pin update`, committed; a pin of an untracked layer reaching the branch's head at the next run with the network. Test: none of homma's; renki's lock tests hold it.
- CHANGE `### What the launcher does with a pin`: ADD to the second case a file this machine cannot run; ADD that `HOMMA_NO_BUILT_ENGINE`, set, takes no row, as for a manifest with no table. Test: none of homma's; renki's.
- CHANGE `### What homma needs of renki`: each item says what renki gives for it: `homma_built` by `pin_keys!`; the crate of contracts with a parser for each kind and the answer of whether a layer may hold a `file:` row; a tag, a version and a range resolved and locked; the target read from the launcher's own build; ADD that renki's trunk holds every item and homma takes them by the first release of renki and of its crate of contracts a registry serves with them, the launcher's and the engine's requirements moved together. Test: the launcher's below, and `tests/one_renki.rs` as it is.
- CHANGE `### What a consumer owes`: FROM the rows copied from the release's tag, moved with the pin, TO taken from the release's tag by `homma built take` and moved with the lock, a lock moved to another release taking no row until that release's rows are written beside it; ADD that the launcher reads an https row with `curl`, so a machine to be served the file has it on its path and one without builds from source. Test: the verb's below.
- ADD `### Taking a release's rows`, after `### What a consumer owes`:
  - `homma built take` writes the rows of the release a manifest's lock has moved to into that manifest; one call of a repository's own step is `homma pin update`, then `homma built take`, then a commit of `homma.lock` and `homma.toml`, and nothing in it asks anything. It moves no lock, builds and runs no engine, and commits nothing. Tests: the lock's bytes and the clone's commits unchanged by a call; no build and no engine run recorded.
  - It reads `homma.lock` through the launcher library's reader of it: the pin's url, its commit and its tag. `homma built take <tag>` names the tag where the lock holds none, a revision or a branch pin. Tests: a version pin's lock taken with no argument; a rev pin's lock refused with no argument and taken with its release's tag.
  - It fetches the tag alone from the url into a scratch repository removed after, and reads the tag's message after the tag's name, as the release writes it, each row through the kinds of the crate of contracts. Tests: over a fixture remote holding an annotated tag with rows, the rows read are the rows the release's writer wrote; the scratch repository is gone after the call, refused or not.
  - It writes the `homma_built` table of the committed manifest and nothing else of it: the table becomes exactly the tag's whole rows, a row of another commit or of a target the tag does not name taken out, and the manifest's comments, its order and every other table kept as they are. No layer is written, so a `file:` row of `homma.local.toml` keeps taking the place of the manifest's row of its target. It writes a table where none was, and the section on an entry an engine does not know holds for the clones that read it. Tests: a manifest with comments and other tables before and after `homma_built`, equal byte for byte outside the table; a row of the old commit and a target the tag lacks taken out; `homma.local.toml` unchanged; a manifest with no table gaining one.
  - Where the table already holds the tag's rows it writes nothing and says nothing; otherwise it says one line naming the tag and the targets written. Tests: a second call writing nothing and printing nothing; the first call's line.
  - It refuses, by one line each and the manifest left as it is: no lock, or a lock that does not read; a pin of a layer git does not track, which has no lock; a lock naming no tag with none given; a url that cannot be asked, or does not hold the tag; a tag that is not annotated, so holds no rows; a tag naming another commit than the lock's; a message holding no row; a malformed row, by the crate of contracts' line; a row naming a `file:` address, which the committed manifest does not take. A row without `url` is not written and is named, and where no row is whole the call refuses. Tests: one for each refusal, each leaving the manifest's bytes unchanged; a row without `url` beside a whole one, the whole one written and the other named; every row without `url` refused.
  - Rows taken this way trust what a copied row trusts, whoever may write the tags of the pin's url; the tag is checked against the lock's commit, so a tag moved after the lock was written is refused, and the repository's commit of the rows is the act of taking them. Test: the moved-tag refusal above.
- CHANGE `### Open`: FROM how a consumer's rows come to be those of the release its lock moved to TO the launcher reading a release's rows from its tag itself, so no manifest holds them, which is the launcher library's to design.
- CHANGE `### The tests that hold it`: the `file:` test FROM the local file TO a layer git tracks refused and `homma.local.toml` taken; ADD a row with no `url` refused; ADD the words of an unread entry under a branch or a range pin; ADD the verb's tests above; the launcher's test FROM its descriptor naming the built key TO its descriptor's built pin key being `homma_built` and equal to the `pin_key` the root manifest declares.

## mock/crates/homma-core/DEEPDIVE_release.md.tmpl

- CHANGE `### The rows, and the tag that holds them`, the first paragraph: `url` FROM the forge release's address of the file where it is attached TO, where the run attaches, the address the file will have on the forge release, the repository's web address followed by `/releases/download/<tag>/<file>`, the one form both forges serve a release's file at; FROM the rows written through the manifest's own type TO each field written through the kind the launcher library's crate of contracts holds for it, the kinds the engine's manifest reads a row with. Tests: the address for a GitHub and a Forgejo `base_url` and one ending in a slash; the tag's message read back field by field through those kinds; the same rows printed last.
- CHANGE the same section, the second paragraph: a pinning repository takes the rows from the tag with `homma built take`; a row of a file the run does not attach, or whose address is not https, leaves `url` out, and is no whole row, refused by every reader until its `url` is added; ADD that `url` is written at step 6, before step 7 attaches, so a file whose attach fails is named by an address that serves nothing until a run naming the tag's version attaches it, the launcher building from source meanwhile. Tests: no `[release] attach` leaving every `url` out; an http `base_url` leaving `url` out; an attach that fails leaving the tag's rows as written.
- CHANGE `### A release the tag began`: ADD that the rows it reads include a row without `url`. Test: a resumed run over a tag whose rows have no `url`, attaching nothing and finishing the release.

## What does not change

- `### When it is built, and from what`, `### Whether a workspace attaches`, the declaration and its refusals, the deep dive's `### Open` and `## What a release is`: read against renki's trunk and the trunk here, nothing of them is untrue.
- The later rounds on the trunk wrote two sentences beside the section, `### Every seat` (`mock/DESIGN.md.tmpl:3906-3914`), a start doing the same whether or not a built file can be had, and `### What a start takes away` (lines 4716-4718), the fetched file and its directory protected. Both agree with it, and renki's directory of a placed file, `builds/<digest>`, is the directory the second names. `diff` of the two governing sections at the closing of `202612090325-l3aw` against the round's start is empty.
- `## The command surface` lists groups and not every one; `built` is not added there, as `local` and `status` are not.

## The topics

- `the-address-of-a-forge-releases-downloads`: the deep dive's rows paragraph, as above. The forge's address form is a fact of the two forges, not read from this tree.
- `the-launchers-side-of-a-pin`: `### What homma needs of renki`, `### What the launcher does with a pin`, the trust paragraph and the launcher's test, as above.
- `the-release-table-in-a-manifest`: nothing. The design holds it whole; writing it is a workspace's.
- `the-repositorys-own-declaration-of-its-engine`: nothing in the design; its source part and its test are ordered below.
- `the-rows-a-release-writes`: the deep dive's rows paragraphs, as above.
- `the-rows-the-engine-manifest-reads`: the row's type paragraph, the `file:` paragraph and the tests, as above.
- `the-run-that-finishes-a-release-its-tag-began`: the one sentence on a row without `url`.
- `what-the-design-leaves-open-of-a-built-file`: `### Taking a release's rows`, `### What a consumer owes` and the open item, as above; the other items stay open as the topic says.

## A consumer's rows when its lock moves

The verb is the engine's, `homma built take`, named for the table it writes, since the launcher takes every call under `pin` before an engine runs. It writes rows after the lock moved and moves no lock, since the lock is the launcher library's and moves only by a change of the pin or by `homma pin update`. It writes the committed manifest and no layer, since the rows of a release are https rows and a layer's `file:` row stays one machine's. Reading the rows from the tag at resolve time, so no manifest holds them, stays the launcher library's to design in a round of its own. A consumer's own copy of them, with nothing of the engine's, is not taken.

## The tests the source owes

The forge address, in `homma-core`: the address for a GitHub and a Forgejo `base_url`, a `base_url` ending in a slash, and an http `base_url` giving no address.

The engine's manifest, in `homma-core`:

- `homma_built` with rows parses beside each pin form, a version pin, a range and a tag pin among them;
- each malformed row refused naming its key: a key that is no target triple, a missing field, a row with no `url` among them, an unknown field, a `rev` that is no full commit, a `sha256` that is no digest, a `url` neither https nor an absolute `file:`;
- a `file:` row refused in a layer git tracks and taken in `homma.local.toml`;
- a misspelt `homma_bulit` refused;
- the words of an unread entry naming `homma pin update` under a branch and a range pin, and not under a rev.

The release, in `homma-core`: the tag's message holding the rows after the tag's name, read back field by field, and the same rows printed last; with no `[release] attach` every `url` left out; an http `base_url` leaving `url` out; a resumed run over a tag whose rows have no `url`, and the tests of part 5 the closed round listed.

The verb, in `homma-core` and `homma-engine`, over a fixture remote holding annotated and lightweight tags, with a recorder for builds: the tests listed under `### Taking a release's rows` above.

The launcher, in `launcher/tests/`: `homma::TOOL.pin_keys.built` is `homma_built` and equals the `pin_key` of the root manifest's declaration.

## The source, in parts

In an order in which each part lands green alone.

1. The address of a file on a forge release, composed beside `forge::url::web`, with its tests. Waits on nothing.
2. The launcher and the engine moved to the release of renki that carries its trunk's pins, lock and built files, `renki`, `renki-config` and `renki-dirs` at the versions it is released at, the two requirements together; the launcher readme's line on pinning, with the range, the lock, `homma pin update` and `homma_built`; the words of an unread entry under a branch or a range pin, with their test. Waits on that release of renki and of its crate of contracts, served by the registry, `0.0.5-rc.7` with `renki-config` `0.0.3-rc.2` where those carry it.
3. The engine's manifest holding `homma_built` raw and reading each row through the crate of contracts, a `file:` row judged by `Built::may_sit_in`, with its tests. Waits on part 2.
4. The rows written into the tag's message at step 6, the address of part 1 where the run attaches, printed last and carried by `Released`; the two tests of the tag alone replaced. Waits on parts 1 and 3.
5. `homma built take`, with its tests. Waits on part 2 for the lock's reader, part 3 for the reading of a row through the kinds, and part 4 for the message its fixture tags hold.
6. The run that finishes a release its tag began, reading its rows, those without `url` among them. Waits on part 4.
7. This repository's declaration of its engine in the root manifest, and the launcher's test of its built key against it. Waits on parts 2 and 4, and on the engine's dependencies being reachable from the machine that releases.

## Another repository's part

- A release of renki, and of `renki-config`, carrying what its trunk holds at `e1b9f2b`, served by the registry: every part from 2 on waits on it.
- renki's sentence on the crate a row's digest is computed by.
- What the launcher says and refuses in each case, the lock, the range, the format look and their tests.
- The launcher reading a release's rows from its tag at resolve time, a round of renki's own.
- A consumer's pin form, lock, floor and the step that calls `homma pin update` and `homma built take`, and its install of the launcher on a fresh machine.

## Comparison to deprecated changelist

### the gates

The gates of the deprecated changelist stand. Added: the gate for the verb, which finds the open item on a consumer's rows untrue and nothing else contradicted, and a sentence that no test holds the verb yet.

### renki's trunk against what homma needs of it

The table stands, `PinKeys::built`, `pin_keys!`, `Header`, `Built`, `BuiltTable`, `Built::may_sit_in`, `Resolved`, `Resolved::key_rev`, `Resolved::label`, `Locked`, `TARGET`, `RENKI_TARGET`, `BuiltFile`, `Backend`, `BuiltPlan`, `Tool::built_limit`, `Tool::built_deadline` and `HOMMA_NO_BUILT_ENGINE` as it named them. It now reads renki at `e1b9f2b` too, which moves the member crates' versions and no design sentence; `Locked::parse` is named public, since the verb reads the lock through it; and the launcher's refusal of a third word under `pin` is said, since it decides the verb's name.

### mock/DESIGN.md.tmpl

Every change of the deprecated list stands. `### What a consumer owes` now names the verb; `### Taking a release's rows` is added with its tests; the open item on a consumer's rows becomes the launcher library's own reading of the tag; the tests list gains the verb's.

### mock/crates/homma-core/deepdive_release.md.tmpl

Every change stands, and the rows paragraph names the verb a pinning repository takes the rows with.

### what does not change

It stands, and says why `## The command surface` gains no line.

### the topics

It stands, and `what-the-design-leaves-open-of-a-built-file` now changes the verb's section too.

### a consumer's rows when its lock moves

The deprecated list left a choice of three ways open. The engine's verb is designed, the launcher's reading of the tag is the launcher library's later round, and a consumer's own copy is not taken; the section says why the name, the lock and the layer are as they are.

### the tests the source owes

Every test stands; the verb's are added.

### the source, in parts

The six parts stand in their order; the verb is added as part 5, after the rows are written, and the run that finishes a release and the declaration become parts 6 and 7. `Released` is still part 4's.

### another repository's part

It stands, reads renki at `e1b9f2b`, and adds the launcher's reading of the tag as renki's own round and the consumer's step that calls the verb.
