# Doc changelist: a save held against the branch by git itself

**Date:** 2026-12-23
**Phase:** DOC
**Source topics:** `202612231056-ksaa_topic.a-save-is-held-against-the-branch-by-git-itself.md`

No sketch: nothing here asks whether a bound solves or a gate is needed.

## CHANGE: `mock/DESIGN.md.tmpl`, "What is committed"

- UPDATED: git is asked for the difference at the paths of the call, whatever the person's settings and
  the repository's submodules say, and a path that did not change is held against the branch too.
- UPDATED: the index is brought to the commit from the top of the tree.
- ADDED: the two ends that say nothing was committed though a commit is on the local branch.

## CHANGE: `mock/DESIGN.md.tmpl`, "The tests that hold it", of the save

- UPDATED: the tests of the topic.

## CHANGE: `mock/crates/homma-engine/README.md.tmpl`

- UPDATED: the search answers over files outside a workspace, as the trunk's summary has it.
