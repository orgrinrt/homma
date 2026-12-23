# Src changelist: a question is made by `Question::new`, over muisti's trunk

**Date:** 2026-12-23
**Phase:** IMPL
**Doc changelist:** `202612230118-hueg_changelist.doc.lock.md`

## The lockfile

- `mock/Cargo.lock`: muisti FROM `6cffd1b9ec6ac786fc5e747b3e78509c0bfce146` TO
  `540e7e625abd06869326260c26c42deeb2fe91ed`, and no other line.

## homma-engine

- `src/cmd/search/mod.rs`, `ask`: the question FROM a struct built by its fields TO `Question::new` of the same four.
- `src/cmd/search/preset.rs`, `Asked::lists`: the same.
