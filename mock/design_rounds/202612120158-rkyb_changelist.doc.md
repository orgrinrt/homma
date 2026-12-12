# doc changelist

The round of the topics `what-installs-a-seat-before-this-round`, `the-suite-before-the-design`, `a-step-that-checks-what-it-installs`, `one-run-of-the-steps-a-clone-at-a-time`, `nothing-a-start-runs-waits-on-an-answer`, `what-every-seat-runs-and-where-this-round-stops` and `the-design-sentences-this-round-stands-beside`, the only flat topics in this tree. It designs the two sentences the start round left owed, one run of a clone's steps at a time and a start stopped after any step running again to its end, and with them a step that checks what it installs, a run that nothing can make wait on an answer, and the steps every seat runs.

## mock/DESIGN.md.tmpl

- CHANGE `## A seat and its classes`, `### Three kinds, and they are homma's`: ADD to the bullets of a `start_step` the fields `check`, a list of text, optional; `within`, a `repository`, optional; and `limit`, a whole number of seconds, optional. CHANGE the sentence on the three steps the kinds land in, so the three fields join with a start's kinds.
- CHANGE `## A start`, `### The tree's own files`: CHANGE the paragraph on two starts on one clone owed one at a time, so it says they run one at a time as the section on running says, the rest of it standing.
- CHANGE `## A start`, `### A step`: ADD the check, run before and after the step's run, found as `run` is found, its exit read as current or not, behind being whatever it says; `within`; `limit`; what a step may assume of the steps before it; and the line on what of a step is data. CHANGE the sentence that a step runs from the root with the session's environment, so a step with `within` runs from that repository's clone and every program of the steps is given `GIT_TERMINAL_PROMPT` as `0` and `GIT_ASKPASS` as empty. ADD to the check's refusals the steps of `[start] every_seat`: a seat whose plan holds none of one of them, and an id no row answers.
- ADD `## A start`, `### Every seat`, after `### A step`: `[start] every_seat`, and the dispatcher of git hooks, the memories, a path git-lfs owns that is still a pointer and the engines of a seat, each a step row with a check, said in homma's terms.
- CHANGE `## A start`, `### The repositories a seat needs`: ADD that a clone first asks the remote for its references under `[start] reach_seconds`, sixty where unset, with the repository's line where it does not answer, and that a clone runs in the process of the steps and so asks no terminal and no program.
- CHANGE `## A start`, `### Running, and the record`: CHANGE the paragraph on the steps' own process, so the process starts a session and a group of its own, its input nothing, and every program it runs is given the two variables of git; CHANGE what the record holds, adding the run count, per step the time it began, its check's seconds and whether it was current, and the process of the steps and the group of the step that runs; CHANGE `wait`'s exit 2 to cover a run whose process died, and `wait` no longer waiting on the running mark alone; CHANGE the order of the worst outcome so a step that was current counts as passed. MOVE the paragraph on the record across starts above the two sections below. DELETE the paragraph on what is owed to the work that builds on these rows, which the two sections below design.
- ADD `## A start`, `### One run of a clone's steps at a time`, after `### Running, and the record`: the clone's run lock under the common git directory, the tree's run lock and queue lock in the tree's git directory, each held by the process of the steps alone; a start taking the queue lock before it writes its steps and handing it on; at most one process of a tree's steps running and one waiting; each next step taken from the record; the run count and a step's outcome kept only under its own run; what a second start says.
- ADD `## A start`, `### A run whose process died`, after it: steps owed with the tree's two locks free; `held` and `wait` on it; the next start of any source running what was left; each step in a process group of its own, named in the record while it runs; the wait for the group of the step a dead run was at, a process ended and not reaped counting as ended where the system says so.
- ADD `## A start`, `### No turn, and what a long step says`, after it: no step is a turn; when the steps of each part begin relative to the session's first turn; the file of a step's output written as it runs; the record's times; `held` naming a running step with its seconds.
- CHANGE `## A start`, `### Holding the session's calls`: CHANGE what `held` reads, adding whether the tree's two locks are free, trying each and taking neither; ADD to the reasons it holds: a step running named with its seconds, steps that wait on an earlier start's steps, and a run whose process died, its line naming the step and `homma start`.
- CHANGE `## A start`, `### What a start leaves untouched`: ADD the file of the clone's run lock under the common git directory, and the files of the tree's two locks and of the steps' output in the tree's git directory, to what homma's own part writes.
- CHANGE `## A start`, `### Open`: ADD the hold of two clones' starts on one machine, with its two candidates; a dead run's group on a machine whose first process reaps nothing and that gives no `/proc`; and what a forge answers a fetch of a private repository with no credential, and ssh with no terminal, neither observed.
- CHANGE `## A start`, `### The tests that hold it`: CHANGE the `held` bullet so it reads the record, the digest and the two locks; ADD the bullets of `## Owed by the source, each a test` below.

## mock/crates/homma-org/DESIGN.md.tmpl

- CHANGE `## Seats and classes`: ADD that homma's layer gives `start_step` the fields `check`, `within` and `limit`; that the check refuses a `within` naming a repository the seat neither reads nor pushes to, as for a step's `repositories`, and a `limit` that is no whole number above zero; and that it refuses a seat whose composed steps hold none of a step `[start] every_seat` names, naming both, and an id there no `start_step` row answers.

## Not changed, and why

- `mock/crates/homma-engine/README.md.tmpl`: its paragraph says a start runs the steps the bound seat's classes give in their order and answers whether the calls are held, which stays true.
- `### The order`, `homma start plan` and the two parts of the plan: a check changes nothing of the order, and the plan prints the same lines.
- `### The floor`: nothing of this round installs the program that runs the steps.
- `## The engine at a pin`: kept whole; a step whose check is a launcher answering is how a seat runs an engine.
- `mock/crates/homma-api`, `homma-core`, `homma-store` and `homma-fixture`: no sentence of this round belongs to them. The `[start]` table's two new keys are read where its other keys are read, which the root design names.
- `what-installs-a-seat-before-this-round` and `the-suite-before-the-design` are records of what is, and change no sentence; `the-design-sentences-this-round-stands-beside` lists what this changelist changes and keeps.

## Settled while the design text was written

- `one-run-of-the-steps-a-clone-at-a-time` puts one run lock and one queue lock under the clone's common git directory. A start record is a tree's, so a queue a clone would let a start in one tree leave its steps to a waiter of another tree, which reads the other tree's record and never runs them. The text holds three: the clone's run lock under the common git directory, which keeps every tree's steps one at a time, and a run lock and a queue lock a tree in the tree's git directory, which say whether that tree's steps have a process and keep one waiting. A run whose process died is told by the tree's two.
- `one-run-of-the-steps-a-clone-at-a-time` has a step's programs in the group of the process of the steps, and `nothing-a-start-runs-waits-on-an-answer` ends a step past its `limit` by its process group. Both hold only where each step runs in a group of its own: ending the process's group would end the process with its step, and its group would outlive no step. So each step runs in a group of its own, the record names the group of the step that runs, and the wait after a dead run is for that group.
- `nothing-a-start-runs-waits-on-an-answer`, section 6, adds `[start] reach_seconds` after the sketch; the text carries it in `### The repositories a seat needs`.

## Flat topics on other references

The remote branches of two earlier rounds hold flat topics this branch cannot see: eight left by the round of the engine at a pin, on the rows a release writes, the rows the manifest reads, the launcher's side of a pin, the address of a forge release's file, the release table in a manifest, a run that finishes a release its tag began, the repository's own declaration of its engine and what the design leaves open of a built file; and three left by the round on the hooks path. Each is designed in its own round and asks nothing of this one. They are not pulled into this round, which would make them its work; `what-every-seat-runs-and-where-this-round-stops`, section 3, says where this design meets the first eight, only through the launcher.

## Sketches

- `202612120214_a-run-of-steps-cannot-be-asked-anything`: under a pseudo-terminal a child in a group of its own that reads the terminal is stopped and stays stopped, git asking for a user name among them, and in a session of its own the terminal does not open and git fails at once; `GIT_TERMINAL_PROMPT` as `0` fails git at once; an ask program of git's configuration or of `SSH_ASKPASS` runs where `GIT_ASKPASS` is unset and not where it is empty; a credential helper that never answers keeps git waiting with both variables set. `### Running, and the record`, `### A step` and `### The repositories a seat needs` rest on it. What a forge answers a fetch of a private repository with no credential is not observed.
- `202612120215_a-lock-ends-with-its-holder-and-a-killed-run-leaves-its-group`: a lock std's `File::try_lock` takes is free once its holder is killed, while a program it started runs on, where the descriptor is closed on exec, and held until the program ends where it is handed on; the killed holder's group is there while its program runs and gone once that is killed and reaped. The run lock, the queue lock and the wait for a dead run's group rest on it.

## Owed by the source, each a test

Each a test of its own, over the matrix its bullet names, in `mock/crates/homma-engine/tests/` unless said:

- The check: a step whose check passes is recorded current, its run not made, and passes; one whose check fails runs and checks again, passing where the check then passes and failing, with the check's last lines and the line that it did not pass after the run, where it does not; a check whose first item is not found is a check that fails; a run that fails or stops is read as today and the check not run again; a step with no check runs as today. Each fails where a step passes on its run's exit alone.
- Found as the session finds it: two programs of one name on the path, the check running the first; a relative path from the root and from `within`; an absolute path.
- `within`: the run and the check run from the repository's clone, which is cloned first; a `within` the seat neither reads nor pushes to refused by the check, in `homma-org`'s tests.
- `limit`: a step past its limit has its programs ended, a program it started among them, and fails with the line naming the limit; a step under it passes; a `limit` of zero or no whole number refused by the check.
- A second start changes nothing: over a fixture of three steps each with a check, a second start makes no run, every step current, and the record names each so.
- Each declared thing broken in turn: over the same fixture, each thing a step installs taken away alone, the next start runs that step's run alone and passes; each made unable to be had, that step fails by its id and the rest run.
- Two starts at once: a start while the first one's step runs, of a source that binds and of one that keeps the binding, from one tree and from two trees of the clone, each with a step that writes a mark when it begins and when it ends: no two marks of a begin without an end between them, every step the two starts name run, `wait` returning only after the last, and `held` holding until then; the second start's line names the step that runs and `homma start wait`. Replaces `a_second_start_while_the_first_runs_runs_the_step_in_a_process_of_its_own_and_wait_may_return_first` of `start_record.rs`, which pins the race this round takes away.
- Three starts at once: at most one process of a tree's steps runs and at most one waits, and every step the three name runs.
- A start that binds while a step of the run before it runs: that step's outcome is not written into the new record, which runs it again.
- Stopped after each step: over a fixture of three steps, the process of the steps and its step's programs killed after each step in turn, and then: `held` holds with the line naming the step it was at and `homma start`; `wait` prints the same and exits 2 without waiting; a start of a source that keeps the binding runs the steps left, in the plan's order, and `wait` exits 0; a start that binds runs all three again, each current where it has a check.
- Killed while a step's program runs on: the next process of the steps waits for the group, with its line, and runs once the program ends.
- No terminal: under a pseudo-terminal, a step whose program reads the terminal fails and does not stop the run; a step running git that asks for a credential fails at once with git's line; an ask program in git's configuration is not run.
- The reach: a remote that does not answer within `[start] reach_seconds`, a fixture's credential helper that never answers among the causes, prints the repository's line saying so and leaves the steps needing it unrun; with the key unset the limit is sixty.
- `[start] every_seat`: a seat whose plan lacks a step it names refused by `homma seat check` naming the seat and the step; an id no row answers refused; a role naming classes checked as the seat it forms; the key unset requiring nothing. In `homma-org`'s tests.
- The record: the run count raised by a start that binds and kept by one that keeps the binding; per step the time it began, its check's seconds and whether it was current; the process of the steps and the group of the step that runs named, each step's group its own.
- The file of a step's output: written as the step runs, readable before it ends, made new at the step's next run, named by `homma start show`.
- `held`: its line for steps waiting on an earlier start's, for a step running with its seconds, and for a run whose process died; it reads the record, the digest and the tree's two locks and takes neither, a lock held by a test staying held across it.
- Untouched: the file of the clone's run lock under the common git directory, and the files of the tree's two locks and of the steps' output in the tree's git directory, join the files the untouched test allows, and nothing else does.

## The source, in parts

In an order in which each part lands green alone, each needing only the parts before it.

1. `homma-org`: the three fields of `start_step` in homma's layer, the check's refusals of `within` and `limit`, `[start] every_seat` and `[start] reach_seconds` read with the `[start]` table, and the refusal of a seat lacking an every-seat step.
2. The record: the run count, a step's time begun, its check's seconds, whether it was current, the process of the steps and the group of the step that runs; the record's form refusing what it does not know as today.
3. The runner: a session of its own, the two variables of git, the clone's run lock and the tree's run lock and queue lock, each next step from the record, an outcome kept only under its run, a second start's line; with the test of two starts at once replacing the one that pins the race.
4. The check and `within`: before and after the run, found as `run` is.
5. A run whose process died: `held` and `wait` reading the locks, the next start running what was left, the wait for a dead run's group.
6. `limit`, and the reach before a clone.
7. The file of a step's output, and `homma start show` naming it.
8. The untouched test over the whole start with the new files.
