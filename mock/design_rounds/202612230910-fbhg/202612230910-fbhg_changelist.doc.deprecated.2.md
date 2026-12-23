# Doc changelist: a page the workspace holds is not fetched again

**Date:** 2026-12-23
**Phase:** DOC
**Source topics:** `202612230910-fbhg_topic.a-page-the-workspace-holds-is-not-fetched-again.md`

No sketch: the records are files of keys, and the program is started as every other child is.

## CHANGE: `mock/DESIGN.md.tmpl`, "A page of the web"

- NEW: the section: the verb, the `[fetch]` table, what an address is, how a page is found among the records on the disk and in git's index, a page held under an address near it, when the program runs and when it does not, what is printed, and each exit.

## CHANGE: `mock/DESIGN.md.tmpl`, the list of commands

- NEW: `homma fetch`.

## CHANGE: `mock/crates/homma-api/DESIGN.md.tmpl`, the tables

- NEW: `FetchConfig`.

## CHANGE: `mock/crates/homma-engine/README.md.tmpl`

- NEW: `fetch` among the commands that answer.

## The source

One part: the tests, then the table, the verb and what it reads.

## Comparison to deprecated changelist

### CHANGE: `mock/DESIGN.md.tmpl`, "A page of the web"

The text before this one read the records on the disk alone and asked the web where one did not read. It refused a fetch that gave what was held, took any text for an address, and named no page near the one asked for.

### The source

The same part, with a test of each of these.
