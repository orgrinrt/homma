# Sketch findings: a row kind that borrows its text is not read through the manifest's toml reader, and is read from a raw value by its parser

**Date:** 2026-12-14
**Outcome:** FAILS WITH `invalid type: string "0123456789abcdef0123456789abcdef01234567", expected a full commit` through `toml` 0.8.23's deserializer and its `Value`, and with `implementation of Deserialize is not general enough` through `toml::from_str`; WORKS where the table is held as a raw value and each field's text is taken by the kind's parser.
**Unblocks:** the engine's manifest holds `homma_built` raw, as it holds `[release]`, and reads each row through the launcher library's kinds by their parsers; the design says so.

## Hypothesis
The launcher library's row and its kinds give `serde::Deserialize` only over borrowed text: each asks `deserialize_str` and answers only `visit_borrowed_str`, and the row carries a lifetime. The engine's manifest is read by `toml` 0.8 into a type that owns what it holds. If `toml` hands no borrowed text, the row cannot be a field of the manifest's type, and the engine has to read it another way. Running each way of handing a row to such a kind settles it.

## What was tried, in order
A stand-in kind `Commit<'a>`, written to the shape of the library's `serde` feature (`deserialize_str`, `visit_borrowed_str` only, borrowing its text, 40 lowercase hex digits), and a row `Row<'a>` deriving `Deserialize` with `#[serde(borrow)]`. The library's own crate is not used: the published version holds no row and its trunk is served by no registry. Versions are the mock workspace lock's: `serde` 1.0.228, `serde_json` 1.0.157, `toml` 0.8.23, built offline in the repository's toolchain.

1. `Row::deserialize(toml::Deserializer::new(text))`:
```
1 toml::Deserializer: refused: TOML parse error at line 1, column 7
  |
1 | rev = "0123456789abcdef0123456789abcdef01234567"
  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
invalid type: string "0123456789abcdef0123456789abcdef01234567", expected a full commit
```
2. The text read into a `toml::Value`, then `Row::deserialize(value)`:
```
2 toml::Value: refused: invalid type: string "0123456789abcdef0123456789abcdef01234567", expected a full commit
in `rev`
```
3. The same `toml::Value`, the field taken as `&str` by `Value::as_str` and handed to `Commit::parse`:
```
3 raw value, kind's parse: taken Commit("0123456789abcdef0123456789abcdef01234567")
```
   Its failing control, a short rev through the same path:
```
3 control, short rev: refused: abc1234 is no full commit: 40 lowercase hex digits
```
4. Control on the kind itself: `serde_json::from_str::<Row>`, a reader that hands borrowed text:
```
4 serde_json::from_str: taken Commit("0123456789abcdef0123456789abcdef01234567")
```
5. `toml::from_str::<Row>` (the bin `owned_bound`), which does not compile:
```
error: implementation of `Deserialize` is not general enough
 --> src/owned_bound.rs:8:53
  |
8 |     let parsed: Result<row::Row, toml::de::Error> = toml::from_str(&text);
  |                                                     ^^^^^^^^^^^^^^^^^^^^^ implementation of `Deserialize` is not general enough
  |
  = note: `Row<'_>` must implement `Deserialize<'0>`, for any lifetime `'0`...
  = note: ...but `Row<'_>` actually implements `Deserialize<'1>`, for some specific lifetime `'1`
```
The whole output is in `output.txt` beside the probe.

## The result
- `toml` 0.8.23 hands a string to a visitor as owned or transient text, never as borrowed text, through its deserializer over a `&str` and through `toml::Value`. A kind that answers only `visit_borrowed_str` is refused there as a string of the wrong type, at run time.
- `toml::from_str` asks for a type that deserializes for any lifetime, so a row with a lifetime does not compile as its target, and so cannot be a field of a manifest type read that way.
- The kind itself works with a reader that borrows (`serde_json`), so the refusal is the toml reader's and not the kind's.
- Held as a raw `toml::Value`, a row's field is read as `&str` and taken by the kind's parser, and a malformed value is refused by it. This is the way the engine's manifest can take the launcher library's row and refuse a malformed one the way the library does.

## What is NOT established
- The library's own types were not built: the stand-in copies their `serde` shape and not their code. A release of the library that added `visit_str` to its kinds would change steps 1 and 2.
- `toml` 1.x, which the lock also holds, was not tried.
- Whether the library's table walk over its own TOML store could stand in for the engine's reading was not tried.
