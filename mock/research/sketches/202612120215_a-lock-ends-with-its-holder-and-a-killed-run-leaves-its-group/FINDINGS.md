# Sketch findings: the system's lock on a file is free once its holder is killed, a handed-over lock is held by its receiver alone, and a killed run's step group is known by its leader's number and start time

**Date:** 2026-12-12
**Outcome:** WORKS
**Unblocks:** the clone's run lock and the tree's run, queue and start locks, each held by one process and handed to no program of a step; a run whose process ended told by the tree's locks being free; the hand-over of the queue lock across an exec to a process that closes it on exec again; the ending of an ended run's step group only where a process of its number has the leader's start time under the same boot.

## Hypothesis
A lock taken by std's `File::try_lock` ends with its holder, however the holder ends. A descriptor std opens is closed on exec, so a program the holder starts does not keep the lock. One the descriptor is handed to across an exec keeps it until it ends. A receiver that marks the handed descriptor closed on exec again, and starts a program of its own, holds the lock alone. After the holder is killed, a program's process group still answers signal 0 while the program lives. A process with the group's number exists, with the leader's start time, only where the program leads its own group. The system reports a boot id. Each group is gone once killed and reaped.

## What was tried, in order
Built with `cargo build --offline` under the repository's toolchain, with libc 0.2 from the local registry. Each holder was started in a session of its own; it takes the lock, starts `sleep 30` and waits.
- The lock is probed by a `try_lock` from the sketch's own descriptor, let go at once.
- A group is probed by `kill(-group, 0)`.
- "A process has the group's number" is whether `/proc/<group>/stat` reads.
- The leader's start time is its field 22, read before and after the kill.

Four cases:
- **ClosedOnExec**: the descriptor closed on exec; the program in the holder's group.
- **HandedOn**: close-on-exec cleared; the program keeps the descriptor across its exec.
- **OwnGroup**: the descriptor closed on exec; the program in a group of its own.
- **HandOver**: the holder clears close-on-exec and starts a runner, giving it the descriptor's number. The runner marks it closed on exec again and starts `sleep` in a group of its own. The holder then ends by itself, and later the runner is killed.

```
the system reports a boot id: true
[ClosedOnExec]
  while the holder lives: lock free = false
  the holder killed and reaped: lock free = true, the program's group answers = true, a process has the group's number = false, that process has the leader's start time = false, program state = Some('S')
  the group killed: gone after Some(11) checks a tenth of a second apart, lock free = true
[HandedOn]
  while the holder lives: lock free = false
  the holder killed and reaped: lock free = false, the program's group answers = true, a process has the group's number = false, that process has the leader's start time = false, program state = Some('S')
  the group killed: gone after Some(20) checks a tenth of a second apart, lock free = true
[OwnGroup]
  while the holder lives: lock free = false
  the holder killed and reaped: lock free = true, the program's group answers = true, a process has the group's number = true, that process has the leader's start time = true, program state = Some('S')
  the group killed: gone after Some(19) checks a tenth of a second apart, lock free = true
[HandOver]
  the start ended, the runner holding the lock: lock free = false
  the runner killed, its program running on in its own group (state Some('S')): lock free after Some(1) checks a tenth of a second apart
  the program's group killed: gone after Some(19) checks
```

How the sketch shows it can fail:
- HandedOn's lock stays held after the kill, where the other cases' locks are free, so the probe tells a held lock from a free one.
- ClosedOnExec's group answers with no process of its number, where OwnGroup's leader is there with its start time, so the two reads tell those cases apart.
- In HandOver the lock is held after the handing process ends and freed only once the receiver is killed, while the receiver's program runs on.

## The result
- With the descriptor closed on exec, the lock is free once its holder is killed and reaped, while the program it started still runs (state `S`).
- With the descriptor handed to the program, the lock stays held until the program is killed too.
- Handed across an exec to a runner that marks it closed on exec again and starts a program of its own, the lock is held while the runner lives. It is free within a tenth of a second of the runner being killed, while that program runs on in its own group.
- A program in a group of its own leads it: a process has the group's number, with the start time it had, after the process that started it is killed.
- A group whose leader was killed while a program of it runs on still answers signal 0, though no process has the group's number.
- The system reports a boot id.
- Each group is gone once killed and reaped, within one to two seconds of checks a tenth of a second apart. A process ended and not yet reaped still answers for its group.

## What is NOT established
- That a group's number is not given to another process while a process of the group lives. Observing it would take a sketch that fills the system's process numbers.
- Behaviour across a restart of the machine; the boot id was read, not compared across a restart.
- A machine whose first process never reaps orphans.
- Platforms other than this Linux container, including whether std's `try_lock` there is the same lock and whether a descriptor can be handed to a child there.
- A program that leaves its group for one of its own.

