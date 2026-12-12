# Sketch findings: the system's lock on a file is free once its holder is killed, and the killed holder's group is seen while a program it started lives

**Date:** 2026-12-12
**Outcome:** WORKS
**Unblocks:** the clone's and the tree's run locks and the queue lock held by the steps' process alone; a run whose process died told by both tree locks being free; the wait for a dead run's step group.

## Hypothesis
A lock taken by std's `File::try_lock` (an open file's lock) ends with its holder, however it ends. A descriptor opened by std is closed on exec, so a program the holder started does not keep the lock, and one the descriptor was handed to does. A killed holder's process group is still found by signal 0 while a program of it lives, and is gone once that program is ended and reaped. Settled by a holder started in a session of its own: it takes the lock, starts `sleep 30`, and is then killed with SIGKILL and reaped. The lock and the group are probed before and after the kill, and again after the group is killed.

## What was tried, in order
Built with `cargo build --offline` under the repository's toolchain (libc 0.2 from the local registry). Lock and ready files went into a scratch directory under the temporary directory, removed at the end. The lock was probed from a descriptor of the sketch's own by `try_lock` and let go at once. The group was probed by `kill(-pgid, 0)`.

```
this process is pid 16048, the system's pid 1 is Ok("process_api")
[closed on exec] holder 16053, program 16057, group 16053
  while the holder lives: lock free = false
  the holder killed and reaped: lock free = true, group there = true, program state = Some('S')
  the group killed: group gone after Some(15) checks a tenth of a second apart, program state = None, lock free = true
[handed to the program] holder 17882, program 17883, group 17882
  while the holder lives: lock free = false
  the holder killed and reaped: lock free = false, group there = true, program state = Some('S')
  the group killed: group gone after Some(19) checks a tenth of a second apart, program state = None, lock free = true
```

Shown able to fail: the second case clears the close-on-exec flag on the lock's descriptor. Its lock stays held after the holder's kill where the first case's is free, so the probe tells a held lock from a free one.

## The result
- With the descriptor closed on exec, as std opens every file, the lock is free as soon as the holder is killed and reaped, while the program it started still runs (state `S`). A lock found free therefore says its holder is gone, and nothing the holder left running holds it.
- With the descriptor handed to the program, the lock stays held until the program is killed too.
- The killed holder's process group is still found by signal 0 while its program runs. It is gone once that program is killed and reaped. On this machine that took 15 and 19 checks a tenth of a second apart; pid 1 here (`process_api`) reaped the orphans.
- A process ended and not yet reaped still answers signal 0 for its group.

## What is NOT established
- A machine whose first process never reaps orphans: a group answered by signal 0 alone could then stay for ever. Not observed.
- Platforms other than this Linux container, including whether std's `try_lock` there is the same kind of lock.
- A group whose number is used again after its last process is reaped.
- A program that leaves its process group, which the group wait would not see. Not tried.
