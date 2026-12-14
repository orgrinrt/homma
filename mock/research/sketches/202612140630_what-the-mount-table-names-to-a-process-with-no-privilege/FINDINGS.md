# Sketch findings: the mount table a process with no privilege reads names every mount point it is given

**Date:** 2026-12-14
**Outcome:** INCONCLUSIVE
**Unblocks:** the protected-path function of a start's removals taking the mount table's mark as a fact handed to it, the mark being that the table names the entry's path as a mount point, read by a process with no privilege. Whether a bind mount is among what the table names stays unobserved, as the root design says.

## Hypothesis
A start reads the mount table as the process it runs as, which may hold no privilege. The design finds a mount point where an entry's device differs from its parent's, or where the mount table names it, and says that a mount of the same file system keeps its device, so only the table tells it. That needs the table to be readable with no privilege and to name the mount points a privileged reader is given. Whether it names a bind mount to such a process is the question the design leaves unobserved. Settled by reading `/proc/self/mountinfo` before and after dropping every privilege in one process, and comparing each entry with the device `stat` gives its mount point and the mount point's parent. Nothing is mounted.

## What was tried, in order
Built with `cargo build --offline` under the repository's toolchain (libc 0.2 from the local registry), run as the machine's privileged user so the drop is real:

```
started as uid 0 euid 0, CapEff 000001fffeffffff, /root opens: true
the table as started: 26 entries
dropped to uid 65534 euid 65534, CapEff 0000000000000000, /root opens: false
the table with no privilege: 26 entries, 26 the same as started, 0 only as started, 0 only now
  /proc root / table (0, 21) stat Some((0, 21)) parent Some((254, 0)): its device differs from its parent's
  /dev/shm root / table (0, 24) stat Some((0, 28)) parent Some((0, 6)): its device differs from its parent's
  /dev/pts root / table (0, 25) stat Some((0, 27)) parent Some((0, 6)): its device differs from its parent's
  / root / table (254, 0) stat Some((254, 0)) parent Some((254, 0)): the root of the tree
  /opt/rclone root / table (254, 16) stat Some((254, 16)) parent Some((254, 0)): its device differs from its parent's
  /dev/pts root / table (0, 27) stat Some((0, 27)) parent Some((0, 6)): its device differs from its parent's
  /dev/shm root / table (0, 28) stat Some((0, 28)) parent Some((0, 6)): its device differs from its parent's
  /sys/fs/cgroup root / table (0, 29) stat Some((0, 29)) parent Some((0, 22)): its device differs from its parent's
found by device: 25; found by the table alone: 0
entries whose stat device is not the table's (a mount over it): 2
entries whose root is not /, a bind mount's mark: 0
contrast /usr/bin: named false, device Some((254, 0)), parent Some((254, 0))
```

Eighteen lines of the same shape, each a mount of another device than its parent's, are left out above. The whole output is the run of `src/main.rs` as it stands.

Shown able to fail: the drop is seen by the process being refused `/root`, which it opened before; the contrast directory `/usr/bin`, on the same device as its parent, is not named by the table; and the two stacked mounts on `/dev/shm` and `/dev/pts` show a table entry whose device is not the one `stat` gives, so the comparison of the two does tell them apart.

## The result
- A process with no user, group or capability of privilege reads the whole mount table: the same 26 entries, field for field, that the privileged process read.
- The table names each mount point by its path. Where two mounts lie on one path, it names both, and `stat` gives the device of the upper one only, so the table's device is not the device of what is reached there. The mark the protected-path function is handed is therefore that the table names the path as a mount point, matched by path, and never the table's device.
- On this machine every mount point the table names is also found by its device differing from its parent's. No entry carries a root other than `/`, so no bind mount of a directory is in the table, and none of the same device as its parent.
- A directory that is no mount point is not named by the table and carries its parent's device.

## What is NOT established
- Whether the table names a bind mount to a process with no privilege. This machine has none, and the sketch mounts nothing, so it cannot tell. Reading the table after a bind mount made in an unprivileged user and mount namespace would observe it, as the root design says. The protected-path function takes the mark as a fact it is handed, so where the table names a bind mount the function finds it a mount point, and where it does not the walk goes into the mount as into any directory.
- Whether another machine's table hides entries from a process with no privilege, by a mount namespace of its own or by a restricted `/proc`.
