# Sketch findings: the system's lock on a file is free once its holder is killed, and a killed run's step group is still found, by its number and its leader's start time

**Date:** 2026-12-12
**Outcome:** WORKS
**Unblocks:** the clone's run lock and the tree's run, queue and start locks, each held by one process and handed to no program of a step; a run whose process ended told by the tree's locks being free; the hand-over of the queue lock across an exec; the ending of an ended run's step group where its number is still that group's.

## Hypothesis
A lock taken by std's `File::try_lock` ends with its holder, however the holder ends. A descriptor std opens is closed on exec, so a program the holder starts does not keep the lock; one the descriptor was handed to across an exec does. After the holder is killed, a program's process group is still found by signal 0 while the program lives. A group led by the program keeps its leader's start time. A group whose leader has ended still answers with no process of its number. Each group is gone once killed and reaped.

## What was tried, in order
Built with `cargo build --offline` under the repository's toolchain, with libc 0.2 from the local registry. A holder was started in a session of its own. It takes the lock, starts `sleep 30`, and is then killed with SIGKILL and reaped. The lock is probed by a `try_lock` from the sketch's own descriptor, let go at once. The group is probed by `kill(-group, 0)`. The leader's start time is field 22 of `/proc/<group>/stat`, read before and after the kill. Three cases:
- **ClosedOnExec**: the descriptor closed on exec, the program in the holder's group.
- **HandedOn**: close-on-exec cleared, so the program keeps the descriptor across its exec.
- **OwnGroup**: the descriptor closed on exec, the program in a group of its own.

```
[ClosedOnExec]
  while the holder lives: lock free = false
  the holder killed and reaped: lock free = true, the program's group there = true, program state = Some('S'), the group's leader there with the start time it had = false
  the group killed: group gone after Some(17) checks a tenth of a second apart, program state = None, lock free = true
[HandedOn]
  while the holder lives: lock free = false
  the holder killed and reaped: lock free = false, the program's group there = true, program state = Some('S'), the group's leader there with the start time it had = false
  the group killed: group gone after Some(20) checks a tenth of a second apart, program state = None, lock free = true
[OwnGroup]
  while the holder lives: lock free = false
  the holder killed and reaped: lock free = true, the program's group there = true, program state = Some('S'), the group's leader there with the start time it had = true
  the group killed: group gone after Some(19) checks a tenth of a second apart, program state = None, lock free = true
```

Shown able to fail: HandedOn's lock stays held after the kill where the other two cases' locks are free, so the probe tells a held lock from a free one. ClosedOnExec's group answers with its leader gone where OwnGroup's leader is still there, so the start-time read tells the two apart.

## The result
- With the descriptor closed on exec, the lock is free as soon as its holder is killed and reaped, while the program it started still runs (state `S`).
- With the descriptor handed across an exec, the lock stays held until the receiver is killed too.
- A program in a group of its own leads that group, and keeps the start time it had as its leader after the process that started it is killed.
- A group whose leader is killed while a program of it runs on still answers signal 0, though no process has the group's number.
- Each group is gone once killed and reaped, within one to two seconds of checks a tenth of a second apart. A process ended and not yet reaped still answers for its group.

## What is NOT established
- That a group's number is not given to another process while a process of the group lives. Observing it would take a sketch that fills the system's process numbers.
- A machine whose first process never reaps orphans.
- Platforms other than this Linux container, including whether std's `try_lock` there is the same lock and whether a descriptor can be handed to a child there.
- A program that leaves its group for one of its own.
- A hand-over to a process that then marks the descriptor closed on exec and starts programs of its own. This sketch handed the descriptor to the program itself.

