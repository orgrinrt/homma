# Sketch findings: the mount table a process with no privilege reads names every mount point it is given

**Date:** 2026-12-14
**Outcome:** INCONCLUSIVE
**Unblocks:** the protected-path function of a start's removals taking the mount table's mark as a fact handed to it, the mark being that the table names the entry's path as a mount point, read by a process with no privilege. Whether a bind mount is among what the table names stays unobserved, as the root design says.

## Hypothesis
A start reads the mount table as the process it runs as, which may hold no privilege. The design finds a mount point where an entry's device differs from its parent's, or where the mount table names it, and says that a mount of the same file system keeps its device, so only the table tells it. That needs the table to be readable with no privilege and to name the mount points a privileged reader is given. Whether it names a bind mount to such a process is the question the design leaves unobserved. Settled by reading the process's own mount table before and after dropping every privilege in one process, and comparing each entry with the device `stat` gives its mount point and the mount point's parent. Nothing is mounted.

## What was tried, in order
Built with `cargo build --offline` under the repository's toolchain, run as a privileged user so the drop is real. The program prints, in this order:

- the user, group and capability set the process started with, and whether it can open a directory only the privileged user opens;
- the number of entries the table held as started;
- the same after the drop to an unprivileged user with an empty capability set, and whether that directory opens now;
- how many entries are the same before and after, and how many are in one of the two only;
- one line per entry: its path, its root, the device the table gives, the device `stat` gives the path, the parent's device, and whether the entry's device differs from its parent's;
- how many mount points are found by device, how many by the table alone, how many entries have a table device other than the one `stat` gives (a mount over it), and how many have a root other than the root of their file system, which is a bind mount's mark;
- a contrast: a directory that is no mount point, its device and its parent's.

The run showed the drop real: the directory the process opened before was refused after it, and the capability set was empty. The table held the same entries before and after, field for field. Every mount point the table named was also found by its device differing from its parent's, none was found by the table alone, and no entry had a root other than the root of its file system. The contrast directory was not named by the table and carried its parent's device. Two paths each held two stacked mounts, and for each the table gave both while `stat` gave the device of the upper one only.

The counts of the run:

- entries read as started: 26; with no privilege: 26;
- the same before and after: 26; in one of the two only: 0;
- found by device: 25, every entry but the root of the tree; found by the table alone: 0;
- entries under a mount stacked on the same path, whose table device is not the one `stat` gives: 2, one on each of two paths;
- entries with a root other than the root of their file system, a bind mount's mark: 0.

Shown able to fail: the drop is seen by the refusal of the directory the process opened before; the contrast directory, on the same device as its parent, is not named by the table; and the stacked mounts show a table entry whose device is not the one `stat` gives, so the comparison of the two does tell them apart.

## The result
- A process with no user, group or capability of privilege reads the whole mount table: the same 26 entries, field for field, that the privileged process read.
- The table names each mount point by its path. Where two mounts lie on one path, it names both, and `stat` gives the device of the upper one only, so the table's device is not the device of what is reached there. The mark the protected-path function is handed is therefore that the table names the path as a mount point, matched by path, and never the table's device.
- On the machine of the run every mount point the table names is also found by its device differing from its parent's. No entry carries a root other than the root of its file system, so no bind mount of a directory is in the table, and none of the same device as its parent.
- A directory that is no mount point is not named by the table and carries its parent's device.

## What is NOT established
- Whether the table names a bind mount to a process with no privilege. The machine of the run has none, and the sketch mounts nothing, so it cannot tell. Reading the table after a bind mount made in an unprivileged user and mount namespace would observe it, as the root design says. The protected-path function takes the mark as a fact it is handed, so where the table names a bind mount the function finds it a mount point, and where it does not the walk goes into the mount as into any directory.
- Whether another machine's table hides entries from a process with no privilege, by a mount namespace of its own or by a restricted view of the process information.
