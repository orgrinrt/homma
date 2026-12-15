# doc changelist

The round of the eight flat topics in this tree, each with its section "At the head, 14 December 2026": `the-address-of-a-forge-releases-downloads`, `the-launchers-side-of-a-pin`, `the-release-table-in-a-manifest`, `the-repositorys-own-declaration-of-its-engine`, `the-rows-a-release-writes`, `the-rows-the-engine-manifest-reads`, `the-run-that-finishes-a-release-its-tag-began` and `what-the-design-leaves-open-of-a-built-file`; and the sections appended since: "Taking a release's rows, designed" and "The pin and its rows moved in one write" of `what-the-design-leaves-open-of-a-built-file`, "One reader of a row and of a layer" of `the-rows-the-engine-manifest-reads`, and "What renki exports before its candidate" of `the-launchers-side-of-a-pin`. It answers `202612112151-dkxs_changelist.doc.deprecated.2.md`. It brings the design of the engine at a pin to what renki's trunk gives and to the release's order of steps, makes the engine's reading of a row and of a layer the launcher library's own, designs the verb that moves a repository's pin to a release together with that release's rows, names what renki exports for both, and orders the parts of source.

The design it changes: `mock/DESIGN.md.tmpl` under "## A manifest entry an engine does not know" and "## The engine at a pin", and `mock/crates/homma-core/DEEPDIVE_release.md.tmpl` under "## A built file". The sketch it rests on is `202612141226_a-row-read-over-borrowed-text-through-the-manifests-toml-reader`, its probe, its output and its findings committed on this branch: `toml` 0.8 hands renki's kinds no borrowed text, which is one more reason the engine reads through renki's own reader and not through its own manifest type.

## The gates

- The design gate: no topic wants what a locked sentence forbids. Locked sentences changed because renki's trunk makes them untrue: the deep dive's rows written through the manifest's own type and the row of a file not attached leaving `url` out, which that type refuses; the design's sentences that a branch pin follows its branch on every run, which renki's lock makes untrue of a pin of the committed manifest.
- The design gate for the verb: the sentences on a consumer's rows (`### What a consumer owes`), on what a release's tag holds (the deep dive's `### The rows, and the tag that holds them`) and on trust (`### What a row is trusted for`) stand beside an engine verb that writes a repository's pin and rows from a release's tag. Untrue at the head and changed below: the verb that writes rows after the lock moved, whose lock check and whose "builds and runs no engine" hide the build `homma pin update` makes first; the trust sentence that a moved tag is refused, which holds only for a tag moved to another commit; and the engine's reading of a row and of a layer beside the launcher's, which disagrees with it once a repository holds a layer the engine does not declare.
- The suite: the manifest's reading of an entry it does not know is held by `mock/crates/homma-core/src/config/unread_tests.rs`, each test with a failing control, and `the_words_name_the_entries_and_what_the_pin_asks` (lines 58-77) asserts the words this round changes. The release's steps from the tag to the publish are held by `the_whole_release_bumps_merges_tags_releases_publishes_and_writes_badges` (`release/run_tests.rs:328`) and the order of the forge release, the attach and the publish by `release/run_attach_tests.rs`, each test naming in a comment the mutation that fails it. Two of them, at lines 19-31 and 79-124, assert the tag's message is the tag alone, the source changelist's interim reading, and are replaced when the rows are written. The attach in each forge is held by `forge/attach_wire_tests.rs`. The launcher's descriptor is held by `launcher/tests/descriptor_names_the_tree.rs`, with no test of a pin key. No sentence of the parts the closed round left, and none of the verb, has a test yet.

## renki's trunk against what homma needs of it

At renki `4593166`, and `e1b9f2b`, which moves its member crates to their next release candidates, `renki-config` to `0.0.3-rc.2`, `renki-manifest` and `renki-manifest-serde` to `0.0.1-rc.2`, and changes no design sentence read here. renki's last release is `0.0.5-rc.6`, which the launcher and the engine take.

| homma needs | renki gives | where they differ |
|---|---|---|
| a pin key for the built file beside the five, from the manifest and its layers | `PinKeys::built`, `<prefix>_built` by `pin_keys!`, read from the layered read of the manifest; `Header` reading the pin and whether its layer is untracked | none in the key; the descriptor gets it with no edit. `Header::parse` takes a whole `Tool`, which the engine does not hold, for its key names |
| the row as one type in a crate the engine's manifest can take | `Built` in `renki-config`, `no_std`, every target, exactly `rev`, `url` and `sha256`, with `BuiltTable` walking one layer's table, `Built::may_sit_in`, `Meta::untracked`, a parser for each kind and `serde` over borrowed text | the walk of every layer with the base's untracked words is the launcher's private `Table::of_layers` and `untracked_words`; the room grown until a manifest's read fits is the launcher's private `with_manifest`; `url` is required, so a row with no `url` is no row of it |
| a tag and a version resolved to a commit, an annotated tag peeled | `Resolved`, `Resolved::key_rev`, `Resolved::label`; a range under the version key; the lock `homma.lock`, `Locked` with a public `Locked::parse`; `homma pin`, `pin check`, `pin update`; a pin's text changed moving the lock at the next run | renki adds the range and the lock; a pin of the committed manifest, a branch among them, moves only with its lock. The url a pin resolved against is not told to the engine |
| the target the launcher was built for | `TARGET`, from `RENKI_TARGET` by a build script | none |
| an engine materialised from a row beside the build from source | `BuiltFile`, a `Backend` with `BuiltPlan`, under `builds/<digest>/bin/<engine>`, read by `curl` or from a `file:` path, under `Tool::built_limit` and `Tool::built_deadline`, a look at the executable format, eviction on an `exec` that fails as the file's, `HOMMA_NO_BUILT_ENGINE` | renki adds the format look, the eviction and the switch; it reads https by `curl` on the path |
| the order of the cases | steps 1 to 5 of "An engine read as a built file" | the same order, with the look as part of step 5 |

renki also says whoever writes a row computes its digest by the same crate it does; the release computes it with `ring`. SHA-256 is one function and the values agree, so nothing changes here; the sentence is renki's to word.

The launcher answers `homma pin` before any engine runs and refuses any third word but `check` and `update` (renki `mock/crates/renki/src/pin_query.rs:232-236`), so no engine verb can sit under `pin`.

### The one reader

The engine cannot read `homma_built` of the stacked manifest, judge a `file:` row's layer, read the pin, or know the url the pin resolved against, through renki's public items at `e1b9f2b` alone without writing the launcher's private glue a second time. renki's part, each replacing what the launcher holds privately, and each needed before renki's candidate is cut:

- `renki-config`: `impl<'a, St: Store> Stack<'a, St> { pub fn untracked(&self) -> Maybe<Literal<'a, St>> }`, the base layer's untracked words, replacing `renki::manifest::untracked_words`.
- `renki-config`: `pub struct StackedBuilt<'a, St: Store>`, `pub fn new(stack: Stack<'a, St>, key: &'a str) -> Self` and `pub fn step(&mut self) -> Maybe<Outcome<(Part<'a>, Target<'a>, Built<'a>), BadBuilt<'a>>>`: every layer's rows lowest first, a `file:` row of a layer the untracked words do not name refused as `BadBuilt::Tracked`, replacing the loop of `renki::built_table::Table::of_layers`, which then folds it.
- `renki`: `pub fn with_manifest<R>(path: &Path, with: impl for<'x> FnOnce(Stack<'x, Toml>) -> Result<R, String>) -> Result<R, String>` and `pub fn with_toml<R>(text: &str, with: impl for<'x> FnOnce(TomlDocument<'x>) -> Result<R, String>) -> Result<R, String>`: a manifest with every layer, and one text, read into a room grown until the read fits, making public what `renki::read::with_manifest` does for the launcher.
- `renki`: `impl Header { pub fn of_keys(keys: &PinKeys, stack: &Stack<'_, Toml>) -> Header }`, which `Header::parse` calls with its tool's keys.
- `renki`: `<SHORT>_ENGINE_URL` handed to the engine beside `<SHORT>_ENGINE_COMMIT`, the url the pin resolved against, removed wherever the commit is.

homma's side on those exports: the engine reads its manifest's `homma_built` through `with_manifest` and `StackedBuilt`, reads the pin through `Header::of_keys` with `pin_keys!("homma")`, and reads a tag's message through `with_toml` and `BuiltTable`. Its own manifest type passes `homma_built` over, as it passes the pin keys.

## mock/DESIGN.md.tmpl

- CHANGE `## A manifest entry an engine does not know`, the paragraph on the words: FROM "on a branch, a run with the network builds the branch's tip, and an entry that tip does not list either is one no engine of the branch reads yet, or is misspelt; on a revision, tag or version, the pin is moved to an engine that lists it" TO on a branch or a range, `homma pin update` moves the lock to the newest engine of it, and an entry that engine does not list either is one no engine of it reads yet, or is misspelt; on a tag or a version, `homma engine pin` moves it to a release that lists it; on a revision, the pin is moved to an engine that lists it. Test: `the_words_name_the_entries_and_what_the_pin_asks` asserts `homma pin update` for a branch and a range pin, `homma engine pin` for a tag and a version pin, and neither for a revision.
- CHANGE `### The pin and its built file`, the first paragraph: ADD a range under `homma_version`, resolved to the commit of the highest version inside it; ADD that a pin of the committed manifest is resolved once and kept in `homma.lock` beside it, which the repository commits and which moves where the pin's text changes or by `homma pin update`; that a pin of a layer the launcher library's untracked words name is resolved on every run and locked nowhere; and what the untracked words are: `local`, `secret` and `private`, `homma.local.toml` among them, unless the base's `meta.overlays.untracked` names others, a judgement by the layer's word and not by asking git. Test: none of homma's; renki's tests hold it.
- CHANGE `### The pin and its built file`, the paragraph on `file:` rows: FROM the local file TO a layer the untracked words name; ADD that a target's row is read whole from the highest layer holding it. Test: the manifest's `file:` tests below.
- CHANGE `### The pin and its built file`, the paragraph on the row's type: the row is one type, held in the launcher library's crate of contracts; the engine reads the table through the launcher library's own reader of the stacked manifest, every layer the launcher stacks in its order, and holds no second reading of a row or of a layer; where it loads its manifest, the commit gate among those places, it refuses a malformed row and a `file:` row of a layer the untracked words do not name. Tests: the manifest's below, a layer the engine's own `layers` list does not name and a `meta.overlays.order` among them.
- CHANGE `### What a row is trusted for`, the last paragraph: a landing reaches a clone when the lock of its pin moves, by a change of the pin's text or by `homma pin update`, committed; a pin of a layer the untracked words name reaches a branch's head at the next run with the network. Test: none of homma's; renki's lock tests hold it.
- CHANGE `### What the launcher does with a pin`: ADD to the second case a file this machine cannot run; ADD that `HOMMA_NO_BUILT_ENGINE`, set, takes no row, as for a manifest with no table. Test: none of homma's; renki's.
- CHANGE `### What homma needs of renki`: each item says what renki gives for it; ADD the reader of the stacked manifest and of a text the engine shares with the launcher, the pin read by its key names, and the url the pin resolved against told to the engine; ADD that renki's trunk holds the first items and owes the reader, the pin's reading by keys and the url, and that homma takes all of them by the first release of renki and of its crate of contracts a registry serves with them, the launcher's and the engine's requirements moved together. Test: the launcher's below, and `tests/one_renki.rs` as it is.
- CHANGE `### What a consumer owes`: a repository pins one release, by an exact `homma_tag` or `homma_version`, and for each target it wants served a row of that release; `homma engine pin` moves the two in one write and the lock follows at the next run; a range, a branch or a revision pin takes a row as above and its rows are written by whoever moves it; ADD what the chain from a release to a fresh machine that takes its file with nothing built and nobody asked needs: the releasing workspace declaring that it attaches, so its rows carry an address; a release whose run writes rows, a candidate among them; the repository's own step running the verb and committing at each release; the launcher installed on the fresh machine and `curl` on its path; where any is missing the launcher builds from source. Test: none; a consumer's and a releasing workspace's.
- CHANGE `### Taking a release's rows` TO `### Moving the pin to a release`, the verb `homma engine pin <release>`:
  - its name and group: the engine at a pin, since the launcher answers every call whose first word is `pin`; `<release>` is the release's tag, which for this engine is its version, the launcher's descriptor naming no other tag of a version. Test: the verb found under `homma engine` by the engine's command table.
  - it runs on the engine the lock still names, kept, so nothing is built; it reads the pin through the launcher library's reader, and the url the launcher tells it; it fetches the tag alone into a scratch repository removed after, and reads the tag's message after the tag's name through the same reader. Tests: no build recorded; the rows read equal to the rows the release's writer wrote; the scratch repository gone after every call, refused or not.
  - in one write it sets the pin's value inside the repository's form and the `homma_built` table to exactly the tag's whole rows, rows of another commit and of a target the tag does not name taken out, the table taken out where no row is whole, comments, order and every other table kept, no layer written; a row without `url` named and not written; a tag that is not annotated holding no rows. Tests: a `homma_version` pin and a `homma_tag` pin each rewritten in its own key; a manifest with comments and other tables around the pin and the table equal byte for byte outside them; old rows taken out; `homma.local.toml` unchanged; a release with no whole row moving the pin and taking the table out; a lightweight tag the same.
  - silent where pin and table already are the release's, one line otherwise. Tests: a second call writing and printing nothing; the first call's line.
  - it moves no lock and commits nothing; the next run of the launcher writes the lock; one call of a repository's own step is `homma engine pin <release>`, `homma pin update`, then a commit of `homma.toml` and `homma.lock`; for a version pin the release to move to is the one `homma pin check` names newer. Tests: the lock's bytes unchanged and nothing committed by the verb; the verb reading nothing from its standard input.
  - its refusals, each one line with the manifest's bytes unchanged: no release; no pin; a range, a branch or a revision pin, full or short; a pin held by a layer the untracked words name; a version pin given a release that is no full version; no url told, as under `--engine`; a url that cannot be asked or does not hold the tag; a malformed row; a row whose `rev` is not the tag's commit; a `file:` row. Tests: one for each.
  - trust: rows taken so trust whoever may write the tags of the pin's url, as the source a build at that tag compiles does; what is checked is that each row's `rev` is the commit the tag names when it is read; a tag rewritten afterwards changes nothing the repository committed, and a row of another commit than the one the pin resolves to is not taken by the launcher, which builds from source. Test: the `rev` refusal above, a tag of rows naming another commit.
- CHANGE `### Open`: the launcher reading a release's rows from its tag itself, so no manifest holds them, stays the launcher library's to design.
- CHANGE `### The tests that hold it`: the `file:` tests FROM the local file TO a `file:` row refused in a layer the untracked words do not name and taken in `homma.local.toml`; ADD the engine and the launcher's reader agreeing on a manifest with a layer the engine's own list does not name and with a `meta.overlays.order`; ADD a row with no `url` refused; ADD the words of an unread entry under each pin form; REPLACE the verb's tests by those of `homma engine pin` above; the launcher's test: its descriptor's built pin key is `homma_built` and equals the `pin_key` the root manifest declares.

## mock/crates/homma-core/DEEPDIVE_release.md.tmpl

- CHANGE `### The rows, and the tag that holds them`, the first paragraph: `url` FROM the forge release's address of the file where it is attached TO, where the run attaches, the address the file will have on the forge release, the repository's web address followed by `/releases/download/<tag>/<file>`, the one form both forges serve a release's file at; FROM the rows written through the manifest's own type TO each field written through the kind the launcher library's crate of contracts holds for it. Tests: the address for a GitHub and a Forgejo `base_url` and one ending in a slash; the tag's message read back through the launcher library's reader; the same rows printed last.
- CHANGE the same section, the second paragraph: a pinning repository takes the rows from the tag with `homma engine pin`; a row of a file the run does not attach, or whose address is not https, leaves `url` out, and is no whole row, refused by every reader until its `url` is added; ADD that `url` is written at step 6, before step 7 attaches, so a file whose attach fails is named by an address that serves nothing until a run naming the tag's version attaches it, the launcher building from source meanwhile. Tests: no `[release] attach` leaving every `url` out; an http `base_url` leaving `url` out; an attach that fails leaving the tag's rows as written.
- CHANGE `### A release the tag began`: ADD that the rows it reads include a row without `url`. Test: a resumed run over a tag whose rows have no `url`, attaching nothing and finishing the release.

## What does not change

- `### When it is built, and from what`, `### Whether a workspace attaches`, the declaration and its refusals, the deep dive's `### Open` and `## What a release is`: read against renki's trunk and the trunk here, nothing of them is untrue.
- A release candidate: `--version X.Y.Z-rc.N` runs the whole run, so a candidate cut by the release run is merged onto `main`, tagged, made a forge pre-release and published to the registry at its pre-release version, and where the repository declares a built file it is built, named by its row in the tag and attached where the workspace attaches (the deep dive's `## The run`). Nothing in the design keeps a candidate from carrying rows and an attached file. "A built file needs a whole release" and "a release candidate without a publish is not designed here" stay true, and an exact pin follows a candidate as it follows any release.
- A short revision pin: the design already says a `homma_rev` shorter than a full commit takes no row; the verb refuses every revision pin, short or full.
- The later rounds on the trunk wrote two sentences beside the section, `### Every seat`, a start doing the same whether or not a built file can be had, and `### What a start takes away`, the fetched file and its directory protected. Both agree with it, and renki's directory of a placed file, `builds/<digest>`, is the directory the second names. The engine's own judgement of a file git does not track, which a start makes of a seat's files, is a different judgement from the untracked words, and the design now names the words as the launcher library's.
- `## The command surface` lists groups and not every one; `engine` is not added there, as `local` and `status` are not.

## The topics

- `the-address-of-a-forge-releases-downloads`: the deep dive's rows paragraph, as above. The forge's address form is a fact of the two forges, not read from this tree.
- `the-launchers-side-of-a-pin`: `### What homma needs of renki`, `### What the launcher does with a pin`, the trust paragraph and the launcher's test, as above; renki's exports under "The one reader".
- `the-release-table-in-a-manifest`: nothing. The design holds it whole; writing it is a workspace's, named in what the chain needs.
- `the-repositorys-own-declaration-of-its-engine`: nothing in the design; its source part and its test are ordered below.
- `the-rows-a-release-writes`: the deep dive's rows paragraphs, as above.
- `the-rows-the-engine-manifest-reads`: the row's type paragraph, the `file:` paragraph, the untracked words and the tests, as above, on the one reader.
- `the-run-that-finishes-a-release-its-tag-began`: the one sentence on a row without `url`.
- `what-the-design-leaves-open-of-a-built-file`: `### Moving the pin to a release`, `### What a consumer owes` and the open item, as above; the candidate under "What does not change"; the other items stay open as the topic says.

## A consumer's rows when its lock moves

A repository pins one release by an exact tag or version, and one engine verb, run by the engine the lock still names, sets the pin's value inside that form and the `homma_built` table to the release's rows in one write. The launcher then sees the pin's text changed, resolves it, takes the built file by the row of that commit and writes its lock, so nothing is built on the machine that moves the pin and a release candidate is followed. The verb is `homma engine pin`, named for the engine's pin it moves, since the launcher takes every call whose first word is `pin`. It does not move the lock, which the launcher moves at its next run. It rewrites only an exact pin, keeping the repository's form, and refuses a range, a branch and a revision. The launcher reading the rows from the tag itself stays the launcher library's later round, and is designed nowhere here. Writing rows after a lock has moved is not taken: the launcher's verb builds the new release from source before the rows are there.

## The tests the source owes

The forge address, in `homma-core`: the address for a GitHub and a Forgejo `base_url`, a `base_url` ending in a slash, and an http `base_url` giving no address.

The engine's reading of its manifest, through the launcher library's reader:

- `homma_built` with rows taken beside each pin form, a version pin, a range and a tag pin among them;
- each malformed row refused naming its key: a key that is no target triple, a missing field, a row with no `url` among them, an unknown field, a `rev` that is no full commit, a `sha256` that is no digest, a `url` neither https nor an absolute `file:`;
- a `file:` row refused in a layer the untracked words do not name and taken in `homma.local.toml`;
- a manifest with a layer the engine's own `layers` list does not name and a `meta.overlays.order`, where the engine refuses and takes exactly what the launcher's reader does;
- a misspelt `homma_bulit` refused;
- the words of an unread entry under each pin form.

The release, in `homma-core`: the tag's message holding the rows after the tag's name, read back through the launcher library's reader, and the same rows printed last; with no `[release] attach` every `url` left out; an http `base_url` leaving `url` out; a resumed run over a tag whose rows have no `url`, and the tests of the resumed run the closed round listed.

The verb, in `homma-core` and `homma-engine`, over a fixture remote holding annotated and lightweight tags, with a recorder for builds: the tests listed under `### Moving the pin to a release` above.

The launcher, in `launcher/tests/`: `homma::TOOL.pin_keys.built` is `homma_built` and equals the `pin_key` of the root manifest's declaration.

## The source, in parts

In an order in which each part lands green alone.

1. The address of a file on a forge release, composed beside `forge::url::web`, with its tests. Waits on nothing.
2. The launcher and the engine moved to the release of renki that carries its trunk's pins, lock and built files and the exports under "The one reader", `renki`, `renki-config`, `renki-manifest` and `renki-dirs` at the versions it is released at, the two requirements together; the launcher readme's line on pinning, with the range, the lock, `homma pin update`, `homma engine pin` and `homma_built`; the words of an unread entry under each pin form, with their test. Waits on a round of renki that makes the exports, and then on that release of renki and of its members, served by the registry. renki's trunk at `e1b9f2b` does not hold the exports, so its candidate needs the change first.
3. The engine's reading of `homma_built` through the launcher library's reader, wherever it loads its manifest, with its tests; the engine's manifest type passing the table over. Waits on part 2.
4. The rows written into the tag's message at step 6, each field through the crate of contracts' kinds, the address of part 1 where the run attaches, printed last and carried by `Released`; the two tests of the tag alone replaced. Waits on parts 1 and 3.
5. `homma engine pin`, with its tests. Waits on part 2 for the reader, the pin's reading by keys and the url told, part 3 for the reading of a row, and part 4 for the message its fixture tags hold.
6. The run that finishes a release its tag began, reading its rows, those without `url` among them. Waits on part 4.
7. This repository's declaration of its engine in the root manifest, and the launcher's test of its built key against it. Waits on parts 2 and 4, and on the engine's dependencies being reachable from the machine that releases.

Parts 2 to 7 wait on the release of renki; part 1 alone does not.

## Another repository's part

- renki's exports under "The one reader": `Stack::untracked` and `StackedBuilt` in `renki-config`; `with_manifest`, `with_toml`, `Header::of_keys` and `<SHORT>_ENGINE_URL` in `renki`; made in a round of renki's before its candidate is cut, then released and served by the registry with `renki-config`, `renki-manifest` and `renki-manifest-serde`.
- renki's sentence on the crate a row's digest is computed by.
- What the launcher says and refuses in each case, the lock, the range, the format look and their tests.
- The launcher reading a release's rows from its tag at resolve time, a round of renki's own.
- A consumer's pin form, its step running `homma engine pin` and `homma pin update` and committing at each release, its install of the launcher on a fresh machine, and `curl` there; a releasing workspace's `[release] attach`.

## Comparison to deprecated changelist

### the gates

The gates stand. Added to the verb's gate: what of the verb of the deprecated changelist is untrue, the build `homma pin update` makes before the rows are written, the trust sentence's moved tag, and the engine's second reading of a row and of a layer.

### renki's trunk against what homma needs of it

The table stands with `PinKeys::built`, `pin_keys!`, `Header`, `Built`, `BuiltTable`, `Built::may_sit_in`, `Resolved`, `Resolved::key_rev`, `Resolved::label`, `Locked`, `Locked::parse`, `TARGET`, `RENKI_TARGET`, `BuiltFile`, `Backend`, `BuiltPlan`, `Tool::built_limit`, `Tool::built_deadline` and `HOMMA_NO_BUILT_ENGINE`, and now names the members' versions at `e1b9f2b`, the private glue the launcher holds and the url not told. Added: "The one reader", what renki exports and homma's side on it. The verb no longer reads the lock, so `Locked::parse` is named as renki's and not used by homma.

### mock/design.md.tmpl

The changes of the deprecated list stand where renki's trunk made them. Changed: the engine reads a row and a layer through the launcher library's reader and holds no second reading; the untracked words are named as the launcher library's, every "layer git does not track" said as a layer they name; the unread words name `homma engine pin` under a tag or a version; `### What homma needs of renki` names the reader, the pin by keys and the url; `### What a consumer owes` pins one release and names what the chain needs; `### Taking a release's rows` becomes `### Moving the pin to a release`, `homma built take` becoming `homma engine pin`, which writes the pin's value with the rows, runs before the lock moves, checks each row's `rev` against the tag's commit and not the tag against the lock, refuses a range, a branch and a revision, and moves the pin where the tag holds no whole row; the trust sentence says what is checked; the tests follow.

### mock/crates/homma-core/deepdive_release.md.tmpl

The changes stand; the verb a pinning repository takes the rows with is `homma engine pin`, and the message is read back through the launcher library's reader.

### what does not change

It stands, and adds the release candidate, the short revision pin and the two judgements of a file that is not tracked.

### the topics

It stands, with the sections appended in this reopening named.

### a consumer's rows when its lock moves

The deprecated list wrote rows after the lock moved, by `homma built take`. The pin and its rows now move in one write by `homma engine pin`, before the lock, and the section says why the name, the form and the lock are as they are.

### the tests the source owes

The tests stand where their sentences do. The manifest's are now of the engine's reading through the launcher library's reader, with the layer the engine's own list does not name; the verb's are those of `homma engine pin`. `Released` still carries the rows of part 4.

### the source, in parts

The seven parts keep their order. Part 2 now waits on a round of renki for its exports before renki's release; part 3 reads through the launcher library's reader; part 5 is `homma engine pin`.

### another repository's part

It stands, and adds renki's exports, made before renki's candidate is cut.

### comparison to deprecated changelist

The deprecated list's comparison answered the list before it, and what it said still holds where its sentences do.
