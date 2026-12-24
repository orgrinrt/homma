# Doc changelist: what is asked in one go and read right

**Date:** 2026-12-23
**Phase:** DOC
**Source topics:** `202612232214-dnno_topic.the-shell-that-is-asked-reads-the-script.md`, `202612232214-dnno_topic.a-place-in-a-bracket-read-wrong.md`, `202612232214-dnno_topic.a-render-of-none.md`, `202612232214-dnno_topic.branches-read-in-one-go.md`, `202612232214-dnno_topic.what-a-branch-that-fails-costs.md`, `202612232214-dnno_topic.a-git-that-is-killed-and-a-number-in-marks.md`

No sketch: each part is tested by running it, and what git answers to the calls of the last is held by its tests.

## CHANGE: `mock/DESIGN.md.tmpl`, "The agent hooks"

- FROM a script handed to the first `bash` of the `PATH` once that is found to be bash, TO a script that the shell which was asked reads itself.
- NEW, in the tests: a `PATH` on which two shells find two programs named `bash`, and a startup file read once.

## CHANGE: `mock/DESIGN.md.tmpl`, the check of an answer over files

- NEW: a mark that closes around a number before a name, as in `[line 5] of`, and a number after `#`, `no.` or `number` or in marks or a bracket of its own beside one.
- NEW: a half-open range is no bracket.
- FROM `e.g.` and `i.e.` as no names, TO every word cut short, `Ph.D.` among them.
- NEW: a line said in words with white space after its `#`, and with its number in marks of its own after a sign or a word.

## CHANGE: `mock/DESIGN.md.tmpl`, the generation of the agent files

- FROM `homma agents render` ending with 0 where it wrote none of the templates that are there, TO it saying why and ending with 1.

## CHANGE: `mock/DESIGN.md.tmpl`, a line run where it was printed

- NEW: the two calls more, both of an engine started by hand, whose lines read another workspace or none.

## CHANGE: `mock/DESIGN.md.tmpl`, the tests of a printed line

- NEW: a `--config` given inside its own workspace is on the line.

## CHANGE: `mock/crates/homma-core/DEEPDIVE_milestone.md.tmpl`, "The branches"

- FROM each branch read by calls of git of its own, TO the branches read in one go, one start of git for each thing asked, and one more for a merge git refuses, or each asked of alone where git is killed.
- FROM the first line git wrote as the reason of a branch, or all of them, TO the lines git begins as its own.
- NEW: what is written to git while it is read, and what a git that ended before it read all of it has said.
- NEW: a file in conflict named as git holds its name, on one line.

## Comparison to deprecated changelist

### CHANGE: `mock/DESIGN.md.tmpl`, "The agent hooks"

As it was, the text and the `PATH` of its test with it. Its source is written.

### CHANGE: `mock/DESIGN.md.tmpl`, the check of an answer over files

As it was, and the forms of a number beside a name, which the deprecated text left at digits alone.

### CHANGE: `mock/DESIGN.md.tmpl`, the generation of the agent files

As it was. Its source is written.

### CHANGE: `mock/DESIGN.md.tmpl`, a line run where it was printed

As it was.

### CHANGE: `mock/DESIGN.md.tmpl`, the tests of a printed line

As it was. Its test is written.

### CHANGE: `mock/crates/homma-core/DEEPDIVE_milestone.md.tmpl`, "The branches"

The deprecated text rested on git printing a merge as it is made. It writes them when it ends, so a git that is killed says nothing of what it did, and the branches left are then asked of one by one.

### Comparison to deprecated changelist

As it was. The deprecated text had none that answered this section of the one before it, which is all that is added.
