# doc changelist

The round of the topic `the-published-prose`. The pages a reader meets, the readmes, the manifests' descriptions and the templates that render into `docs/`, are brought to what the trunk is and does. Each change below is a sentence made true of the trunk, or a sentence of how a thing came to be reached taken out with the fact under it kept.

## Changes

`mock/crates/homma-engine/README.md.tmpl`:

- Rewritten as a summary of the command surface in ten lines, naming every command family the engine takes and none it does not.

`mock/crates/homma-core/README.md.tmpl`:

- "each landing round" reads "each landing". The rest stands.

`mock/crates/homma-store/DESIGN.md.tmpl`:

- `One vocabulary, and an open question about engines`: the sentence sending the reader to a record of a round is replaced by one saying the question is open and the crate takes neither reading as settled.
- `The sole writer`: says that the design is one writing process, that the daemon meant to be it is not built, that `Store` takes no lock, and that two processes opening one directory append to its files with nothing ordering them.
- `The surface`: the sentence on `Error` says what `UnsafeKind` and `Duplicate` are, a kind name that would address a file outside the store and an id a kind already carries, which the source has and the sentence left out.

`mock/crates/homma-api/DESIGN.md.tmpl`:

- The paragraph on the type that carries absoluteness: the sentence of a round that put the type in place and left the check on the wrong path is replaced by the fact, that a check on the resolved path leaves the escape it was meant to close open.
- `The type is the point`: the heading reads "and a comment is not a substitute", and the account of three rounds and a runtime check unreachable in the fakes is cut to the argument, that a runtime check in one implementation leaves the other six unchecked and a precondition in the signature is checked once for every caller.

`mock/crates/homma-org/DESIGN.md.tmpl`:

- The content repository paragraph: "which the round that tried took from the root's own remote" is replaced by the reason, that the root's own remote is a fact about the operator's shell and not the workspace's.
- Containment: "is what let five rounds each close one route and open the next" reads "closes one route and leaves the next open". The paragraph "An earlier version of this paragraph described resolving as far as it exists" is replaced by the fact it corrected, that `Path::exists()` follows a link, so a dangling one reads as absent and is taken as written while the write follows it anyway.
- The deny list: "Both were reproduced against a live deny list" and "all three deny items were reproduced being written into" say what happens in each case, in the present tense.
- The proven surface: "because ten review rounds each closed one route while a sentence here claimed the class was shut" reads "because closing one route leaves the class open and a claim that it is shut would be wrong". The bullet's account of a reviewer's counterexample states the counterexample's fact, that a write computed from an unchecked path still compiles because `std::fs` takes anything that is `AsRef<Path>`. "That is the tenth round's defect" and "than any round so far has carried" are cut, the second to "than any of the above".
- "An earlier version of this paragraph argued the opposite and was wrong in its quantifier" is removed, and the paragraph before it stands.
- The aggregation pass: "the two rounds before this one each got it wrong" is replaced by the two ways such a pass goes wrong, leaving the question to somebody else and checking the directory while building every write below it with an ordinary join.

`mock/crates/homma-core/DEEPDIVE_milestone.md.tmpl`:

- `What a milestone is`: "closed by a landing round" reads "closed by a landing", and "where the round closed" reads "where the landing closed".
- `The range`: "is the reviewer's to say" reads "is for whoever reads it to say".

`mock/DESIGN.md.tmpl`:

- `The four primitives`: the daemon's paragraph ends with a sentence that it is not built and that the store is written by whichever process opens it. The layer table marks L4 as not built yet.
- `The rule corpus`: "Two files were tried first" is reworded as what two files for one rule would do, and ends on one file making the error class absent.
- `The command surface`: the block lists the commands the engine and the launcher take, with `status`, `verify`, `repo`, `forge`, `migrate`, `archive`, `local`, `workspace`, `config`, `agent`, `docs` and `hook` added. `work`, `sauna` and `serve` are gone, since no command of those names is taken.
- The section on what a person said to a session: `round` for a question and its answer reads `exchange` in the four places it stands, and `round a paste` reads `around a paste`.
- `The engine at a pin`: two lines at its head say that the built-file half is not built, that no source reads the table `homma_built`, and that the launcher builds the pinned commit from source in every case. The rest of the section stands, since it belongs to the work that designs the pin.

## Not changed, and why

- `mock/PRINCIPLES.md.tmpl`: it is true of the trunk and holds nothing of how it came about.
- `mock/WORKFLOW.md.tmpl`: it is true of the trunk. It names the design tooling because the page's subject is the contributor's route through the repository. Whether it belongs among the pages a reader of the registry or the forge meets is open and is not decided here.
- `mock/crates/homma-fixture/DESIGN.md.tmpl`: it stands. It was read whole and holds nothing of provenance and nothing that is not so.
- `mock/crates/homma-core/DEEPDIVE_release.md.tmpl`: it stands where it was read, lines 56 to 100, 400 to 424 and 740 to 830, and where a search of it found a hit. It names the design tooling's manifest where the release reads it, which is its subject.
- The rest of `mock/DESIGN.md.tmpl`, `homma-api` and `homma-org`: the leakage searches were run over them and each hit was read, and the text was not read whole.
- The sections of the root design that describe one particular setup the engine serves, a console, a dashboard and what a clone is for, stand. Whether they belong among the pages a stranger meets is open.
- The tagline of the root and launcher readmes, which is the manifest's description byte for byte, stands. It says the tool speaks git itself, and the launcher runs the `git` executable to clone a workspace, where the engine uses its own library for most of what it does. Whether the line is to say that is the owner's and is open.
- `homma-api` says a person's own reference is `ratified`. It is the word for that standing and the page's own term, and it stands.

## Pages outside the gate, changed with the round

- `README.md`: the opening says the tool gates and carries a release, asks the indexes as one and generates what a session loads, and does not call itself narrow; the row for `homma agent` names no design tool; the row for `homma workspace` says what bare does and names `--branch` and `--force`; `homma_branch` is a moving target "so the engine moves with it".
- `launcher/README.md`: names the three commands the launcher answers itself; `homma_git` is named; no pin is refused with a line saying where to add one; `--engine` takes the engine's package directory, `mock/crates/homma-engine`; a launcher installed from a git branch updates itself and `HOMMA_NO_SELF_UPDATE` turns that off.
- `launcher/Cargo.toml`: its comments state what is so and no longer narrate; the description, the `readme` field and every dependency stand.
- `mock/crates/homma-core/Cargo.toml` and `mock/crates/homma-engine/Cargo.toml`: the descriptions say what each crate is. The engine's is the tagline, since the engine's `--help` prints its description. Neither is published.

## Public items

No public signature changes in this changelist.
