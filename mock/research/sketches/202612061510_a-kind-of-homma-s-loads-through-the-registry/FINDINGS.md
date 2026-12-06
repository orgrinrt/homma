# Sketch findings: a kind homma declares in a layer of its own loads a row through upstream mockspace's registry as its trunk stands

**Date:** 2026-12-06
**Outcome:** WORKS
**Unblocks:** the seat, the class and the surface kinds are declared as one declaration layer homma hands the registry, and their rows are read from the registry's own place; homma's own checks are owed for a retyped field and for a reference to no row.

## Hypothesis

Upstream mockspace's registry crate, at `667a19686470ac6ba7a2af981f3a6b1404b392ca` of its trunk, takes kinds only as declaration layers of the config's form (`[[registry.namespace]]` with `[[registry.namespace.field]]`), handed through `RegistryEnv::declarations`, with its shipped kinds below every layer; and it reads rows only from `registry/` under the directory `RegistryEnv::mock_dir` names, plus stores mounted on refs. If so, homma declares its kinds as one layer in that form, its rows lie in `registry/` of the directory homma hands as the mock directory, and nothing of a schema file, a keyed table form or a key of homma's for where rows lie is needed or possible. Settled by implementing `RegistryEnv` over a fixture, handing it a layer of two of homma's kinds, and loading.

## What was tried, in order

The crate `Cargo.toml` here depends on the registry crate by that revision; `src/main.rs` implements `RegistryEnv` (`declarations` gives the layers it is handed; `mock_dir` is a fixture directory; no stores) and runs `Kinds::from_layers` and `load_registry_for` four times. Built and run with `cargo run` from this directory, under the repository's toolchain. The output, with the fixture's directory written `<sketch>`:

1. homma's layer alone, over `fixture/registry/seats.toml` (one `seat_class` row, one `seat` row naming it):

```
== homma's layer alone
seat.classes: type Type { scalar: Row("seat_class"), list: true }, required true
row Some("seat") classes = Some(List([Row("coordinator")]))
row Some("seat_class") classes = None
```

2. homma's layer, then a higher layer declaring `seat.classes` again as `type = "string"`, `required = false`:

```
== homma's layer, then a layer retyping seat.classes
seat.classes: type Type { scalar: String, list: false }, required false
row Some("seat_class") classes = None
registry refusal: WrongType { kind: "seat", key: "coord", field: "classes", declared: "string", written: "[\"coordinator\"]", place: Place { file: "<sketch>/fixture/registry/seats.toml", line: 5 } }
```

3. No layer of homma's, the same rows: the control that shows the run can fail.

```
== no homma layer
seat.classes: not declared
registry refusal: UndeclaredKind { kind: "seat_class", nearest: None, place: Place { file: "<sketch>/fixture/registry/seats.toml", line: 1 } }
registry refusal: UndeclaredKind { kind: "seat", nearest: None, place: Place { file: "<sketch>/fixture/registry/seats.toml", line: 5 } }
```

4. homma's layer, over `fixture-unknown-class/registry/seats.toml`, a seat whose `classes` names a class no row declares:

```
== homma's layer, a seat naming a class no row declares
seat.classes: type Type { scalar: Row("seat_class"), list: true }, required true
row Some("seat") classes = Some(List([Row("nobody")]))
```

## The result

- A kind of homma's loads through the registry as it stands: one declaration layer of the config's form, handed by an implementation of `RegistryEnv`, gives the kinds, and a row of each kind loads from `registry/*.toml` under the directory the implementation names as its mock directory. A field typed as another kind's list (`seat_class[]`) is read as references.
- With no layer of homma's, every row of those kinds is refused as of an undeclared kind, naming the file and line.
- A higher layer that declares a field of homma's again replaces its type and its `required` with no refusal of the fold; rows written to homma's type are then refused as of the wrong type, and a row written to the new type would pass. So the registry does not keep homma's field types against a higher layer, and homma's own check has to assert them.
- A reference to a row that does not exist loads without a refusal. Resolving it is not the load's; homma's check has to refuse a seat naming a class no row declares.

## What is NOT established

- Whether the shipped kinds and the layers handed are all the registry orders: `RegistryEnv::declarations` takes any number of layers, lowest first, and the shipped kinds are put below them all, so homma's layer is the lowest of the layers handed and never below the shipped kinds.
- Mounted stores and the index the registry keeps: not tried.
- Whether references to missing rows are refused by a later step of the registry (its resolver or the engine's checks); only the load was run.
- A schema file form: none exists on this revision, so none was tried.
