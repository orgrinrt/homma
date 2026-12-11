# Sketch findings: a tree a session opens in has its own git directory, and git answers which of its files a start may write

**Date:** 2026-12-10
**Outcome:** WORKS
**Unblocks:** each tree's records lie in that tree's own git directory and still under the clone's common one, whether the tree is a worktree on a branch, on no branch, or sparse. A start, or any writer, can ask git path by path whether a file it would write is ignored, with the same answer in every tree of a clone, before the file exists.

## Hypothesis
A linked worktree's git directory is its own and lies under the clone's common git directory, whatever branch or sparse set the worktree has; the main tree's is the common one. A clone made from the clone's directory has a common directory of its own. `git check-ignore` answers a path a start would write the same in every such tree, before and after the file exists, and answers a tracked file under an ignored pattern as not ignored. An untracked file that is not ignored shows in each tree's status. The worktree's `info/exclude` is the common directory's, so a line there changes every tree of the clone and no other clone.

It would be refuted by any of these: a linked worktree whose git directory lies outside the common one; a different answer in two trees of one clone; a tracked file answered as ignored; or a line of the shared exclude file reaching a clone made from the clone.

## What was tried, in order
The crate in this directory builds a clone with an ignore file naming `/.claude/settings.local.json` and `/.claude/agents/`, and a tracked `.claude/settings.json`. It then adds four trees:
- a linked worktree on a new branch;
- a worktree on no branch (`--detach`);
- a worktree on a new branch made sparse with `sparse-checkout set --no-cone /.gitignore`;
- a clone of the clone made from its directory (`clone --shared`).

In each tree it prints both git directories, the `check-ignore` answers for the paths a start writes before and after they exist, and the status once those paths and a change to the tracked file are written. It then writes the tracked file's bytes back and prints the status again. Next it tracks a file under an ignored pattern and asks of it with and without `--no-index`. Last it writes one line into the worktree's `info/exclude` and prints every tree's status. Every git it starts has the variables git names as local to a repository removed, and the commits take their identity from the author and committer variables.

It was built with `cargo build -q` from this directory under the repository's toolchain; the build printed nothing and exited 0. git 2.43.0. Run against an empty scratch directory, written F below; the run exited 0.

```
clone: git dir F/clone/.git
clone: common git dir F/clone/.git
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
tree: git dir F/clone/.git/worktrees/tree
tree: common git dir F/clone/.git
tree: git dir is the common one: false, lies under it: true
(the same seven check-ignore answers and the same two statuses as the clone)
detached: git dir F/clone/.git/worktrees/detached
detached: common git dir F/clone/.git
detached: git dir is the common one: false, lies under it: true
(the same seven check-ignore answers and the same two statuses)
sparse: tracked .claude/settings.json in the working tree once sparse: false
sparse: git dir F/clone/.git/worktrees/sparse
sparse: common git dir F/clone/.git
sparse: git dir is the common one: false, lies under it: true
(the same seven check-ignore answers and the same two statuses, the tracked file that the sparse set had left out showing as modified once written)
copy: git dir F/copy/.git
copy: common git dir F/copy/.git
copy: git dir is the common one: true, lies under it: true
(the same seven check-ignore answers and the same two statuses)
clone: check-ignore of a tracked file under an ignored pattern: exit 1
clone: the same with --no-index: exit 0
tree: info/exclude is F/clone/.git/info/exclude, under the common git dir: true
clone: status with a line in that exclude file: ""
tree: status with a line in that exclude file: ""
detached: status with a line in that exclude file: ""
sparse: status with a line in that exclude file: ""
copy: status with a line in that exclude file: "?? .claude/hooks/member--check.sh"
```

The deliberate breaks:
- The unignored wrapper path and the changed tracked file show in every tree's status.
- One line in the shared exclude file removes the wrapper from every tree of the clone and not from the clone made from it.

So the sketch tells an ignored path from one that is not, and the clone's shared exclude file from a clone's own.

## The result
- In a clone, the git directory is the common one. In a linked worktree, whether on a branch, on no branch or sparse, it is `<common>/worktrees/<name>`, which lies under the common one. A clone made from the clone's directory has its own common directory.
- `git check-ignore -q <path>` exits 0 for an ignored path and 1 for one that is not, whether or not the file exists, and answers the same in every tree.
- A tracked file is answered as not ignored, even under an ignored pattern, unless `--no-index` is given.
- A sparse worktree shows a tracked file it left out as modified once something writes it.
- An untracked file that is not ignored shows in the status of the tree it is written in.
- The worktree's `info/exclude` is the common git directory's: a line there changes every tree of the clone and no clone made from it.

## What is NOT established
- Older or newer git versions.
- A tree copied by `cp` rather than cut by git, whose git file would name another tree's git directory.
- A tree whose ignore file is itself changed and not committed.
- Whether the host reads a linked worktree's local settings or agents directory, which directory the host runs a hook in for a sub-agent it puts in a worktree of its own, and when the host lists agent files relative to a session's start.
