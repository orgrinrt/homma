# Sketch findings: murre's crates build on the pinned nightly and give an outline of a file of Rust

**Date:** 2026-12-23
**Outcome:** WORKS
**Unblocks:** an outline of a long file of Rust, made by a parser homma depends on.

## Hypothesis

murre pins a later nightly than homma does, `nightly-2026-11-18` against `nightly-2026-05-28`, and its readme names its own. If its crates use anything the earlier one lacks they do not build here, and there is no outline. If they build, `murre_core::outline` with the kinds of `murre_rust::outline` should give each item's lines and enough to print its declaration, with no reader of Rust in homma.

## What was tried, in order

1. A crate that depends on `murre-core` and `murre-rust` by git, locked at `99da2552`, built with the toolchain this repository pins. It builds, with no feature gate in the crate that uses them.
2. An outline of the sketch's own source. An outline of the sketch's own choosing, `Declarations`, names thirteen of murre's kinds and leaves out imports, fields, variants and generic parameters. murre gives a node's docs as a field and its attributes nowhere, so a kind here wraps murre's and counts the attributes to the docs: what follows them, up to the body, is the declaration.
3. The control on the marks: `ATTR` replaced by a kind the language has not. It does not build:
```
error[E0080]: evaluation panicked: a mark's field names a kind the language does not have or no rule closes
```
4. The controls on the text: a brace taken out, a text that is no Rust, and a word that is reserved in the edition murre reads. Each is refused with the line of the first error:
```
refused no-brace.rs: 1 errors, the first on line Some(179)
refused a-word-of-2024.rs: 3 errors, the first on line Some(1)
refused prose.rs: 3 errors, the first on line Some(1)
```
5. Every file of Rust in this repository: 1024 read and none refused. 22 of them are over 24000 bytes, and the longest outline of those has 5583 bytes.
6. A file nested deeper than murre's machine holds calls for, `typenum` 1.20.1's `consts.rs`. The read stops and says so:
```
refused typenum-1.20.1/src/gen/consts.rs: stopped: Calls
```

The output is in `output.txt` beside the probe.

## The result

- `murre-core` and `murre-rust` at `99da2552` build on `nightly-2026-05-28`.
- What a reader needs is public: `lex`, `read`, `outline` over an `Outline` of one's own, and the slots of the tree. Every store is lent, and a lend too small says what it wanted, so two passes size each.
- `Outcome` and `Maybe`, which murre answers in, convert into `Result` and `Option` through `From`, so nothing beside murre's two crates has to be depended on.
- A text that does not read as Rust is told by the errors the read counted or by why it stopped, and the tree says on which line the first is.

## What is NOT established

- That a later murre builds here. It pins a later nightly, and may use what this one lacks at any commit. The lock is what holds the one that does.
- How long an outline takes. Nothing here is timed.
- What of murre's surface a redesign keeps. The marks name a kind's fields by the kinds of its children, which murre's own words call a stand-in until its kinds have models.
