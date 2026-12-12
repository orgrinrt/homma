# source changelist

Descends from `202612120158-rkyb_changelist.doc.lock.md`, which designs a step that checks what it
installs, the steps of a clone's starts run one at a time, a run whose process ended, a run nothing
can make wait on a terminal and the steps every seat runs, and orders the source in eleven parts,
each landing green alone and needing only the parts before it. This changelist lists the eleven in
that order with the tests each owes. A part says under its heading whether it is built; a part not
yet built says what it will change and the tests it owes, and is written out whole when it is built.
Each change that has behaviour has a test committed failing first, or shown failing with the
mutation its comment names, and the code after it.

The topics of the round, each carried by the parts below: `what-installs-a-seat-before-this-round`
and `the-suite-before-the-design` (records of what is; part 2 replaces the test the second names as
pinning the race), `a-step-that-checks-what-it-installs` (parts 6 to 9), `one-run-of-the-steps-a-clone-at-a-time`
(parts 1 to 3 and 5), `nothing-a-start-runs-waits-on-an-answer` (parts 2 and 10),
`what-every-seat-runs-and-where-this-round-stops` (part 9), `the-design-sentences-this-round-stands-beside`
(a list of sentences every part keeps) and `what-the-second-reading-changed` (parts 2, 3 and 5).

## What is not built, and what is built only as far as a part says

- Nothing here changes a dependency's version and no dependency is added.
- No test writes outside a temporary directory, and no test ends a process or a group it did not
  start itself.

## Part 1: the record and the step's file

Not yet built.

- The record gains the run count, raised by a start that binds and kept by one that keeps the
  binding, and per step the time it began; a record written before this part still reads.
- Each program of a step runs by the engine's law for a child it may have to end, in a process
  group of its own, with no limit, its output and errors written as they come into a file of the
  step's own in the tree's git directory beside the start record, made new each time the step runs.
  A process the program leaves holding the step's output is given the law's second and then ended
  with the group.
- The step that needs a repository is marked running before its clone, and the clone's lines go to
  its file.
- `homma start show` names each step's file.
- Tests: the record; the file of a step's output; the law after a step.

## Part 2: liveness and the runner, together

Not yet built.

- The running mark goes. Whether steps still have a process is read by `held` and `wait` from the
  tree's run lock, queue lock and start lock alone, each tried once and let go at once.
- The four locks: the clone's run lock under the common git directory, and the tree's run lock,
  queue lock and start lock in the tree's git directory, each the system's lock on a file.
- The process of the steps starts a session and a group of its own, its input nothing, and every
  program of a step is given `HOMMA_START_TREE`, the tree's git directory.
- A start's first write adds its source alone, before it takes the start lock; a start that binds
  begins the record afresh once it holds the start lock, with the run count raised, keeping the
  sources the starts waiting on that lock wrote meanwhile.
- A start that holds the start lock writes its steps and takes the queue lock by the bounded take
  of the record's writers; where it takes it, it hands it on unix to the process it starts, as an
  open descriptor whose number is an argument, and only then lets the start lock go.
- The process of the steps takes each next step from the record and writes an outcome only under
  the run count it took the step under; while it holds the clone's run lock, it writes the git
  directory of its tree into that lock's file, whole, in place. A file cut short reads as naming
  no tree.
- A second start's line names the tree whose steps run and its step; `held` gains its lines for a
  start's own part, a step running with its seconds, and steps waiting on another tree's.
- Tests: two starts at once, replacing
  `a_second_start_while_the_first_runs_runs_the_step_in_a_process_of_its_own_and_wait_may_return_first`
  of `start_record.rs`; the probe beside a start; a start waiting on the start lock; a start that
  binds while a step of the run before it runs; the tree half of the file of the clone's run lock;
  `held`.

## Part 3: the prompt verb in the same protocol

Not yet built.

- `homma start prompt` holds the tree's start lock while it binds or releases steps, and hands
  them on as a start does.
- Test: the probe beside a prompt.

## Part 4: a start, a prompt or a wait from inside the steps refused

Not yet built. Test: a start from inside the steps.

## Part 5: a run whose process ended

Not yet built. `held`'s and `wait`'s line for it; the next start that binds running the plan again,
a start of another source saying the run ended; the step's group, its leader's start time and the
boot in the clone's run lock's file, and the next process of any tree ending that group. Tests:
ended after each step; ended while a step's program runs on; exit 2; the group half of the file of
the clone's run lock.

## Part 6: `check`

Not yet built. Tests: the check; found as the session finds it; a second start changes nothing;
each declared thing broken in turn.

## Part 7: `within`

Not yet built. Test: `within`.

## Part 8: `limit`

Not yet built. Test: `limit`.

## Part 9: `every_seat`

Not yet built. Test: `every_seat`.

## Part 10: `[start] reach_seconds` and the reach

Not yet built. Tests: no terminal; the reach.

## Part 11: the untouched test

Not yet built. Test: the untouched test over the whole start with the new files.
