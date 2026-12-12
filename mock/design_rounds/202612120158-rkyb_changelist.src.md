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

Built. Files: `mock/crates/homma-engine/src/cmd/util/bounded.rs`,
`mock/crates/homma-engine/src/cmd/start/record.rs`, `mock/crates/homma-engine/src/cmd/start/run.rs`,
`mock/crates/homma-engine/src/cmd/start/repos.rs`, `mock/crates/homma-engine/src/cmd/start/show.rs`,
`mock/crates/homma-engine/src/cmd/start.rs`, `mock/crates/homma-engine/src/cmd/start/prompt.rs`,
`mock/crates/homma-engine/src/cmd/start/record_tests.rs`, `mock/crates/homma-engine/tests/support/steps.rs`,
`mock/crates/homma-engine/tests/start_record_run.rs`, `mock/crates/homma-engine/tests/start_step_file.rs`,
`mock/crates/homma-engine/tests/start_step_law.rs`

### ADD: the run count and the time each step began

- The record holds `run`, the run count, raised by every write that begins the record afresh, the
  bind of a start and the bind of a prompt, and kept by a start that keeps the binding. Each step
  holds `began`, the time it began as an RFC 3339 timestamp, written as it is marked running.
- A record written before either was kept reads: both are optional on read, the count none being
  zero, so the next start that binds counts from one.
- `a_start_that_binds_raises_the_run_count_and_one_that_keeps_the_binding_keeps_it`: startup,
  resume, startup give 1, 1, 2. Fails where the count is not raised at a bind or raised at every
  start.
- `each_step_holds_the_time_it_began`: each step's time lies between the moments before the start
  and after `wait`. Fails where a step is written with no time.
- `a_record_written_before_the_run_count_and_the_times_still_reads`: a record of the earlier form
  passes `held` and `show`, and a start that binds over it counts 1. Fails where the new keys are
  required.

### ADD: the engine's law for each program of a step, and the step's file

- `bounded::run_into` is the engine's law for a child it may have to end, extended rather than
  copied: the child in a group of its own, its output and errors on one pipe read on a thread of
  its own and each piece written to a file as it comes, waited on with its limit where one is
  given and with none where none is, then the law's second for the pipe, past which the group is
  ended. `bounded::run` keeps its behaviour and now shares the wait with it.
- Each program of a step runs through it with no limit, so a step is in a group of its own and a
  process it leaves holding the step's output is ended with the group a second after the step's
  program exits; one that let go of the output runs on.
- The step's file is `start-step.<id>.out` beside the start record in the tree's git directory, the
  id where it is a plain name of letters, digits, `-`, `_` and `.` and not `.` or `..`, and the first
  sixteen hex digits of the id's digest where it is not, so no id names a path outside the directory.
  It is made new each time the step begins.
- The step is marked running, with its time, before the clones it needs, and what git says of each
  clone it makes goes to the step's file. That is written once git has ended, since the clone runs
  through homma's reader of git, which returns its output whole; a repository no step names has no
  step's file and its clone's lines go nowhere but its line.
- `homma start show` prints the record as it lies and after it one comment line a step,
  `# the file of the step `<id>`: <path>`, so what it prints still reads as the record.
- `the_file_of_a_step_is_written_as_it_runs_and_readable_before_the_step_ends`,
  `the_file_of_a_step_is_made_new_at_its_next_run`,
  `show_names_the_file_of_each_step_beside_the_record_in_the_tree_s_git_directory`,
  `the_lines_of_a_clone_a_step_needs_go_to_that_step_s_file` (`start_step_file.rs`), and
  `the_file_of_every_step_lies_beside_the_record_whatever_its_id` (`record_tests.rs`).
- `a_process_a_step_leaves_holding_its_output_is_ended_with_the_step_s_group`,
  `a_process_a_step_leaves_that_lets_go_of_its_output_runs_on` (the control) and
  `each_program_of_a_step_leads_a_process_group_of_its_own` (`start_step_law.rs`, on Linux, which
  reads `/proc` for a process's state and group).
- Seams for later parts: `execute` in `run.rs` gives `bounded::run_into` no limit, where part 8
  gives it a step's `limit`; part 6 runs the check through the same `execute` into
  the same file under a line naming which program wrote what follows.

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
