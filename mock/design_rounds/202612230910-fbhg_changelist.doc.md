# Doc changelist: a page the workspace holds is not fetched again

**Date:** 2026-12-23
**Phase:** DOC
**Source topics:** `202612230910-fbhg_topic.a-page-the-workspace-holds-is-not-fetched-again.md`

No sketch: the records are files of keys, and the program is started as every other child is.

## CHANGE: `mock/DESIGN.md.tmpl`, "A page of the web"

- NEW: the section: the verb, the `[fetch]` table, how a page is found among the records, when the program runs, what is printed, and each exit.

## CHANGE: `mock/DESIGN.md.tmpl`, the list of commands

- NEW: `homma fetch`.

## CHANGE: `mock/crates/homma-api/DESIGN.md.tmpl`, the tables

- NEW: `FetchConfig`.

## CHANGE: `mock/crates/homma-engine/README.md.tmpl`

- NEW: `fetch` among the commands that answer.

## The source

One part: the tests, then the table, the verb and what it reads.
