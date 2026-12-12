# doc changelist

The round of the topics `what-installs-a-seat-before-this-round`, `the-suite-before-the-design`, `a-step-that-checks-what-it-installs`, `one-run-of-the-steps-a-clone-at-a-time`, `nothing-a-start-runs-waits-on-an-answer`, `what-every-seat-runs-and-where-this-round-stops`, `the-design-sentences-this-round-stands-beside` and `what-the-second-reading-changed`, the only flat topics in this tree. It designs the two sentences the start round left owed, the steps of two starts on one clone run one at a time and a start whose run ended after any step runs again to its end, and with them a step that checks what it installs, a run nothing can make wait on a terminal, and the steps every seat runs. It answers the deprecated changelist of this round, as its last section says.

## mock/DESIGN.md.tmpl

- CHANGE `## A seat and its classes`, `### Three kinds, and they are homma's`: ADD to the bullets of a `start_step` the fields `check`, a non-empty list of text; `within`, a `repository`; `limit`, a whole number above zero; and `every_seat`, a flag; each optional. CHANGE the sentence on the three steps the kinds land in, so the four fields join the third step with the work that reads each.
- CHANGE `## A start`, `### The tree's own files`: CHANGE the paragraph on two starts on one clone owed one at a time, so the steps of two starts run one at a time as the section on one run of a clone's steps says, and a start's own part is not held so, the rest of it standing.
- CHANGE `## A start`, `### A step`: ADD the check, run before and after the step's run, found as `run` is found, its exit read as current or not, behind being whatever it says; `within`; `limit`, holding each program of the step, run by the law the engine runs every child it may have to end; what a step may assume of the steps before it; what of a step is data; that no step installs homma's own engine at the content repository's pin, which is the floor. CHANGE the sentence that a step runs from the root with the session's environment, so a step with `within` runs from that repository's clone, and every program of the steps is given one variable naming the tree's git directory. ADD to the check's refusals a `within` the seat neither reads nor pushes to, a `limit` that is no whole number above zero, and a seat whose plan holds no step marked `every_seat`.
- ADD `## A start`, `### Every seat`, after `### A step`: the flag `every_seat` and its refusal, and that what a content repository wants on every seat is its own rows, each a step with a check, homma naming none of them.
- CHANGE `## A start`, `### The repositories a seat needs`: ADD that the clone has no terminal and passes `GIT_TERMINAL_PROMPT` as `0`, leaving the host's credential helper and ask program as they are; that it first asks the remote for its references under `[start] reach_seconds`, sixty where unset, run by the law the engine runs every child it may have to end, with the repository's line where it does not answer naming the key; and that the step that needs a repository is marked running before its clone, the clone's lines going to its file.
- CHANGE `## A start`, `### Running, and the record`: CHANGE the paragraph on the steps' own process, so the process starts a session and a group of its own, its input nothing; CHANGE what the record holds: no running mark, and the run count, per step the time it began, its check's seconds and whether it was current, and the group of the step that runs with its leader's start time; CHANGE `wait`'s exit 2 to cover steps whose process ended before them, `wait` reading the tree's three locks and no mark; CHANGE the worst outcome so a step that was current counts as passed. DELETE the paragraph on what is owed to the work that builds on these rows, which the two sections below design.
- ADD `## A start`, `### One run of a clone's steps at a time`, after `### Running, and the record`: that only the steps of a start are held to one at a time and why its own part is not, two starts of one tree taking their own parts in turn; the clone's run lock, the tree's run lock, queue lock and start lock, each the system's lock on a file; the start lock held by a start through its own part and by the prompt verb while it binds or releases; the bounded take of the queue lock after the steps are written, probes trying each lock once; the hand-over on unix; at most one process of a tree's steps running and one waiting; each next step taken from the record before it runs; the run count; the holder of the clone's run lock writing its tree into that lock's file; what a second start says, naming the tree and the step.
- ADD `## A start`, `### A run whose process ended`, after it: steps owed with the tree's three locks free; `held` and `wait` on it; the next start that binds running the plan again, a start of another source running its own steps and saying the run ended; the next process ending the group of the step the run was at, where its number is still that group's, by the same law; a start, a prompt or a wait made from inside the steps refused; exit 2's stop kept as it is.
- ADD `## A start`, `### No turn, and what a long step says`, after it: no step is a turn; when the steps of each part begin relative to the session's first turn; the file of a step's output written as it runs; the record's times; `held` naming a running step with its seconds.
- CHANGE `## A start`, `### Holding the session's calls`: CHANGE what `held` reads, adding whether the tree's three locks are free, trying each once and taking none, and the tree the clone's run lock's file names; ADD to the reasons it holds: a start's own part running, a step running named with its seconds, or a clone it waits on, steps that wait on another start's steps, named by tree and step, and steps whose process ended, naming the step and `homma start`; ADD one sentence that a step with no `limit` that never ends holds the session's calls, queues every later start of every tree of the clone, and holds a compaction's session with them.
- CHANGE `## A start`, `### What a start leaves untouched`: ADD the file of the clone's run lock under the common git directory, and the files of the tree's three locks and of the steps' output in the tree's git directory.
- CHANGE `## A start`, `### Open`: DELETE the clause leaving to the source how the steps' process learns that a prompt was accepted; ADD the hold of two clones' steps on one machine, with its two candidates; the hand-over of the queue lock off unix; and what a forge answers a fetch of a private repository with no credential, and ssh with no terminal, neither observed.
- CHANGE `## A start`, `### The tests that hold it`: CHANGE the `held` bullet so it reads the record, the digest and the tree's three locks; ADD the bullets of `## Owed by the source, each a test` below.

## mock/crates/homma-org/DESIGN.md.tmpl

- CHANGE `## Seats and classes`: ADD that homma's layer gives `start_step` the fields `check`, `within`, `limit` and `every_seat`; that the check refuses a `within` naming a repository the seat neither reads nor pushes to, as for a step's `repositories`, a `limit` that is no whole number above zero, and a seat whose composed steps hold no step marked `every_seat`, a role naming classes checked as the seat it forms, naming the seat and the step.

## Not changed, and why

- `mock/crates/homma-engine/README.md.tmpl`: its paragraph says a start runs the steps the bound seat's classes give in their order and answers whether the calls are held, which stays true.
- `### The order`, `homma start plan` and the two parts of the plan: a check changes nothing of the order.
- `### The floor`: nothing of this round installs homma's own engine at its pin.
- `## The engine at a pin`: kept whole; an engine a seat runs is reached by a step whose check runs its launcher.
- The paragraph on the engine's law for a child it may have to end (`## The agent corpus`, on the small model's call): kept whole, and now named by `limit` and by the reach as the law they use.
- `when` and a step with no `when` running at every start that binds: kept whole; the section on a run whose process ended runs nothing a start's source does not select.
- `mock/crates/homma-api`, `homma-core`, `homma-store` and `homma-fixture`: no sentence of this round belongs to them. The `[start]` table's new key is read where its other keys are read, which the root design names; the reach runs git's arguments through the engine's runner of a child, so homma's reader of git gains no sentence.
- `what-installs-a-seat-before-this-round` and `the-suite-before-the-design` are records of what is and change no sentence; `the-design-sentences-this-round-stands-beside` lists what the first changelist changed and kept, and `what-the-second-reading-changed` what this one changes beyond it.

## Settled while the design text was written

- `what-the-second-reading-changed`, sections 1 and 12, has a start take the queue lock and hold it through its own part, so that with the running mark gone a lock says a start's own part runs. Where a process already waits in the queue, the start's take ends without it, and once that process takes the tree's run lock and lets the queue go, a probe could read the tree as passed while the start still writes. The text adds the tree's start lock, held by a start from before its first write until it has handed its steps on, taken with no bound since a start's own part ends by itself, and by the prompt verb while it binds or releases; the queue lock is taken only after the steps are written. `held` holds while a start's own part runs, and two starts of one tree take their own parts in turn.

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
- `what-the-design-leaves-open-of-a-built-file`: nothing; a start does the same whether or not a built file can be had.

Of round `202612112230-vown`, on the hooks path:

- `the-gate-reads-the-hooks-value-with-a-reader-of-its-own`: nothing; a start reads no hooks path.
- `the-stop-message-names-what-a-marker-call-cannot-carry`: nothing; a start prints no stop message of a gate.
- `the-tests-of-the-hooks-value-leave-spellings-unseen`: nothing; this round owes no test of the hooks value.

## Sketches

- `202612120214_a-run-of-steps-cannot-be-asked-anything`: under a pseudo-terminal a child in a group of its own that reads the terminal is stopped and stays stopped, git asking for a user name among them, and in a session of its own the terminal does not open and git fails at once; `GIT_TERMINAL_PROMPT` as `0` fails git at once; an ask program of git's configuration or of `SSH_ASKPASS` runs where `GIT_ASKPASS` is unset and not where it is empty; a credential helper that never answers keeps git waiting with both variables set. `### Running, and the record` and `### The repositories a seat needs` rest on it.
- `202612120215_a-lock-ends-with-its-holder-and-a-killed-run-leaves-its-group`, widened in this correction: a lock `File::try_lock` takes is free once its holder is killed while a program it started runs on, where the descriptor is closed on exec, and held across that program's exec until it ends where the descriptor is handed on; a program in the holder's group keeps the group answering after its leader is gone, the number held with no process of it; a program in a group of its own keeps its own start time as the group's leader; each group gone once killed and reaped. The three locks, the hand-over and the ending of a dead run's group rest on it. That a group's number is not taken again while a process of the group lives is not observed.

## Owed by the source, each a test

Each a test of its own, over the matrix its bullet names, in `mock/crates/homma-engine/tests/` unless said:

- The check: a step whose check passes is recorded current, its run not made; one whose check fails runs and checks again, passing where the check then passes and failing, with the check's last lines and the line that it did not pass after the run, where it does not; a check whose first item is not found is a check that fails; a run that fails or stops is read as before and the check not run again; a step with no check runs as before. Each fails where a step passes on its run's exit alone.
- Found as the session finds it: of two programs of one name on the path, the check runs the first; a relative path from the root and from `within`; an absolute path.
- `within`: the run and the check run from the repository's clone, which is cloned first; a `within` the seat neither reads nor pushes to refused by the check, in `homma-org`'s tests.
- `limit`: a check past it and a run past it each ended with every program of the step's group, a program it started among them, and the step failed naming the limit; a step under it passing; a `limit` that is no whole number above zero refused by the check.
- A second start changes nothing: over a fixture of three steps each with a check, a second start makes no run and the record names each current.
- Each declared thing broken in turn: over the same fixture, each thing a step installs taken away alone, the next start runs that step's run alone and passes; each made unable to be had, that step fails by its id, `held` naming it, and the rest run.
- Two starts at once, the second of a source that binds and of one that keeps the binding, from one tree and from two trees of the clone, each step writing a mark when it begins and when it ends: no begin follows another without an end between them, every step the two starts select runs, `wait` returns only after the last, `held` holds until then, and the second start's line names the tree and the step that run and `homma start wait`. Three starts at once: at most one process of a tree's steps runs and at most one waits, and every step the three select runs. Replaces `a_second_start_while_the_first_runs_runs_the_step_in_a_process_of_its_own_and_wait_may_return_first` of `start_record.rs`, whose name and comment pin the race this round takes away.
- A probe beside a start: `held` and `wait` run in a loop beside a start and a prompt that binds, at every point of the start: no start leaves its steps with no process, and `held` never reads a live run as ended.
- The prompt verb: a prompt accepted while the first part runs, and one while no process runs, each leaving the second part run by one process, and `held` never reading a run as ended between.
- A start that binds while a step of the run before it runs: that step's outcome is not written into the new record, which runs it again.
- Ended after each step: over a fixture of three steps, the process of the steps and its step's group killed after each step in turn; `held` holding with the line naming the step it was at and `homma start`; `wait` printing the same and exiting 2 at once; a start of a source that keeps the binding running only the steps its source selects and saying the run ended; a start that binds running all three again, each current where it has a check.
- Ended while a step's program runs on: the next process of the steps ends that step's group before its first step, with its line, and runs; a group whose leader's start time differs from the record's left and said.
- A start from inside the steps: a step running `homma start`, `homma start prompt` or `homma start wait` in its own tree refused with exit 1 and the line, and the run going on; the same verbs in another tree not refused; `held` and `show` from a step answering.
- Exit 2: a stopped start stays stopped across a start that keeps the binding, and a start that binds runs the plan from its first step.
- No terminal: under a pseudo-terminal, a step whose program reads the terminal fails and the run goes on; homma's clone of a repository whose fixture's remote asks for a credential fails at once with git's line.
- The reach: a remote that does not answer within `[start] reach_seconds`, a fixture's credential helper that never answers among the causes, gives the repository's line naming the key, its child's group ended, and the steps needing it left unrun; with the key unset the limit is sixty seconds; a fixture's ask program in git's configuration, answering, is run and the clone passes.
- `every_seat`: a seat whose plan lacks a step marked so refused by `homma seat check`, naming the seat and the step; a role naming classes checked as the seat it forms; no step marked requiring nothing. In `homma-org`'s tests.
- The record: no running mark; the run count raised by a start that binds and kept by one that keeps the binding; per step the time it began, its check's seconds and whether it was current; the group of the step that runs with its leader's start time; a record written before this round still read.
- The file of a step's output: written as the step runs and readable before it ends, a clone's lines in it, made new at the step's next run, named by `homma start show`.
- `held`: its line for a step running with its seconds, for a clone a step waits on, for steps waiting on another start's naming its tree and step, and for steps whose process ended; it reads the record, the digest and the tree's three locks and takes neither, a lock held by a test staying held across it.
- Untouched: the file of the clone's run lock under the common git directory, and the files of the tree's three locks and of the steps' output in the tree's git directory, join the files the untouched test allows, and nothing else does.

## The source, in parts

In an order in which each part lands green alone, each needing only the parts before it. A field joins homma's layer in the part that reads it.

1. The record: no running mark, liveness read from the tree's three locks by `held` and `wait`; the run count; a step's time begun; the group of the step that runs and its leader's start time, each step run in a group of its own by the engine's law for a child; a record written before this part still read. `held`'s and `wait`'s lines for a step running with its seconds and for steps whose process ended.
2. The runner: a session of its own, the variable naming the tree's git directory, the clone's run lock and the tree's run lock, queue lock and start lock, the start lock held through a start's own part, the bounded take of the queue lock, the hand-over on unix, each next step from the record, an outcome kept only under its run, the holder's tree written into the clone's lock file, a second start's line and `held`'s line naming another tree's step; the test of two starts at once replacing the one that pins the race; the probe test.
3. The prompt verb in the same protocol, with its test.
4. A start, a prompt or a wait from inside the steps refused.
5. A run whose process ended: the next start that binds running the plan again, a start of another source saying the run ended, the next process ending the dead step's group where its number is still that group's.
6. `check`, in homma's layer and the runner: before and after the run, found as `run` is, current recorded; where the check's output goes in the step's file.
7. `within`, in homma's layer and the runner, with its refusal.
8. `limit`, in homma's layer and the runner, by the engine's law for each program of a step, with its refusal.
9. `every_seat`, in homma's layer and `homma seat check`.
10. `[start] reach_seconds` read with the `[start]` table, a value of zero refused; the reach before a clone, by the engine's law, its line naming the key.
11. The file of a step's output, a clone's lines in it, and `homma start show` naming it.
12. The untouched test over the whole start with the new files.

## Comparison to deprecated changelist

The deprecated changelist was locked once and withdrawn after a second reading found sixteen points; `what-the-second-reading-changed` holds each.

### mock/design.md.tmpl

Kept: the check, `within`, `limit`, the three locks with a fourth added, the tree's start lock, which says a start's own part runs now that the running mark is gone, the run count, the session of its own, the record's times and the step's file. Changed: every program of the steps no longer gets `GIT_ASKPASS` emptied, which silenced a host that hands git its credentials through an ask program; the terminal alone is turned off, homma's clone passing `GIT_TERMINAL_PROMPT` as `0` as it did, and an ask program of git's configuration or of `SSH_ASKPASS` that waits is ended by the reach's limit. `[start] every_seat` is a flag on the row. The four bullets of every seat are gone. The queue lock is taken by a bounded take so a probe is not read as a waiter, and the prompt verb takes it too. A dead run's leftovers run at the next start that binds, not at a start of any source, so `when` stands whole. `limit` and the reach run by the engine's one law for a child. A dead run's step group is ended, not waited for, where its number is still that group's. A start inside the steps is refused. The running mark is gone. A step that never ends is said in the holding section.

### mock/crates/homma-org/design.md.tmpl

Kept: `check`, `within`, `limit` and their refusals. Changed: `every_seat` is a flag of `start_step`, refused on a seat that lacks a step so marked, and the refusal of an id no row answers goes with the list.

### not changed, and why

Kept, with two added: the engine's law for a child, now named by `limit` and the reach, and `when`, now said kept.

### settled while the design text was written

The three locks of the deprecated changelist's settled section stand, with the tree's start lock added; its correction of each step's own group stands, the group now ended rather than waited for. Its addition of the reach stands, with the ask programs left on.

### flat topics on other references

The deprecated changelist left the eleven unnamed; this one names each with why nothing.

### sketches

The first sketch's sentences stand, with `GIT_ASKPASS` no longer set by a start. The second sketch is widened to a program in a group of its own, and what it showed of a group answering with no leader is what the ending of a dead run's group rests on; `File::try_lock` is still the lock it observes.

### owed by the source, each a test

Kept, changed for the points above, and added: the probe beside a start, the prompt verb, a start from inside the steps, exit 2 kept, and the reach with an answering ask program.

### the source, in parts

Reordered so a field joins homma's layer in the part that reads it, with the parts the second reading found missing: each step's own group and its record, `held`'s new lines, the prompt verb, the refusal inside the steps.
