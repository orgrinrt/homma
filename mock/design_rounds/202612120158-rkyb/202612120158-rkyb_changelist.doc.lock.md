# doc changelist

The round of the topics `what-installs-a-seat-before-this-round`, `the-suite-before-the-design`, `a-step-that-checks-what-it-installs`, `one-run-of-the-steps-a-clone-at-a-time`, `nothing-a-start-runs-waits-on-an-answer`, `what-every-seat-runs-and-where-this-round-stops`, `the-design-sentences-this-round-stands-beside` and `what-the-second-reading-changed`, the only flat topics in this tree. It designs the two sentences the start round left owed, the steps of two starts on one clone run one at a time and a start whose run ended after any step runs again to its end, and with them a step that checks what it installs, a run nothing can make wait on a terminal, and the steps every seat runs. It answers the deprecated changelist of this round that none came after, as its last section says.

## mock/DESIGN.md.tmpl

- CHANGE `## A seat and its classes`, `### Three kinds, and they are homma's`: ADD to the bullets of a `start_step` the fields `check`, a non-empty list of text; `within`, a `repository`; `limit`, a whole number above zero; and `every_seat`, a flag; each optional. CHANGE the sentence on the three steps the kinds land in, so the four fields join the third step with the work that reads each.
- CHANGE `## A start`, `### The tree's own files`: CHANGE the paragraph on two starts on one clone owed one at a time, so the steps of two starts run one at a time as the section on one run of a clone's steps says, and a start's own part is not held so, the rest of it standing.
- CHANGE `## A start`, `### A step`: ADD the check, run before and after the step's run, found as `run` is found, its exit read as current or not, behind being whatever it says; `within`; `limit`, holding each program of the step, run by the law the engine runs every child it may have to end; that a program a step leaves holding the step's output is ended by that law; where the check's output goes; what a step may assume of the steps before it; what of a step is data; that no step installs homma's own engine at the content repository's pin, which is the floor. CHANGE the sentence that a step runs from the root with the session's environment, so a step with `within` runs from that repository's clone, and every program of the steps is given one variable naming the tree's git directory. ADD to the check's refusals a `within` the seat neither reads nor pushes to, a `limit` that is no whole number above zero, and a seat whose plan lacks a step marked `every_seat`.
- ADD `## A start`, `### Every seat`, after `### A step`: the flag `every_seat` and its refusal, said as in `homma-org`, and that what a content repository wants on every seat is its own rows, each a step with a check, homma naming none of them; that a start does the same whether or not a built file of an engine can be had.
- CHANGE `## A start`, `### The repositories a seat needs`: ADD that the clone has no terminal and passes `GIT_TERMINAL_PROMPT` as `0`, leaving the host's credential helper and ask program as they are; that it first asks the remote for its references under `[start] reach_seconds`, sixty where unset and a value of zero refused, run by the law the engine runs every child it may have to end, with the repository's line where it does not answer naming the key; and that the step that needs a repository is marked running before its clone, the clone's lines going to its file.
- CHANGE `## A start`, `### Running, and the record`: CHANGE the paragraph on the steps' own process, so the process starts a session and a group of its own, its input nothing; CHANGE what the record holds: no running mark, and the run count, per step the time it began, its check's seconds and whether it was current; CHANGE `wait`'s exit 2 to cover steps whose process ended before them, `wait` reading the tree's three locks and no mark; CHANGE the worst outcome so a step that was current counts as passed; CHANGE the sentence that a start writes its record before anything else, so it writes it, adding its source and nothing else, before it takes the tree's start lock, and a start that binds begins the record afresh once it holds the start lock, keeping the sources that starts waiting on it wrote. DELETE the paragraph on what is owed to the work that builds on these rows, which the two sections below design.
- ADD `## A start`, `### One run of a clone's steps at a time`, after `### Running, and the record`: that only the steps of a start are held to one at a time and why its own part is not, two starts of one tree taking their own parts in turn, and what a start costs behind a process that waits in the queue; the clone's run lock, the tree's run lock, queue lock and start lock, each the system's lock on a file; the start lock taken after the record's first write and held through a start's own part, and by the prompt verb while it binds or releases; what `held` answers while a start waits on it; the bounded take of the queue lock after the steps are written, probes trying each lock once; the hand-over on unix; at most one process of a tree's steps running and one waiting; each next step taken from the record before it runs; the run count; the holder of the clone's run lock writing into that lock's file its tree and, as each step begins, the step's group, its leader's start time and the boot; the file written whole in place, since the lock is on it; a file that does not read taken as naming no tree and no group; the group cleared as each step ends; what a second start says, naming the tree and the step.
- ADD `## A start`, `### A run whose process ended`, after it: steps owed with the tree's three locks free; `held` and `wait` on it; the next start that binds running the plan again, a start of another source running its own steps and saying the run ended; the next process of any tree that takes the clone's run lock ending the group its file names, only where a process of that number has the leader's start time under the same boot, and saying a group left; that line written into the record of the tree whose process read the file and printed by `homma start show`; that a boot id tells one boot from the next is the system's and unobserved; a start, a prompt or a wait made from inside the steps refused; exit 2's stop kept as it is.
- ADD `## A start`, `### No turn, and what a long step says`, after it: no step is a turn; when the steps of each part begin relative to the session's first turn; the file of a step's output written as it runs; the record's times; `held` naming a running step with its seconds.
- CHANGE `## A start`, `### Holding the session's calls`: CHANGE what `held` reads, adding whether the tree's three locks are free, trying each once and taking none, and the tree the clone's run lock's file names; ADD to the reasons it holds: a start's own part running, a step running named with its seconds, or a clone it waits on, steps that wait on another start's steps, named by tree and step, and steps whose process ended, naming the step and `homma start`; ADD one sentence that a step with no `limit` that never ends holds the session's calls, queues every later start of every tree of the clone, and holds a compaction's session with them, and one that a step's own fetch through an ask program that waits, on a row with no `limit`, waits so.
- CHANGE `## A start`, `### What a start leaves untouched`: ADD the file of the clone's run lock under the common git directory, and the files of the tree's three locks and of the steps' output in the tree's git directory.
- CHANGE `## A start`, `### Open`: CHANGE the clause leaving to the source how the steps' process learns that a prompt was accepted, so it says it is no longer the source's; ADD how long a start may hold the tree's start lock, with what it leaves unbounded and its two candidates; the hold of two clones' steps on one machine, with its two candidates; the hand-over of the queue lock off unix; and what a forge answers a fetch of a private repository with no credential, and ssh with no terminal, neither observed.
- CHANGE `## A start`, `### The tests that hold it`: CHANGE the `held` bullet so it reads the record, the digest and the tree's three locks; ADD the bullets of `## Owed by the source, each a test` below.

## mock/crates/homma-org/DESIGN.md.tmpl

- CHANGE `## Seats and classes`: ADD that homma's layer gives `start_step` the fields `check`, `within`, `limit` and `every_seat`; that the check refuses a `within` naming a repository the seat neither reads nor pushes to, as for a step's `repositories`, a `limit` that is no whole number above zero, and a seat whose composed steps lack a step marked `every_seat`, a role naming classes checked as the seat it forms, naming the seat and the step.

## Not changed, and why

- `mock/crates/homma-engine/README.md.tmpl`: its paragraph says a start runs the steps the bound seat's classes give in their order and answers whether the calls are held, which stays true.
- `### The order`, `homma start plan` and the two parts of the plan: a check changes nothing of the order.
- `### The floor`: nothing of this round installs homma's own engine at its pin.
- `## The engine at a pin`: kept whole; an engine a seat runs is reached by a step whose check runs its launcher.
- The paragraph on the engine's law for a child it may have to end (`## The agent corpus`, on the small model's call): kept whole, and named by `limit`, by the reach and by the ending of a program a step leaves holding its output as the law they use.
- `when` and a step with no `when` running at every start that binds: kept whole; the section on a run whose process ended runs nothing a start's source does not select.
- The sentence that every refusal of a start is written into its record before the start exits: kept whole; a start writes its record before it waits on the start lock.
- `mock/crates/homma-api`, `homma-core`, `homma-store` and `homma-fixture`: no sentence of this round belongs to them. The `[start]` table's new key is read where its other keys are read, which the root design names; the reach runs git's arguments through the engine's runner of a child, so homma's reader of git gains no sentence.
- `what-installs-a-seat-before-this-round` and `the-suite-before-the-design` are records of what is and change no sentence; `the-design-sentences-this-round-stands-beside` lists what the first changelist changed and kept, and `what-the-second-reading-changed` what the later ones change beyond it.

## Settled while the design text was written

- `what-the-second-reading-changed`, sections 1 and 12, has a start take the queue lock and hold it through its own part, so that with the running mark gone a lock says a start's own part runs. Where a process already waits in the queue, the start's take ends without it, and once that process takes the tree's run lock and lets the queue go, a probe could read the tree as passed while the start still writes. The text adds the tree's start lock, taken by a start after its first write of the record and held until it has handed its steps on, taken with no bound, and by the prompt verb while it binds or releases; the queue lock is taken only after the steps are written.

## Flat topics on other references

Eleven flat topics lie on the branches of two rounds of their own that have their ids, and stay there until those rounds are built. Each is named here; none is moved into this round, which would end it here.

Of round `202612112151-dkxs`, on built engines:

- `the-address-of-a-forge-releases-downloads`: nothing; a step whose check runs a launcher reads no address.
- `the-launchers-side-of-a-pin`: nothing; this round adds no case to what the launcher does with a pin, and a step's check meets the launcher only as a program that answers.
- `the-release-table-in-a-manifest`: nothing; a start reads no release table.
- `the-repositorys-own-declaration-of-its-engine`: nothing; homma's own engine stays the floor.
- `the-rows-a-release-writes`: nothing; a start writes and reads no release row.
- `the-rows-the-engine-manifest-reads`: nothing; the `[start]` key this round adds is not of `homma_built`.
- `the-run-that-finishes-a-release-its-tag-began`: nothing; no release runs at a start.
- `what-the-design-leaves-open-of-a-built-file`: nothing; `### Every seat` says a start does the same whether or not a built file of an engine can be had, the launcher building from source where none is fetched.

Of round `202612112230-vown`, on the hooks path:

- `the-gate-reads-the-hooks-value-with-a-reader-of-its-own`: nothing; a start reads no hooks path.
- `the-stop-message-names-what-a-marker-call-cannot-carry`: nothing; a start prints no stop message of a gate.
- `the-tests-of-the-hooks-value-leave-spellings-unseen`: nothing; this round owes no test of the hooks value.

## Sketches

- `202612120214_a-run-of-steps-cannot-be-asked-anything`: under a pseudo-terminal a child in a group of its own that reads the terminal is stopped and stays stopped, git asking for a user name among them, and in a session of its own the terminal does not open and git fails at once; `GIT_TERMINAL_PROMPT` as `0` fails git at once; an ask program of git's configuration or of `SSH_ASKPASS` runs where `GIT_ASKPASS` is unset and not where it is empty; a credential helper that never answers keeps git waiting with both variables set. `### Running, and the record` and `### The repositories a seat needs` rest on it.
- `202612120215_a-lock-ends-with-its-holder-and-a-killed-run-leaves-its-group`: a lock `File::try_lock` takes is free once its holder is killed while a program it started runs on, where the descriptor is closed on exec, and held until the program ends where the descriptor is handed to it; handed across an exec to a runner that marks it closed on exec again and starts a program of its own in a group of its own, it is held while the runner lives and free once the runner is killed, the program running on; a program in the holder's group keeps the group answering with no process of the group's number; a program in a group of its own is a process of the group's number with the leader's start time; the system reports a boot id; each group gone once killed and reaped. The four locks, the hand-over and the ending of an ended run's group rest on it. That a group's number is not given to another while a process of the group lives is not observed, and a sketch that filled the system's process numbers would observe it; that a boot id tells one boot from the next is not observed, and a run read across a restart would observe it.

## Owed by the source, each a test

Each a test of its own, over the matrix its bullet names, in `mock/crates/homma-engine/tests/` unless said:

- The check: a step whose check passes is recorded current, its run not made; one whose check fails runs and checks again, passing where the check then passes and failing, with the check's last lines and the line that it did not pass after the run, where it does not; a check whose first item is not found is a check that fails; a run that fails or stops is read as before and the check not run again; a step with no check runs as before; the step's file holds the check's output, the run's and the check's after it, each under a line naming which. Each fails where a step passes on its run's exit alone.
- Found as the session finds it: of two programs of one name on the path, the check runs the first; a relative path from the root and from `within`; an absolute path.
- `within`: the run and the check run from the repository's clone, which is cloned first; a `within` the seat neither reads nor pushes to refused by the check, in `homma-org`'s tests.
- `limit`: a check past it and a run past it each ended with every program of the step's group, a program it started among them, and the step failed naming the limit; a step under it passing; a `limit` that is no whole number above zero refused by the check.
- The law after a step: a step whose program leaves a process holding the step's output, with no `limit`, ends, the process ended with its group.
- A second start changes nothing: over a fixture of three steps each with a check, a second start makes no run and the record names each current.
- Each declared thing broken in turn: over the same fixture, each thing a step installs taken away alone, the next start runs that step's run alone and passes; each made unable to be had, that step fails by its id, `held` naming it, and the rest run.
- Two starts at once, the second of a source that binds and of one that keeps the binding, from one tree and from two trees of the clone, each step writing a mark when it begins and when it ends: no begin follows another without an end between them, every step the two starts select runs, `wait` returns only after the last, `held` holds until then, and the second start's line names the tree and the step that run and `homma start wait`. Three starts at once: at most one process of a tree's steps runs and at most one waits, and every step the three select runs. Replaces `a_second_start_while_the_first_runs_runs_the_step_in_a_process_of_its_own_and_wait_may_return_first` of `start_record.rs`, whose name and comment pin the race this round takes away.
- A probe beside a start: `held` and `wait` run in a loop beside a start and beside a prompt that binds or releases steps, at every point of each: no start or prompt leaves its steps with no process, `held` never reads a live run as ended, nor a start's own part as passed.
- A start waiting on the start lock: its record holds its source; killed there, it leaves that and nothing owed, and the next start runs as any; a start that binds after it keeps that source.
- A start that binds while a step of the run before it runs: that step's outcome is not written into the new record, which runs it again.
- Ended after each step: over a fixture of three steps, the process of the steps and its step's group killed after each step in turn; `held` holding with the line naming the step it was at and `homma start`; `wait` printing the same and exiting 2 at once; a start of a source that keeps the binding running only the steps its source selects and saying the run ended; a start that binds running all three again, each current where it has a check.
- Ended while a step's program runs on: the next process of the same tree and of another tree of the clone, the first after a start that binds, ends that step's group before its first step, with its line in its own tree's record and printed by `homma start show`, and runs; a group whose leader is gone, one whose leader's start time differs, and one recorded under another boot each left and said.
- A start from inside the steps: a step running `homma start`, `homma start prompt` or `homma start wait` in its own tree refused with exit 1 and the line, and the run going on; the same verbs in another tree not refused; `held` and `show` from a step answering.
- Exit 2: a stopped start stays stopped across a start that keeps the binding, and a start that binds runs the plan from its first step.
- No terminal: under a pseudo-terminal, a step whose program reads the terminal fails and the run goes on; homma's clone of a repository whose fixture's remote asks for a credential fails at once with git's line.
- The reach: a remote that does not answer within `[start] reach_seconds`, a fixture's credential helper that never answers among the causes, gives the repository's line naming the key, its child's group ended, and the steps needing it left unrun; with the key unset the limit is sixty seconds; a value of zero refused; a fixture's ask program in git's configuration, answering, is run and the clone passes.
- `every_seat`: a seat whose plan lacks a step marked so refused by `homma seat check`, naming the seat and the step; a role naming classes checked as the seat it forms; no step marked requiring nothing. In `homma-org`'s tests.
- The record: no running mark; the run count raised by a start that binds and kept by one that keeps the binding; per step the time it began, its check's seconds and whether it was current; a record written before this round still read.
- The file of the clone's run lock, its tree half: the holder's tree written whole in place, a file cut short read as naming no tree, and a start in another tree naming the tree from it.
- The file of the clone's run lock, its group half: while a step runs, its group, its leader's start time and the boot; no group named once a step ends whole or failed; a file cut short read as naming no group, with its line.
- The file of a step's output: written as the step runs and readable before it ends, a clone's lines in it, made new at the step's next run, named by `homma start show`.
- `held`: its line for a start's own part running, for a step running with its seconds, for a clone a step waits on, for steps waiting on another start's naming its tree and step, and for steps whose process ended; it reads the record, the digest, the tree's three locks and the clone's run lock's file, and takes no lock, a lock held by a test staying held across it.
- Untouched: the file of the clone's run lock under the common git directory, and the files of the tree's three locks and of the steps' output in the tree's git directory, join the files the untouched test allows, and nothing else does.

## The source, in parts

In an order in which each part lands green alone, each needing only the parts before it. A field joins homma's layer in the part that reads it.

1. The record and the step's file: the run count, a step's time begun, the step's file of output written as it runs, a clone's lines in it, and `homma start show` naming it; each step run in a group of its own by the engine's law for a child, and a program a step leaves holding its output ended by it; a record written before this part still read. Tests: the record, the file of a step's output, the law after a step.
2. Liveness and the runner, together: the running mark gone and liveness read from the tree's three locks by `held` and `wait`, with the four locks that make it true; a session of its own; the variable naming the tree's git directory; the record's first write adding the source alone before the start lock, and a start that binds beginning the record afresh under it, keeping the waiting starts' sources; the bounded take of the queue lock; the hand-over on unix; each next step from the record; an outcome kept only under its run; the holder's tree written whole in place into the clone's lock file, a file cut short read as naming no tree; a second start's line and `held`'s lines for a start's own part, a step running with its seconds and another tree's step. Tests: two starts at once, replacing the one that pins the race; the probe beside a start; a start waiting on the start lock; a start that binds while a step of the run before it runs; the tree half of the file of the clone's run lock; `held`.
3. The prompt verb in the same protocol. Test: the probe beside a prompt.
4. A start, a prompt or a wait from inside the steps refused. Test: a start from inside the steps.
5. A run whose process ended: `held`'s and `wait`'s line for it; the next start that binds running the plan again, a start of another source saying the run ended; the step's group, its leader's start time and the boot written into the clone's lock file as each step begins and cleared as it ends, so they cross a start that binds, and the next process of any tree that takes the clone's run lock ending that group where they still name it, its line written into its own tree's record. Tests: ended after each step; ended while a step's program runs on; exit 2; the group half of the file of the clone's run lock.
6. `check`, in homma's layer and the runner: before and after the run, found as `run` is, current recorded, its output in the step's file. Tests: the check; found as the session finds it; a second start changes nothing; each declared thing broken in turn.
7. `within`, in homma's layer and the runner, with its refusal. Test: `within`.
8. `limit`, in homma's layer and the runner, by the engine's law for each program of a step, with its refusal. Test: `limit`.
9. `every_seat`, in homma's layer and `homma seat check`. Test: `every_seat`.
10. `[start] reach_seconds` read with the `[start]` table, a value of zero refused; the reach before a clone, by the engine's law, its line naming the key. Tests: no terminal; the reach.
11. The untouched test over the whole start with the new files.

## Comparison to deprecated changelist

The deprecated changelist that none came after is `202612120158-rkyb_changelist.doc.deprecated.3.md`, the third lock, withdrawn after a third reading that let the source start once five sentences and two placements of tests were written. This changelist is that one with those added.

### mock/design.md.tmpl

Kept whole: the check, `within`, `limit`, the four locks, the run count, the session of its own, the step's file, the terminal alone turned off with `GIT_TERMINAL_PROMPT` as `0` on homma's clone, `GIT_ASKPASS` and `SSH_ASKPASS` left as the host has them, and an ended group ended only by its leader under the same boot. Added: a start's first write adds its source alone, and a start that binds begins the record afresh once it holds the start lock, keeping the sources waiting starts wrote; the clone's run lock's file written whole in place, a file that does not read taken as naming nothing, and the group cleared as each step ends; the line naming a group ended or left written into the reading tree's record and printed by `homma start show`; that a boot id tells one boot from the next is unobserved; the start lock's want of a bound moved into `### Open` with what it leaves unbounded; the test of the clone's run lock's file widened to its clearing and to a file that does not read.

### mock/crates/homma-org/design.md.tmpl

Kept whole.

### not changed, and why

Kept whole.

### settled while the design text was written

Kept whole.

### flat topics on other references

Kept whole.

### sketches

Kept, with the second sketch's boot id said unobserved across a restart. No sketch is changed. `File::try_lock` is still the lock it observes.

### owed by the source, each a test

Kept, with the test of a start waiting on the start lock widened to the sources a binding start keeps, the test of the clone's run lock's file split into its tree half and its group half, and the ended group's line placed in its tree's record.

### the source, in parts

Kept in its order, with each part naming its tests: the test of a start waiting on the start lock in part 2, which makes it pass; the test of the clone's run lock's file split between part 2, its tree half, and part 5, its group half.

### comparison to deprecated changelist

The deprecated changelist's own comparison stands; this one adds nothing to it.
