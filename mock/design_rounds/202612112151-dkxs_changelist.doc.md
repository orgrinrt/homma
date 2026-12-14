# doc changelist

The round of the eight flat topics in this tree, each with its section "At the head, 14 December 2026": `the-address-of-a-forge-releases-downloads`, `the-launchers-side-of-a-pin`, `the-release-table-in-a-manifest`, `the-repositorys-own-declaration-of-its-engine`, `the-rows-a-release-writes`, `the-rows-the-engine-manifest-reads`, `the-run-that-finishes-a-release-its-tag-began` and `what-the-design-leaves-open-of-a-built-file`; and the sections appended since: "Taking a release's rows, designed", "The pin and its rows moved in one write" and "The verb's writer, and the release it moves to" of `what-the-design-leaves-open-of-a-built-file`, "One reader of a row and of a layer" and "The reader renki's design now gives" of `the-rows-the-engine-manifest-reads`, and "What renki exports before its candidate" and "What renki's design gave, and what is left of the ask" of `the-launchers-side-of-a-pin`. It answers `202612112151-dkxs_changelist.doc.deprecated.3.md`. The open source changelist, `202612112151-dkxs_changelist.src.md`, and part 1 it built are kept: this design keeps every sentence part 1 builds.

It brings the design of the engine at a pin to what renki's trunk gives and to the release's order of steps, makes the engine's reading of a row, of a layer and of the pin the launcher library's own readers as renki's design names them, designs the verb that moves a repository's version pin to a release together with that release's rows through the launcher library's store, and orders the parts of source.

The design it changes: `mock/DESIGN.md.tmpl` under "## A manifest entry an engine does not know" and "## The engine at a pin", and `mock/crates/homma-core/DEEPDIVE_release.md.tmpl` under "## A built file". The sketch it rests on is `202612141226_a-row-read-over-borrowed-text-through-the-manifests-toml-reader`, its probe, its output and its findings committed on this branch: `toml` 0.8 hands renki's kinds no borrowed text, one more reason the engine reads through renki's own reader and not through its own manifest type.

## The gates

- The design gate: no topic wants what a locked sentence forbids. Locked sentences changed because renki's trunk makes them untrue: the deep dive's rows written through the manifest's own type and the row of a file not attached leaving `url` out, which that type refuses; the design's sentences that a branch pin follows its branch on every run, which renki's lock makes untrue of a pin of the committed manifest.
- The design gate against renki's locked design of what a reader beside the launcher takes: its sentence on a tool, that it answers none of the launcher's questions and reads the pin keys, the lock, the rows and the untracked words only through `with_manifest`, `Header::of_keys`, `Locked::parse`, `StackedBuilt`, `Stack::untracked` and the kinds, permits the engine's reading of its manifest's table, of its pin and of a tag's rows as designed below; it says nothing of a tool writing a pin key's value, which the verb does, and the design names that as what the verb relies on. Untrue at the head and changed below: a reader of one text asked of renki, which renki's design does not give and need not; the words of an unread entry made from the engine's own reading of the pin keys while the design said its type passes them over; the verb's release for a tag pin, which the launcher's check of newer engines never answers; and the verb taking rows of other targets out, which the launcher library's writer does not do.
- The suite: the manifest's reading of an entry it does not know is held by `mock/crates/homma-core/src/config/unread_tests.rs`, each test with a failing control, and `the_words_name_the_entries_and_what_the_pin_asks` (lines 58-77) asserts the words this round changes. The release's steps from the tag to the publish are held by `the_whole_release_bumps_merges_tags_releases_publishes_and_writes_badges` (`release/run_tests.rs:328`) and the order of the forge release, the attach and the publish by `release/run_attach_tests.rs`, each test naming in a comment the mutation that fails it. Two of them, at lines 19-31 and 79-124, assert the tag's message is the tag alone, the interim reading, and are replaced when the rows are written. The attach in each forge is held by `forge/attach_wire_tests.rs`. The launcher's descriptor is held by `launcher/tests/descriptor_names_the_tree.rs`, with no test of a pin key. Part 1's composer is held by its four tests in `mock/crates/homma-core/src/forge/url.rs`. No sentence of the parts after it has a test yet.

## renki's trunk against what homma needs of it

At renki `4593166`, and `e1b9f2b`, which moves its member crates to their next release candidates and changes no design sentence read here; and renki's locked design of what a reader beside the launcher takes, at `11030f0`, not yet built or released. renki's last release is `0.0.5-rc.6`, which the launcher and the engine take.

| homma needs | renki gives | where they differ |
|---|---|---|
| a pin key for the built file beside the five, from the manifest and its layers | `PinKeys::built`, `<prefix>_built` by `pin_keys!`, read from the layered read of the manifest; `Header::of_keys(keys, stack)` reading the pin, its url and whether its layer is untracked by the keys alone, and `Header::parse` it with a `Tool`'s keys and its working directory | none; the descriptor gets the key with no edit, and the engine reads the pin by `Header::of_keys` with `pin_keys!("homma")` |
| the row as one type in a crate the engine's manifest can take | `Built` in `renki-config`, `no_std`, every target, exactly `rev`, `url` and `sha256`, with `BuiltTable` walking one layer's table, `StackedBuilt` walking every layer's, `Built::may_sit_in`, `Meta::untracked` and `Meta::untracked_of`, a parser for each kind | `url` is required, so a row with no `url` is no row of it; `StackedBuilt` takes no row, which target's row is had being the reader's |
| a tag and a version resolved to a commit, an annotated tag peeled | `Resolved`, `Resolved::key_rev`, `Resolved::label`; a range under the version key; the lock `homma.lock`, `Locked` with a public `Locked::parse`; `homma pin`, `pin check`, `pin update`; a pin's text changed moving the lock at the next run | a pin of the committed manifest, a branch among them, moves only with its lock; the newer answer of `pin check` is asked for a version, a range or a branch, never for a tag or a revision, and names no pre-release outside a requirement |
| the target the launcher was built for | `TARGET`, from `RENKI_TARGET` by a build script | none |
| an engine materialised from a row beside the build from source | `BuiltFile`, a `Backend` with `BuiltPlan`, under `builds/<digest>/bin/<engine>`, read by `curl` or from a `file:` path, under `Tool::built_limit` and `Tool::built_deadline`, a look at the executable format, eviction on an `exec` that fails as the file's, `HOMMA_NO_BUILT_ENGINE` | renki adds the format look, the eviction and the switch; it reads https by `curl` on the path |
| the order of the cases | steps 1 to 5 of "An engine read as a built file" | the same order, with the look as part of step 5 |

renki also says whoever writes a row computes its digest by the same crate it does; the release computes it with `ring`. SHA-256 is one function and the values agree, so nothing changes here; the sentence is renki's to word.

The launcher answers `homma pin` before any engine runs and refuses any third word but `check` and `update` (renki `mock/crates/renki/src/pin_query.rs:232-236`), so no engine verb can sit under `pin`.

### The one reader

renki's locked design gives the engine every reader it needs, by its own names, and homma asks renki for nothing beyond it:

- `renki::with_manifest(path, with)`: the manifest whose base is `path` read with every layer into a room grown for at most eight reads, `with` handed the `Stack` that `Manifest::view` checked, the empty stack where no file is there, refused with the read's own line naming the file. It replaces the launcher's private retry, which `Table::of_layers` and the header read through.
- `renki_config::Stack::untracked`: the base's `meta.overlays.untracked`, else that of `defaults`, else nothing, decided by `Meta::untracked_of`, which `Meta::names_untracked` reads. It replaces the launcher's private lookup of the base's words.
- `renki_config::StackedBuilt::new(stack, key)`: a `Walk` of every layer's rows lowest first, each asked `Built::may_sit_in` of its layer with `Stack::untracked`, a row that may not sit there refused as `BadBuilt::Tracked`, the first refusal ending the walk, taking no row. It replaces the loop of `Table::of_layers`, which folds it.
- `renki::Header::of_keys(keys, stack)`: the pin, its url and whether its layer is untracked, read by `PinKeys` alone, with no `Tool` and no working directory; `Header::parse` is it with a `Tool`'s keys.
- `<SHORT>_ENGINE_URL`: the url the pin resolved against, the manifest's under the pin's `git` key or the tool's default, handed wherever the commit is and removed wherever it is.
- One text, a tag's message, is read by `renki_manifest::Toml::read` into shelves sized by `Toml::nodes_for` and `Toml::spelling_for`, the four lines `renki-manifest`'s design gives every consumer; renki offers no reader of one text and none is asked.

homma's side: the engine reads its manifest's `homma_built` through `with_manifest` and `StackedBuilt`; reads the pin through `Header::of_keys` with `pin_keys!("homma")`, for the words of an unread entry and for the verb; reads a tag's message through the two sizing functions, `Toml::read` and `BuiltTable`; and writes the pin's value and the rows through the store's `set`. Its own manifest type accepts the five pin keys and `homma_built` and reads none of them.

## mock/DESIGN.md.tmpl

- CHANGE `## A manifest entry an engine does not know`, the paragraph on the words: ADD that the words name the pin `Header::of_keys` reads, the launcher's reading of it, a pin of `homma.local.toml` among them; FROM "on a branch, a run with the network builds the branch's tip, and an entry that tip does not list either is one no engine of the branch reads yet, or is misspelt; on a revision, tag or version, the pin is moved to an engine that lists it" TO on a branch or a range, `homma pin update` moves the lock to the newest engine of it, and an entry that engine does not list either is one no engine of it reads yet, or is misspelt; on a version, `homma engine pin` moves it to a release that lists it; on a revision or a tag, the pin is moved to an engine that lists it. Tests: `the_words_name_the_entries_and_what_the_pin_asks` asserts `homma pin update` for a branch and a range pin, `homma engine pin` for a version pin, and neither for a revision or a tag; a pin held by `homma.local.toml` over the base's is the one named.
- CHANGE `### The pin and its built file`, the first paragraph: ADD a range under `homma_version`, resolved to the commit of the highest version inside it; ADD that a pin of the committed manifest is resolved once and kept in `homma.lock` beside it, which the repository commits and which moves where the pin's text changes or by `homma pin update`; that a pin of a layer the untracked words name is resolved on every run and locked nowhere; and what the untracked words are: the base's `meta.overlays.untracked`, else that of `defaults`, else `local`, `secret` and `private`, `homma.local.toml` among them, a judgement by the layer's word and not by asking git. Test: none of homma's; renki's tests hold it.
- CHANGE `### The pin and its built file`, the paragraph on `file:` rows: FROM the local file TO a layer the untracked words name; ADD that a target's row is read whole from the highest layer holding it. Test: the manifest's `file:` tests below.
- CHANGE `### The pin and its built file`, the paragraph on the row's type: the row is one type, held in the launcher library's crate of contracts; the engine reads the table through the launcher library's own reader of the stacked manifest and walks every layer's rows as the launcher does, and holds no second reading of a row or of a layer; its own manifest type accepts `homma_built` and the pin keys and reads none of them; where it loads its manifest, the commit gate among those places, it refuses a malformed row and a `file:` row of a layer the untracked words do not name. Tests: the manifest's below, a layer the engine's own `layers` list does not name, a `meta.overlays.order` and an untracked list in `defaults` among them.
- CHANGE `### What a row is trusted for`, the last paragraph: a landing reaches a clone when the lock of its pin moves, by a change of the pin's text or by `homma pin update`, committed; a pin of a layer the untracked words name reaches a branch's head at the next run with the network. Test: none of homma's; renki's lock tests hold it.
- CHANGE `### What the launcher does with a pin`: ADD to the second case a file this machine cannot run; ADD that `HOMMA_NO_BUILT_ENGINE`, set, takes no row, as for a manifest with no table. Test: none of homma's; renki's.
- CHANGE `### What homma needs of renki`: each item says what renki gives for it; ADD the reader of the stacked manifest, the untracked words of a stack, the walk of every layer's rows, the pin read by the key names alone, and the url told to the engine, each by the name renki's design gives it; ADD that one text is read by the sizing of the manifest crate's store, and that renki offers no reader of one; ADD that renki's trunk holds the first six items, and the rest are in renki's locked design and not yet built; ADD what the verb relies on and the launcher library does not say: that a tool may write a pin key's value and the rows of the committed manifest through the store's `set`, every other byte kept, and that the launcher reads the changed text at its next run as the repository's change of its pin; the launcher library's to word. Test: the launcher's below, `tests/one_renki.rs` as it is, and a test that the engine's reading of a manifest answers what `renki`'s readers answer of it.
- CHANGE `### What a consumer owes`: a repository pins one release by an exact `homma_version` and writes for each target a row of that release; `homma engine pin` moves the two in one write and the lock follows at the next run; a range, a branch, a tag or a revision pin takes a row as above and its rows are written by whoever moves it; ADD what the chain from a release to a fresh machine that takes its file with nothing built and nobody asked needs: the releasing workspace declaring that it attaches; a release whose run writes rows, a candidate among them; the repository's own step running the verb and committing at each release; the launcher installed and `curl` on the path; where any is missing the launcher builds from source. Test: none; a consumer's and a releasing workspace's.
- CHANGE `### Moving the pin to a release`, the verb `homma engine pin <release>`:
  - its name and group: the engine at a pin, since the launcher answers every call whose first word is `pin`; `<release>` is the release's version, which for this engine is its tag. Test: the verb found under `homma engine`.
  - FROM a tag or a version pin TO a version pin alone: the launcher's check of newer engines answers a version pin, and names nothing newer for a tag pin, so the verb refuses a tag pin, naming that a tag pin is answered nothing newer. Test: a tag pin refused, the manifest's bytes unchanged.
  - it runs on the engine the lock still names, kept, so nothing is built; it reads the pin by `Header::of_keys` and the url by `<SHORT>_ENGINE_URL`; it fetches the tag alone into a scratch repository removed after, and reads the tag's message after the tag's name by `Toml::read` sized by the store's two functions, each row by `BuiltTable` and the kinds. Tests: no build recorded; the rows read equal to the rows the release's writer wrote; the scratch repository gone after every call, refused or not.
  - its one write, through the store's `set`, a key at a time over the committed manifest's own text: the pin's value, and every field of each whole row of the tag; every other byte kept, comments and order among them; no layer written. FROM rows of another commit and of a target the tag does not name taken out, and the table taken out where no row is whole, TO a row of a target the tag names no whole row for left as it is and named, since the store's writer takes no key out; it is of another commit, which the launcher takes for no pin. A row without `url` is named and not written; a tag that is not annotated holds no rows. Tests: a `homma_version` pin rewritten in its own key; a manifest with comments and other tables around the pin and the table equal byte for byte outside the keys written; a row of a target the tag lacks left and named; `homma.local.toml` unchanged; a release with no whole row moving the pin alone; a lightweight tag the same.
  - silent where the pin and the rows already are the release's, one line otherwise. Tests: a second call writing and printing nothing; the first call's line.
  - it moves no lock and commits nothing; the next run of the launcher writes the lock; one call of a repository's own step is `homma engine pin` with the version `homma pin check` names as `newer_outside`, then `homma pin update`, then a commit of `homma.toml` and `homma.lock`. The check names no pre-release, so the step follows releases and never a candidate; a candidate is moved to only where it is named to the verb. Tests: the lock's bytes unchanged and nothing committed by the verb; nothing read from standard input; a candidate's version taken where it is named.
  - its refusals, each one line with the manifest's bytes unchanged: no release; no pin; a range, a branch, a tag or a revision pin, full or short; a pin held by a layer the untracked words name; a release that is no full version; no url told, as under `--engine`; a url that cannot be asked or does not hold the tag; a malformed row; a row whose `rev` is not the tag's commit; a `file:` row. Tests: one for each.
  - trust: rows taken so trust whoever may write the tags of the pin's url, as the source a build at that tag compiles does; what is checked is that each row's `rev` is the commit the tag names when it is read; a tag rewritten afterwards changes nothing the repository committed, and a row of another commit than the one the pin resolves to is not taken by the launcher, which builds from source. Test: the `rev` refusal above.
- CHANGE `### Open`: the launcher reading a release's rows from its tag itself, so no manifest holds them, stays the launcher library's to design.
- CHANGE `### The tests that hold it`: the `file:` tests FROM the local file TO a `file:` row refused in a layer the untracked words do not name and taken in `homma.local.toml`; ADD the engine and the launcher's readers agreeing on a manifest with a layer the engine's own list does not name, a `meta.overlays.order` and an untracked list in `defaults`; ADD a row with no `url` refused; ADD the words of an unread entry under each pin form, read by `Header::of_keys`; the verb's tests as above; the launcher's test: its descriptor's built pin key is `homma_built` and equals the `pin_key` the root manifest declares.

## mock/crates/homma-core/DEEPDIVE_release.md.tmpl

- CHANGE `### The rows, and the tag that holds them`, the first paragraph: `url` FROM the forge release's address of the file where it is attached TO, where the run attaches, the address the file will have on the forge release, the repository's web address followed by `/releases/download/<tag>/<file>`, the one form both forges serve a release's file at; FROM the rows written through the manifest's own type TO each field written through the kind the launcher library's crate of contracts holds for it. Tests: part 1's, built; the tag's message read back by `Toml::read`, sized by the store's two functions, and `BuiltTable`; the same rows printed last.
- CHANGE the same section, the second paragraph: a pinning repository takes the rows from the tag with `homma engine pin`; a row of a file the run does not attach, or whose address is not https, leaves `url` out, and is no whole row, refused by every reader until its `url` is added; ADD that `url` is written at step 6, before step 7 attaches, so a file whose attach fails is named by an address that serves nothing until a run naming the tag's version attaches it, the launcher building from source meanwhile. Tests: no `[release] attach` leaving every `url` out; an http `base_url` leaving `url` out; an attach that fails leaving the tag's rows as written.
- CHANGE `### A release the tag began`: ADD that the rows it reads include a row without `url`. Test: a resumed run over a tag whose rows have no `url`, attaching nothing and finishing the release.

## What does not change

- `### When it is built, and from what`, `### Whether a workspace attaches`, the declaration and its refusals, the deep dive's `### Open` and `## What a release is`: read against renki's trunk, renki's locked design and the trunk here, nothing of them is untrue.
- A release candidate: `--version X.Y.Z-rc.N` runs the whole run, so a candidate cut by the release run is merged onto `main`, tagged, made a forge pre-release and published to the registry at its pre-release version, and where the repository declares a built file it is built, named by its row in the tag and attached where the workspace attaches (the deep dive's `## The run`). Nothing in the design keeps a candidate from carrying rows and an attached file. "A built file needs a whole release" and "a release candidate without a publish is not designed here" stay true. The launcher's newer answer leaves a pre-release out (renki `mock/crates/renki/src/remote.rs:277-293`), so a repository's step follows releases and reaches a candidate only where it is named.
- A short revision pin: the design already says a `homma_rev` shorter than a full commit takes no row; the verb refuses every revision pin.
- The later rounds on the trunk wrote two sentences beside the section, `### Every seat` and `### What a start takes away`. Both agree with it, and renki's directory of a placed file, `builds/<digest>`, is the directory the second names. The engine's own judgement of a file git does not track, which a start makes of a seat's files, is a different judgement from the untracked words, and the design names the words as the launcher library's.
- `## The command surface` lists groups and not every one; `engine` is not added there, as `local` and `status` are not.
- Part 1 of the source, built: `release_download` in `mock/crates/homma-core/src/forge/url.rs` composes the address the deep dive's rows paragraph names, and nothing of this changelist changes it.

## The topics

- `the-address-of-a-forge-releases-downloads`: the deep dive's rows paragraph, as above, built by part 1. The forge's address form is a fact of the two forges, not read from this tree.
- `the-launchers-side-of-a-pin`: `### What homma needs of renki`, `### What the launcher does with a pin`, the trust paragraph and the launcher's test, as above; renki's readers by the names its design gives, and what the verb relies on.
- `the-release-table-in-a-manifest`: nothing. The design holds it whole; writing it is a workspace's, named in what the chain needs.
- `the-repositorys-own-declaration-of-its-engine`: nothing in the design; its source part and its test are ordered below.
- `the-rows-a-release-writes`: the deep dive's rows paragraphs, as above.
- `the-rows-the-engine-manifest-reads`: the row's type paragraph, the `file:` paragraph, the untracked words, the words of an unread entry read by `Header::of_keys` and the engine's type reading no pin key, and the tests, as above.
- `the-run-that-finishes-a-release-its-tag-began`: the one sentence on a row without `url`.
- `what-the-design-leaves-open-of-a-built-file`: `### Moving the pin to a release`, its writer and its release, `### What a consumer owes` and the open item, as above; the candidate under "What does not change"; the other items stay open as the topic says.

## A consumer's rows when its lock moves

A repository pins one release by an exact `homma_version`, and one engine verb, run by the engine the lock still names, sets the pin's value and the release's whole rows through the launcher library's store in one write. The launcher then sees the pin's text changed, resolves it, takes the built file by the row of that commit and writes its lock, so nothing is built on the machine that moves the pin. The verb is `homma engine pin`, named for the engine's pin it moves, since the launcher takes every call whose first word is `pin`. It moves a version pin alone, since the launcher's check of newer engines answers a version pin and names nothing newer for a tag; a range, a branch, a tag and a revision are refused. It writes through the store's `set`, one parser and one writer of the file the launcher reads, and so takes no row out. The release it moves to is the one the launcher's check names, never a candidate, unless a candidate is named to it. The launcher reading the rows from the tag itself stays the launcher library's later round.

## The tests the source owes

The forge address, in `homma-core`: built with part 1, the address for a GitHub and a Forgejo `base_url`, a `base_url` ending in a slash, and an http `base_url` giving no address.

The engine's reading of its manifest, through the launcher library's readers:

- `homma_built` with rows taken, beside each pin form, a version pin, a range and a tag pin among them;
- each malformed row refused naming its key: a key that is no target triple, a missing field, a row with no `url` among them, an unknown field, a `rev` that is no full commit, a `sha256` that is no digest, a `url` neither https nor an absolute `file:`;
- a `file:` row refused in a layer the untracked words do not name and taken in `homma.local.toml`;
- a manifest with a layer the engine's own `layers` list does not name, a `meta.overlays.order` and an untracked list in `defaults`, where the engine refuses and takes exactly what `renki`'s readers do;
- a misspelt `homma_bulit` refused;
- the words of an unread entry under each pin form, read by `Header::of_keys`, a pin of `homma.local.toml` over the base's named.

The release, in `homma-core`: the tag's message holding the rows after the tag's name, read back by `Toml::read` and `BuiltTable`, and the same rows printed last; with no `[release] attach` every `url` left out; an http `base_url` leaving `url` out; a resumed run over a tag whose rows have no `url`, and the tests of the resumed run the closed round listed.

The verb, in `homma-core` and `homma-engine`, over a fixture remote holding annotated and lightweight tags, with a recorder for builds: the tests listed under `### Moving the pin to a release` above.

The launcher, in `launcher/tests/`: `homma::TOOL.pin_keys.built` is `homma_built` and equals the `pin_key` of the root manifest's declaration.

## The source, in parts

In an order in which each part lands green alone.

1. Built: the address of a file on a forge release, `release_download` beside `forge::url::web`, with its tests.
2. The launcher and the engine moved to the release of renki that carries its trunk's pins, lock and built files and the readers of its locked design, `renki`, `renki-config`, `renki-manifest` and `renki-manifest-serde` at the versions it is released at, the two requirements together; the launcher readme's line on pinning, with the range, the lock, `homma pin update`, `homma engine pin` and `homma_built`; the words of an unread entry read by `Header::of_keys` under each pin form, and the engine's type reading no pin key, with their tests. Waits on renki's round building its locked design, then on that release of renki and of its members, served by the registry. renki needs no further change of its design for this.
3. The engine's reading of `homma_built` through `with_manifest` and `StackedBuilt`, wherever it loads its manifest, with its tests; the engine's manifest type passing the table over. Waits on part 2.
4. The rows written into the tag's message at step 6, each field through the crate of contracts' kinds, the address of part 1 where the run attaches, printed last and carried by `Released`; the two tests of the tag alone replaced. Waits on part 3.
5. `homma engine pin`, with its tests. Waits on part 2 for `Header::of_keys`, `<SHORT>_ENGINE_URL` and the store, part 3 for the reading of a row, and part 4 for the message its fixture tags hold.
6. The run that finishes a release its tag began, reading its rows, those without `url` among them. Waits on part 4.
7. This repository's declaration of its engine in the root manifest, and the launcher's test of its built key against it. Waits on parts 2 and 4, and on the engine's dependencies being reachable from the machine that releases.

Parts 2 to 7 wait on the release of renki that builds its locked design; part 1 is built.

## Another repository's part

- renki's round building what its locked design gives a reader beside the launcher, `Meta::untracked_of`, `Stack::untracked`, `StackedBuilt`, `with_manifest`, `Header::of_keys` and `<SHORT>_ENGINE_URL`, then its release served by the registry with `renki-config`, `renki-manifest` and `renki-manifest-serde`.
- renki's wording of what a tool writing a pin key's value through its store may rely on, which this design names and does not word.
- renki's sentence on the crate a row's digest is computed by.
- What the launcher says and refuses in each case, the lock, the range, the format look and their tests.
- The launcher reading a release's rows from its tag at resolve time, a round of renki's own.
- A consumer's pin form, its step running `homma engine pin` and `homma pin update` and committing at each release, a stale row's removal, its install of the launcher on a fresh machine, and `curl` there; a releasing workspace's `[release] attach`.

## Comparison to deprecated changelist

### the gates

The gates stand. The verb's gate is now read against renki's locked design: its sentence on a tool permits the readings designed here and is silent on writing a pin key, which the design names as relied on; four sentences of the deprecated design are untrue against it and changed, the reader of one text, the words read by the engine's type, the tag pin's release and the rows taken out.

### renki's trunk against what homma needs of it

The table stands with `PinKeys::built`, `pin_keys!`, `Header`, `Built`, `BuiltTable`, `Built::may_sit_in`, `Meta::untracked`, `Resolved`, `Resolved::key_rev`, `Resolved::label`, `Locked`, `Locked::parse`, `TARGET`, `RENKI_TARGET`, `BuiltFile`, `Backend`, `BuiltPlan`, `Tool::built_limit`, `Tool::built_deadline` and `HOMMA_NO_BUILT_ENGINE`. "The one reader" no longer asks renki for exports in homma's shapes: it names what renki's locked design gives, `with_manifest`, `Stack::untracked` by `Meta::untracked_of`, `StackedBuilt`, which replaces the loop of `Table::of_layers` and refuses as `BadBuilt::Tracked`, `Header::of_keys` beside `Header::parse` and its `Tool`, and `<SHORT>_ENGINE_URL`. The reader of one text is withdrawn; a tag's message is read by the manifest crate's sizing. The newer answer's reach is added.

### mock/design.md.tmpl

The changes of the deprecated list stand where renki's trunk and its locked design made them. Changed: the words of an unread entry are read by `Header::of_keys`, the engine's type reads no pin key, and the words for a tag pin no longer name the verb; the untracked words read `defaults` below the base; `### What homma needs of renki` names renki's readers by their names, the sizing of one text, and what the verb relies on; `### What a consumer owes` pins a version; `### Moving the pin to a release` moves a version pin alone, refusing a tag pin, writes through the store's `set` a key at a time, leaves and names a row of a target the tag lacks instead of taking it out, moves the pin alone where the tag holds no whole row, and says the step follows releases and not candidates.

### mock/crates/homma-core/deepdive_release.md.tmpl

The changes stand; the message is read back by the manifest crate's store sized by its two functions, and the composer of part 1 is built.

### what does not change

It stands, and adds the newer answer leaving a pre-release out and part 1 built.

### the topics

It stands, with the sections appended in this reopening named.

### a consumer's rows when its lock moves

The pin and its rows still move in one write by `homma engine pin`, before the lock; now a version pin alone, through the launcher library's store, rows of other targets left and named, and the release taken from the launcher's newer answer.

### the tests the source owes

The tests stand where their sentences do. Added: the words read by `Header::of_keys` with a pin of `homma.local.toml`, an untracked list in `defaults`, a tag pin refused by the verb, a row of a target the tag lacks left and named, and a candidate taken where it is named. Withdrawn: a tag pin rewritten, and old rows and the table taken out. `Released` still carries the rows of part 4. Part 1's tests are built.

### the source, in parts

The seven parts keep their order; part 1 is built. Part 2 waits on renki's round building its locked design and on that release, with no further change of renki's design; part 4 waits on part 3 alone, part 1 being built; part 5 waits on the store as well.

### another repository's part

It stands, names renki's readers by its locked design's names, and adds renki's wording of a tool writing a pin key and a consumer's removal of a stale row.

### comparison to deprecated changelist

The deprecated list's comparison answered the list before it, and what it said still holds where its sentences do.
