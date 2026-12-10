# Sketch findings: a tree a session opens in has its own git directory, and git answers which of its files a start may write

**Date:** 2026-12-10
**Outcome:** WORKS
**Unblocks:** the record of a tree's local settings lies in that tree's own git directory and still under the clone's common one; a start can ask git, path by path, whether a file it would write is ignored, the same in a clone and in its linked worktree, before the file exists.

## Hypothesis
A linked worktree's git directory is its own and lies under the clone's common git directory, while the main tree's is the common one. `git check-ignore` answers a path a start would write the same in both trees, before and after the file exists, and answers a tracked file under an ignored pattern as not ignored. An untracked file that is not ignored shows in either tree's status. The worktree's `info/exclude` is the common directory's, so a line there would change both trees. It would be refuted by a linked worktree whose git directory lies outside the common one, by a different answer in the two trees, or by a tracked file answered as ignored.

## What was tried, in order
The crate in this directory builds a clone with an ignore file naming `/.claude/settings.local.json` and `/.claude/agents/`, and a tracked `.claude/settings.json`. It adds a linked worktree on a new branch. In each tree it prints both git directories, `check-ignore` answers for the paths a start writes, and the status once they are written. Every git it starts has the variables git names as local to a repository removed. It was built with `cargo build -q` from this directory under the repository's toolchain; the build printed nothing and exited 0. git 2.43.0. Run against a fresh scratch directory; the run exited 0.

1. First run (fixture-1):
```
clone: git dir .../fixture-1/clone/.git
clone: common git dir .../fixture-1/clone/.git
clone: git dir is the common one: true, lies under it: true
clone: check-ignore .claude/settings.local.json before it is written: exit 0
clone: check-ignore .claude/agents/reviewer.md before it is written: exit 0
clone: check-ignore .claude/hooks/member--check.sh before it is written: exit 1
clone: check-ignore .claude/settings.json before it is written: exit 1
clone: check-ignore .claude/settings.local.json once written: exit 0
clone: check-ignore .claude/agents/reviewer.md once written: exit 0
clone: check-ignore .claude/hooks/member--check.sh once written: exit 1
clone: status once all four are written:
  M .claude/settings.json
  ?? .claude/hooks/member--check.sh
clone: status with the tracked file written back: "?? .claude/hooks/member--check.sh"
tree: git dir .../fixture-1/clone/.git/worktrees/tree
tree: common git dir .../fixture-1/clone/.git
tree: git dir is the common one: false, lies under it: true
(the same eight check-ignore answers and the same two status results as the clone)
tree: info/exclude is .../fixture-1/clone/.git/info/exclude, under the common git dir: true
clone: status with a line in that exclude file: ""
tree: status with a line in that exclude file: ""
```
2. Second run (fixture-2), after adding a file that is tracked under an ignored pattern (`.claude/agents/tracked.md`, added with `--force` and committed). The lines above repeated, and:
```
clone: check-ignore of a tracked file under an ignored pattern: exit 1
clone: the same with --no-index: exit 0
```
The deliberate break: the unignored wrapper path and the changed tracked file show in the status of both trees, and a single exclude line removes the wrapper from both. So the sketch can tell an ignored path from one that is not, and a shared exclude file from a per-tree one.

## The result
- In a clone, the git directory is the common one. In a linked worktree it is `<common>/worktrees/<name>`, which lies under the common git directory, so a record kept in each tree's own git directory is per tree and still under the common one.
- `git check-ignore -q <path>` exits 0 for an ignored path and 1 for one that is not, whether or not the file exists yet, with the same answer in a clone and its linked worktree.
- A tracked file is answered not ignored, even under an ignored pattern, unless `--no-index` is given. So asking with the index read never lets a start write a tracked file.
- An untracked file that is not ignored shows in the status of the tree it is written in.
- The worktree's `info/exclude` is the common git directory's, so a line added there changes what every tree of the clone ignores.

## What is NOT established
- Older or newer git versions, and a sparse worktree.
- A tree whose ignore file is itself changed and uncommitted.
- Whether the host reads a linked worktree's local settings or agents directory for a sub-agent working in it.
- When the host lists agent files relative to a session's start.
