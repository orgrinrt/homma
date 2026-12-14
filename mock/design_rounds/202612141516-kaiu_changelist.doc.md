# doc changelist

The round of the topic `the-published-prose`. The pages a reader meets, the readmes, the manifests' descriptions and the templates that render into `docs/`, are brought to what the trunk is and does. Each change below is a sentence made true of the trunk, or a sentence of how a thing came to be taken out and the fact under it left.

## Changes

`mock/crates/homma-engine/README.md.tmpl`:

- Rewritten as a summary of the command surface in ten lines or fewer, naming every command family the engine takes and none it does not.

`mock/crates/homma-core/README.md.tmpl`:

- "each landing round" reads "each landing". The rest stands.

`mock/crates/homma-store/DESIGN.md.tmpl`:

- `One vocabulary, and an open question about engines`: the sentence sending the reader to a record of a round is removed, and the open question is stated as open without a pointer.
- `The sole writer`: says that no daemon is built, that a store opened by two processes appends to one file with nothing serialising them, and that the intended sole writer is the daemon.
- `The surface`: `Error` names the two variants it left out, `UnsafeKind` (a kind name that would address a file outside the store) and `Duplicate` (an id a kind already carries).

`mock/crates/homma-api/DESIGN.md.tmpl`:

- The paragraph on the type that carries absoluteness: "A round that put the type in place and left that check on the wrong path shipped the same escape it was closing" is replaced by the fact, that the check on the path resolved against and not on the path written to leaves the escape open.
- "The type is the point, and prose was tried first": the account of three rounds and an unreachable runtime check is replaced by the argument, that a precondition in a signature is checked once for every caller and a runtime check in one implementation leaves the others unchecked.

`mock/crates/homma-org/DESIGN.md.tmpl`:

- The content repository paragraph: "which the round that tried took from the root's own remote" is replaced by the reason, that the resolution has to come from somewhere and the root's remote is a fact about the operator's shell.
- Containment: the paragraph "An earlier version of this paragraph described resolving as far as it exists" is replaced by the fact it corrects, that `Path::exists()` follows a link, so a dangling link reads as absent and is then followed by the write. The sentence "is what let five rounds each close one route and open the next" is removed.
- The deny list: "Both were reproduced against a live deny list" and "all three deny items were reproduced being written into" are stated as what happens.
- The proven surface: "because ten review rounds each closed one route" and the account of a reviewer's counterexample and the tenth round's defect are replaced by the statements of what the types enforce and what they do not.
- "An earlier version of this paragraph argued the opposite and was wrong in its quantifier" is removed, and the sentence before it stands.
- The aggregation pass: "the two rounds before this one each got it wrong" is replaced by the two ways such a pass goes wrong, leaving the question to another's care and checking the directory while building every write below it with an ordinary join.

`mock/crates/homma-core/DEEPDIVE_milestone.md.tmpl`:

- `What a milestone is`: "closed by a landing round" reads "closed by a landing".

`mock/DESIGN.md.tmpl`:

- `The four primitives`: after the list, one sentence says the daemon is not built and that the store is written by the process that opens it. The layer table marks L4 as not built.
- `The rule corpus`: the paragraph "Two files were tried first" is removed. The paragraph before it states the card as a prefix of the rule, and the paragraph after it keeps its sentence on the error class.
- `The command surface`: the block lists the commands the engine and the launcher take. `work`, `sauna` and `serve` are gone; `status`, `verify`, `repo`, `forge`, `local`, `agent`, `docs`, `hook`, `migrate`, `archive`, `workspace` and `config` are in.
- The section on what a person said to a session: `round` as a question and its answer reads `exchange`, and `round a paste` reads `around a paste`.
- `The engine at a pin`: one sentence at its head says that the table `homma_built` and the reading of a built file are not built and that the launcher builds the pinned commit from source. The rest of the section stands, since it belongs to the work that designs the pin.

## Not changed, and why

- `mock/PRINCIPLES.md.tmpl`: it is true of the trunk and has nothing of how it came about.
- `mock/WORKFLOW.md.tmpl`: it is true of the trunk. It names the design tooling because the page's subject is the contributor's route through the repository. Whether it belongs in the pages a reader of the registry meets is open and is not decided here.
- `mock/crates/homma-fixture/DESIGN.md.tmpl`: it stands. It was read whole and holds nothing of provenance and nothing that is not so.
- `mock/crates/homma-core/DEEPDIVE_release.md.tmpl`: it stands where it was read, lines 56 to 100, 400 to 424 and 740 to 830, and where a search of it found a hit. It names the design tooling's manifest where the release reads it, which is its subject.
- `mock/crates/homma-api/DESIGN.md.tmpl`, `homma-org` and the root design outside the sections named: the leakage searches were run over them and each hit was read; the rest of the text was not read whole.
- Sections of the root design that describe one particular setup the engine serves stand. Whether they belong in the pages a stranger meets is open.

## Pages outside the gate, changed with the round

- `README.md`: the opening says what the tool is today; the row for `homma agent` names no design tool; the pin keys and the engine paragraph say that the launcher refuses a manifest with no pin.
- `launcher/README.md`: `--engine` takes the engine's package directory; the commands the launcher answers itself are named; a launcher installed from a git branch updates itself and `HOMMA_NO_SELF_UPDATE` turns that off.
- `launcher/Cargo.toml`: its comments state what is so; the description, the `readme` field and every dependency stand.
- `mock/crates/homma-core/Cargo.toml` and `mock/crates/homma-engine/Cargo.toml`: the descriptions say what each crate is and do not describe the other's work. Neither is published.

## Public items

No public signature changes in this changelist.
