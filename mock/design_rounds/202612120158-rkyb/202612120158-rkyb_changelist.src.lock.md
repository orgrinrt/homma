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
- Each sentence below is owed by a later design round and is not built here.
- A step that starts a tree of its own clone and then runs `homma start wait` there waits for ever:
  the process of the steps holds the clone's run lock, and the other tree's process of the steps
  waits on it. The test's other tree has no record, so `wait` there returns at once.
- A start refused from inside the steps of its own tree writes nothing into the record, since a
  written refusal would read the live run as refused; the design keeps every refusal of a start
  written into its record and names no exception.
- `held` says nothing of a clone a step waits on: the record holds nothing that would say it, and
  the design names no such field.
- `held` and `wait` hold while the tree's run or queue lock is held with no step owed. A start of a
  seat that reads repositories hands on a process even where it selects no step, so behind the
  clone's run lock a session that passed is held for as long as another tree's step runs. The
  design's list of reasons to hold does not name this.
- The reach runs git as a plain child and keeps the variables git names as local to a repository,
  `GIT_CONFIG_COUNT` and `GIT_CONFIG_PARAMETERS` among them; the clone goes through homma's reader
  of git, which clears them. A credential helper given through those variables reaches the reach
  and not the clone.
- The record's fields `left`, `ended_runs` and `waiting`, and the step's id in the group of the
  clone's run lock's file, are named by no sentence of the design; nor is `homma/start.toml.lock`,
  which is older than the round.
- Off unix a start hands no descriptor to the process of the steps, a case the design leaves open.
- The process of the steps ignores a `setsid` that fails, and calls it only once it runs, so a hang-up
  of the terminal between its start and that call reaches it.
- A clone's lines go to the step's file once git ends, not as git writes them.
- Each program of a step leads a group of its own, and the file of the clone's run lock is cleared
  after each program; the design says both a group of each program's own and a group of the step's
  own.
- `held` also reads the other tree's record and tries the clone's run lock.
- `limit` and `reach_seconds` are whole numbers with zero refused where they are read, not a type
  that cannot hold zero; an empty `check` means no check; and the start lock held is an optional
  lock passed by reference, where a token taken by the hand-over would hold the rule by type.
- A start that binds begins the record afresh keeping the sources of the starts that wait on the
  start lock, and those starts wait no more in the record. Where one of them binds when it takes the
  lock, it keeps none of the others' sources, though they still wait. Telling a start that still
  waits from one ended while it waited needs a mark the record does not hold.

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

Built. Files: `mock/crates/homma-engine/src/files.rs`, `mock/crates/homma-engine/src/cli.rs`,
`mock/crates/homma-engine/src/cmd/mod.rs`, `mock/crates/homma-engine/src/cmd/start.rs`,
`mock/crates/homma-engine/src/cmd/start/locks.rs`, `mock/crates/homma-engine/src/cmd/start/hand.rs`,
`mock/crates/homma-engine/src/cmd/start/record.rs`, `mock/crates/homma-engine/src/cmd/start/run.rs`,
`mock/crates/homma-engine/src/cmd/start/held.rs`, `mock/crates/homma-engine/src/cmd/start/wait.rs`,
`mock/crates/homma-engine/src/cmd/start/prompt.rs`, `mock/crates/homma-engine/src/cmd/start/tree.rs`,
`mock/crates/homma-engine/src/cmd/start/record_tests.rs`, `mock/crates/homma-engine/tests/support/mod.rs`,
`mock/crates/homma-engine/tests/support/runs.rs`, the tests named below, and the tests of
`start_record.rs` and `start_run.rs` that read the running mark.

### ADD: the four locks, each the record's lock piece

- `files::Lock`, the system's lock on a file the record's writers share, is extended at its owner
  rather than copied: `take_within`, the bounded take, answering none where the lock is still held
  at its end; `wait_for`, a take with no bound; `is_free`, a lock tried once and let go at once,
  a file that is not there free and nothing made; `file` and `into_file`, the open file the lock
  is on.
- `start/locks.rs` names the four: `homma/start-run.lock`, `homma/start-queue.lock` and
  `homma/start-start.lock` in the tree's git directory, and `homma/start-clone-run.lock` under the
  common git directory beside the binding record, named apart from the tree's run lock since the
  clone's own tree has the common directory as its git directory. `Locks::probe` tries the tree's
  three in the order a run is handed along, the start lock, the queue lock, the run lock, so a run
  handed on while the probe runs is met at the lock it was handed to.

### CHANGE: the running mark FROM the record's liveness TO gone, liveness read from the locks

- The record holds no running mark and writes none. A record written before, which holds one, reads:
  the mark is read and dropped, and a text with neither a run count nor a running mark is another
  form, as a text with no mark was.
- `held` and `wait` read the record, try the tree's three locks once each in that order, and read the
  record again. Steps owed, the three locks free and the two reads equal is a run whose process
  ended: `held` holds with a line naming the step it was at and `homma start`, and `wait` prints it
  and exits 2 at once. Any write between the two reads is a live process's, and no answer of an
  ended run is given on it. The line's wording and its tests are part 5's; it is built here since
  liveness is read from the locks here.
- `wait` blocks while the start lock is held or steps are owed and a lock says a process has them,
  so it returns only after the last step of every start that handed steps on. It blocks too while
  the tree's run lock or queue lock is held with no step owed, and `held` then holds with the line
  that the steps run: the process of the steps still has the repositories no step names to clone
  and the closing lines to write, which the running mark covered before. The design names no
  reading of that moment; this is the least that keeps `wait`'s closing lines and the clones it
  reports written before it returns.
- `a_record_is_read_back_as_written_and_a_text_of_another_form_is_not_a_record` (`record_tests.rs`)
  gains the earlier form read and a running mark of another type refused.
- The tests of `start_record.rs` and `start_run.rs` that asserted the mark set or cleared now assert
  what it stood for: `wait` exiting 2 at once after a refusal or a stop, `held` exiting 0 after a
  start that passed and 2 while a step runs, and the line of an ended run naming its step. The unit
  tests of `end_of_steps` go with it, and
  `a_prompt_accepted_releases_the_second_part_as_pending` holds what `release` does alone.

### CHANGE: the start's first write and the record begun afresh

- The payload is read before the first write where the config reads, and the first write adds the
  start's source and nothing else, with an entry `waiting`, the start's token and source; the
  start then takes the tree's start lock with no bound. A refusal at the config or the payload is
  written under the lock, as every refusal is.
- Under the start lock a start that binds begins the record afresh: the run count raised, its own
  source first and then the sources of the starts whose entries still wait, which then wait no more
  in the record. A start that keeps the binding takes its entry out. So a start killed while it
  waits leaves its source, and the next start that binds keeps it once.
- `a_start_that_binds_keeps_the_sources_of_the_starts_that_wait_and_its_own_first`
  (`record_tests.rs`), and
  `a_start_killed_while_it_waits_on_the_start_lock_leaves_its_source_and_nothing_owed`
  (`start_start_lock.rs`).

### CHANGE: the hand-over FROM a process started by every start TO the queue lock handed on

- A start holding the start lock writes its steps, then takes the queue lock by the record's wait,
  five seconds. Where it takes it, it clears close-on-exec on its descriptor, starts `homma start run
  --queue <number>` in its own group and lets its own descriptor and then the start lock go. Where
  the take ends with the lock held, it takes it once more and starts a process only where that take
  succeeds.
- `homma start run` takes no ids. It starts a session of its own by `setsid`, which fails where the
  process already leads a group, as one a person starts from a shell does, and the process goes on;
  marks the handed descriptor closed on exec again; takes the tree's run lock with no bound and only
  then lets the queue lock go; takes the clone's run lock with no bound and writes the git directory
  of its tree into that lock's file, whole and in place; then reads the record before each step and
  takes the first pending one in the plan's order. It writes an outcome, a running mark of a step
  and a stop only where the record's run count is the one it took the step under. It reads the
  binding record again where the count changed, since a bind may give another seat. Every program
  of a step is given `HOMMA_START_TREE`, the tree's git directory.
- A step that exited 2 is read from the record: every pending step after it is named and not run,
  in this process or a later one, until a start that binds begins the record afresh. A stopping
  miss of the surface stops no later start's steps.
- Off unix no descriptor is handed: the start lets the queue lock go before the process starts, and
  the process takes the tree's run lock itself. The design leaves that hand-over open.
- `two_starts_at_once_run_their_steps_one_at_a_time_and_wait_returns_after_the_last`
  (`start_two_at_once.rs`) replaces
  `a_second_start_while_the_first_runs_runs_the_step_in_a_process_of_its_own_and_wait_may_return_first`
  of `start_record.rs`, which is removed: its name and comment pinned a second start running its
  steps in a process of its own beside the first's, which this part makes impossible. The new test
  runs the matrix of a second start that binds and one that keeps the binding, from the same tree
  and from a linked worktree, over a step that waits between its marks and a step that, run beside
  it, would end it and cross the marks. Only a timed wait shows that nothing runs beside the first
  step, so the test waits three seconds for a second begin before it lets the first step end, and
  says so.
- `three_starts_at_once_hold_at_most_one_process_of_a_tree_s_steps_running_and_one_waiting`
  (`start_two_at_once.rs`, on Linux, which counts the processes of the steps off `/proc`).
- `a_step_taken_under_the_run_before_a_bind_leaves_no_outcome_in_the_new_record`
  (`start_bound_mid_step.rs`).
- `held_and_wait_in_a_loop_beside_starts_never_read_a_live_run_as_ended` and
  `held_reads_a_start_s_own_part_as_held_and_wait_waits_for_it` (`start_probe.rs`). The loop is
  bounded by its count of starts, since only probes made over and over meet the moments a start
  hands its steps on; the own part is held deterministically by a `[start] host_version` program
  that waits for a file. The loop fails where the process of the steps lets the tree's run lock go
  before its last step. It did not fail in twelve starts where a start lets the start lock go just
  before it takes the queue lock, nor where `held` reads the record once, before the locks: each
  opens a window of a few hundred microseconds a probe seldom meets, so neither is held by a test.
  `each_of_the_tree_s_three_locks_alone_keeps_owed_steps_from_reading_as_ended`
  (`start_held_lines.rs`) holds deterministically that each lock alone keeps owed steps live.

### ADD: the clone's run lock's file, its tree half, and the lines that read it

- The file holds `tree`, the git directory of the holder's tree, written whole in place by the
  holder, the lock being on that file. A reader that cannot read it takes it as naming no tree.
- A start that handed its steps on, where the clone's run lock is held and its file names a tree,
  returns with the line that its steps run once the steps that run on this clone end, naming that
  tree and the step that runs there with the time it began, from that tree's record, and `homma
  start wait`. Where the file names the start's own tree, the step is the one that ran as the start
  began, read from the record before a bind begins it afresh. Elsewhere it says the steps run.
- `held` gains its lines: a start's own part runs, where the start lock is held; the step that runs,
  named with its seconds so far; and steps waiting on another tree's, named by that tree's git
  directory and the step that runs there, where the tree's steps are owed, none runs here and the
  clone's run lock's file names another tree.
- `the_holder_writes_its_tree_whole_into_the_file_in_place`, which reads the file naming the tree
  and finds the lock held on the file at that path while the step runs, and
  `a_file_cut_short_names_no_tree_and_a_start_in_another_tree_names_the_holder_s`
  (`start_clone_run_file.rs`, on unix).
- `held_names_a_start_s_own_part_while_the_start_lock_is_held`,
  `held_names_the_step_that_runs_with_its_seconds_so_far`,
  `held_in_a_tree_whose_steps_wait_names_the_tree_and_the_step_that_run` and
  `held_takes_no_lock_and_each_lock_a_test_holds_stays_held_across_it` (`start_held_lines.rs`).

### Not built in this part

- `held`'s line for a step that waits on the clone of a repository: the design names it among
  `held`'s lines and its test, but the record holds nothing that says a step waits on a clone, and
  `held` reads nothing else. The step is marked running before its clone, so `held` names it as the
  step that runs. Which field of the record would say so is not designed.
- Seams for later parts: `locks::Holder` gains the step's group, its leader's start time and the boot
  in part 5, and the process of the steps writes it again as each step begins and ends; the line of
  an ended run built here is the one part 5 tests.

## Part 3: the prompt verb in the same protocol

Built. Files: `mock/crates/homma-engine/src/cmd/start/prompt.rs`,
`mock/crates/homma-engine/tests/start_prompt_probe.rs`, `mock/crates/homma-engine/tests/start_prompt_lock.rs`,
`mock/crates/homma-engine/tests/start_start_lock.rs`, `mock/crates/homma-engine/tests/support/start.rs`.

### CHANGE: the prompt verb FROM writing its steps with no lock TO holding the start lock

- `homma start prompt` reads its input to its end first, then takes the tree's start lock with no
  bound, before it reads the record, and holds it while it binds, runs part 3 again or releases the
  steps that waited on a prompt, until it has handed them on by the hand-over a start uses; a prompt
  that hands nothing on lets it go as it exits. So a prompt made while a start's own part runs reads the record
  that start leaves, and no moment of a prompt shows its steps owed with the tree's locks free.
- The lock is taken before the prompt reads the record, so what it binds or releases is decided on
  the record as it stands under the lock; a prompt refused for a field, or one after a prompt was
  accepted, holds it for as long as it takes to read the record. A prompt whose input is still being
  written holds no lock.
- A prompt that binds an unbound session begins the record afresh with the run count raised, keeping
  every source the record holds and the entries of the starts that still wait on the start lock, so
  a start that binds after it keeps their sources as it keeps those of any start that waits. It does
  not go through `Record::afresh`, which puts a start's own source first and drops the sources of the
  starts before it: a prompt has no source of its own, and
  `the_bind_of_a_prompt_waits_for_the_lock_of_the_record_and_keeps_the_sources_it_holds`
  (`start_record.rs`) holds that its bind keeps every source it finds.
- `a_prompt_waiting_on_its_input_holds_no_start_of_the_tree` (`start_prompt_lock.rs`): a start made
  while a prompt's input stays open ends. Fails where the prompt takes the lock before it reads its
  input. `starts_that_wait_while_a_prompt_binds_keep_their_sources_through_a_start_that_binds_after_it`
  (`start_start_lock.rs`): two starts wait on the start lock while a prompt binds, and a start that
  binds after the prompt keeps both their sources after its own. Fails where the prompt's bind
  drops the entries of the starts that wait.
- In part 2 the prompt already released its steps and handed them on through `hand::on`; it took no
  start lock there.
- `a_prompt_that_binds_is_read_as_a_start_s_own_part_until_it_has_handed_its_steps_on`: a prompt
  binding an unbound session held inside its part 3 by a `[start] host_version` program that waits
  for a file, `held` reading it as a start's own part. Fails where the prompt takes no start lock:
  `held` passes the record the bind began afresh.
- `held_and_wait_in_a_loop_beside_prompts_that_release_steps_never_read_a_live_run_as_ended`, bounded
  by six rounds of a start and a prompt that releases its second part. Fails where the prompt
  releases its steps and hands nothing on.

## Part 4: a start, a prompt or a wait from inside the steps refused

Built. Files: `mock/crates/homma-engine/src/cmd/start/inside.rs`,
`mock/crates/homma-engine/src/cmd/start.rs`, `mock/crates/homma-engine/src/cmd/start/prompt.rs`,
`mock/crates/homma-engine/src/cmd/start/wait.rs`, `mock/crates/homma-engine/src/cmd/start/run.rs`,
`mock/crates/homma-engine/tests/start_from_inside.rs`.

### ADD: the three verbs refused inside the steps of their own tree

- `start/inside.rs` names `HOMMA_START_TREE`, which part 2 gives every program of a step, and the
  refusal: where the variable names the git directory of the tree the verb judges, each resolved
  where it can be, `homma start`, `homma start prompt` and `homma start wait` print that a step may
  not start, prompt or wait on a start of its own tree and exit 1. An unset or empty variable, or one
  naming another tree, refuses nothing.
- Each verb asks it once it has judged the tree and before anything else: a start before its first
  write of the record, a prompt before it takes the start lock, a wait before it reads the record.
  So the refusal writes nothing into the record: it is none of the refusals at the config, the
  payload or the bind that the record keeps, and a refusal written there would read the run that
  goes on as refused.
- `held`, `show`, `plan` and `field` ask nothing of it.
- `a_step_may_not_start_prompt_or_wait_on_its_own_tree_and_may_in_another`
  (`start_from_inside.rs`): a step runs the three verbs in its own tree, each refused with exit 1
  and the line, `held` and `show` answering, and the step after it running; then `wait`, a start
  that keeps the binding and a prompt in a linked worktree, none refused. Each verb is bounded by
  twenty seconds and the step does its verbs at its first run alone, so the test ends where the
  refusal is gone. Fails with the refusal gone: the step's own `start` binds under it and exits 0.

## Part 5: a run whose process ended

Built. Files: `mock/crates/homma-engine/src/cmd/util/bounded.rs`,
`mock/crates/homma-engine/src/cmd/util/bounded/group.rs`, `mock/crates/homma-engine/src/cmd/start.rs`,
`mock/crates/homma-engine/src/cmd/start/ended.rs`, `mock/crates/homma-engine/src/cmd/start/locks.rs`,
`mock/crates/homma-engine/src/cmd/start/record.rs`, `mock/crates/homma-engine/src/cmd/start/run.rs`,
`mock/crates/homma-engine/tests/support/mod.rs`, `mock/crates/homma-engine/tests/support/ended.rs`,
`mock/crates/homma-engine/tests/start_ended.rs`, `mock/crates/homma-engine/tests/start_ended_group.rs`,
`mock/crates/homma-engine/tests/start_clone_run_group.rs`.

### ADD: the group of the step that runs, in the clone's run lock's file

- `bounded::group` holds what the system says of a group the law runs a child in: the start time of
  a process, field 22 of `/proc/<pid>/stat`, and the boot id, `/proc/sys/kernel/random/boot_id`, each
  on Linux and none elsewhere, and the one kill the law sends to a group, which `bounded` now sends
  through it too. A process that ended and is not yet reaped still holds its number and its start
  time, so it is read as its group's leader.
- `bounded::run_into` gives the number of the child's group to a `began` it is handed, once the
  child runs and before it is waited on.
- `locks::Holder` gains `group`, a `Group` of the step's id, the group's number, its leader's start
  time and the boot, the last two none where the system reports none. The step's id is in it since
  the line of a group left names the step, and the record of the tree it ran in may have been begun
  afresh since.
- The process of the steps writes the file with the group as each program of a step begins, through
  `ended::Marked`, and again with no group as it ends, whole or failed, so the file names a group
  only while a step runs or after a process of the steps was ended while one ran.
- `Holder::write` writes the text over the start of the file and then cuts the file to its length,
  where it cut the file first: a writer ended in the middle leaves a file that does not read or the
  one before, never an empty one. `Holder::named` tells three readings: no file, or an empty one,
  which only a writer that made the file and ended before its first write leaves, names nothing; a
  file that does not read, or names a group numbered 1 or below, which no program of a step leads,
  is `Unread`; and what a file names.
- `while_a_step_runs_the_file_names_its_group_and_once_it_ends_none` and
  `a_file_cut_short_names_no_group_and_the_process_says_so` (`start_clone_run_group.rs`, on Linux):
  the group's number, start time and boot as the step and the system give them, no group after a
  step that failed, and the line of a file cut short in the record. Fail where the file is written
  with the tree alone, where a group is not cleared as a step ends, and where a process of the steps
  does not read the file.

### ADD: the group a run that ended left, ended or left by the next process of any tree

- `ended::taken_over`: the process of the steps of any tree, once it holds the clone's run lock and
  before it writes the file or runs a step, reads it. Where it names a group, it is ended by the kill
  sent to the group only where the system's boot id, where it reports one, is the one the file holds,
  the file holds a start time, and the process of the group's number has that start time. Anywhere
  else it is left: recorded under another boot, recorded where the system reports no start time, no
  process of its number, or a process of its number with another start time. Either way one line
  naming the tree and the step the file names, and the group, is added to `ended_runs` of the record
  of the tree whose process read the file, which `homma start show` prints with the record. A file
  that does not read adds its line too.
- `the_first_process_after_a_start_that_binds_ends_the_group_its_run_left`,
  `a_process_of_another_tree_ends_the_group_and_says_so_in_its_own_record`,
  `a_group_whose_leader_is_gone_is_left_running_and_said`,
  `a_group_whose_leader_s_start_time_differs_is_left_running_and_said` and
  `a_group_recorded_under_another_boot_is_left_running_and_said` (`start_ended_group.rs`, on Linux).
  The test process makes itself the reaper of what its runs leave, so the process of the steps and a
  program it ran are its children: it kills the process of the steps alone, and sees the program
  ended by the kill, or, for a group left, the group still answering. The leader that is gone ended
  of itself and was reaped by the test, its group kept by a program it started; the start time and
  the boot are changed in the file. Fail where the process of the steps does not read the file, and
  where it ends a group by its number with the boot, the start time or the leader not compared.
  Every group a test signals is one its fixture's step named, and a group leaves the test's guard
  as its leader is reaped.

### ADD: a start that keeps the binding over a run that ended

- `held`'s and `wait`'s line for steps owed with the tree's three locks free is part 2's, and holds
  as built: `held` holds naming the step the run was at and `homma start`, and `wait` prints it and
  exits 2 at once.
- A start that keeps the binding, holding the start lock, finds no process of the tree's steps where
  the queue lock and the run lock are free. Steps the record owes then were left by a run that ended:
  each is marked `left` in the record, and the start's one line says that the run ended before them
  at the step it was at and that `homma start` runs them again, before the line its steps run with
  where it hands any on. The process of the steps takes no step marked `left` (`Record::takes`,
  `Record::next_to_run`), so a later start's steps run and the left ones stay owed, and `held` and
  `wait` read them as a run that ended once its process is gone. A start that binds begins the
  record afresh and so runs the plan again; a step a later start selects is written pending again
  and is no longer left.
- A stop by a step's exit 2 was kept across a start that keeps the binding and cleared by a start
  that binds in part 2; this part tests it.
- `a_run_ended_after_each_step_holds_waits_at_once_and_runs_again_at_a_start_that_binds` and
  `a_stop_stays_across_a_start_that_keeps_the_binding_and_one_that_binds_runs_the_plan_again`
  (`start_ended.rs`, on Linux). Fail where a start that keeps the binding leaves the owed steps to its
  process, which runs the steps after the one the run ended at, and where a start that binds keeps
  the stop.

### Not built in this part

- A step whose check finds its thing there makes no run at the start that binds after an ended run:
  the check is part 6, so each step runs again, as the test says.
- What a prompt that releases steps does over steps a run that ended left: the design says it of a
  start of another source and of a start that binds. A prompt that re-runs part 3 for a start refused
  at the surface writes its steps as that start would, and so marks them; one that releases the
  second part hands on its steps as before, and a process of the steps then runs the pending steps
  the ended run left, never the one that ran.
- Seams moved: `execute` in `run.rs` takes the `Marked` file and the step's id beside the root, so
  part 6's check runs through it as before and is named in the file the same way; `bounded::run_into`
  gains `began` after its limit, the place part 8 gives a step's `limit`, which is unchanged.

## Part 6: `check`

Built. Files: `mock/crates/homma-org/data/kinds.toml`, `mock/crates/homma-org/src/seats/rows.rs`,
`mock/crates/homma-org/src/seats/load.rs`, `mock/crates/homma-org/src/seats/steps.rs`,
`mock/crates/homma-engine/src/cmd/seat/record.rs`, `mock/crates/homma-engine/src/cmd/start.rs`,
`mock/crates/homma-engine/src/cmd/start/programs.rs`, `mock/crates/homma-engine/src/cmd/start/run.rs`,
`mock/crates/homma-engine/src/cmd/start/record.rs`, `mock/crates/homma-engine/tests/start_check.rs`,
`mock/crates/homma-engine/tests/start_ended.rs`, `mock/crates/homma-org/tests/seats/start_kinds.rs`

### ADD: the field `check` of a step, in homma's layer

- `start_step` gains `check`, a list of text, optional, read into `StepRow`, carried by the plan
  (`PlannedStep`) into the binding record, where the engine's `RecordedStep` reads it with a default
  so a binding record written before the field still reads. A `check` written as an empty list is
  refused naming the step, as an empty `run` is: the design says a non-empty list.
- `a_step_s_check_is_read_as_a_program_and_an_empty_one_is_refused` (`start_kinds.rs`); the test of
  the field list there gains `check` and the count of a step's fields becomes seven.

### ADD: the programs of a step, and what the record keeps of the check

- `start/programs.rs` holds the programs of a step: `execute`, which was in `run.rs`, runs one
  program by the engine's law into the step's file, and `make` runs the check, the run and the check
  after the run. A step with a check runs the check first: exit 0 passes the step recorded current
  and the run is not made; any other exit, or a first item not found, makes the run, and on the run's
  exit 0 the check runs again, passing the step on exit 0 and failing it otherwise with the check's
  lines and one line that the check of the step did not pass after the run. A run that fails or stops
  is read as before and the check is not run again. A check's exit 2 stops nothing: only a run's does.
- Each program of a step is found and run as `run` is, from the root, on the session's path, with
  the session's environment and `HOMMA_START_TREE`. The step's file gains a header line before each
  program of a step that has a check, `# the check of the step`, `# the run of the step` and `# the
  check of the step after its run`, each naming the step; a step with no check has no header and its
  file is as before.
- The record's step gains `current`, written only where true, and `check_seconds`, the seconds of
  the check's runs together, written only where a check ran. Both are optional on read.
- `a_step_whose_check_passes_is_recorded_current_and_its_run_is_not_made`,
  `a_step_whose_check_fails_runs_and_checks_again_and_passes_where_the_check_then_passes`,
  `a_step_whose_check_still_fails_after_its_run_fails_with_the_checks_last_lines_and_a_line_saying_so`,
  `a_check_whose_first_item_is_not_found_is_a_check_that_fails`,
  `a_run_that_fails_or_stops_is_read_as_before_and_the_check_is_not_run_again`,
  `a_step_with_no_check_runs_as_before_at_every_start_that_selects_it` and
  `the_file_of_a_step_holds_the_check_the_run_and_the_check_after_it_each_under_a_line`
  (`start_check.rs`). Each fails where a step passes on its run's exit alone, runs whatever its check
  says, or reads a check that cannot start as a pass; the second counts the check's two runs, so it
  fails where the check after the run is not made.
- `a_check_that_exits_two_stops_nothing_and_the_run_is_made` (`start_check.rs`): a check that exits 2
  before and after the run makes the run, fails the step and lets the next step run. It fails where a
  check's exit 2 is read as the step's stop.
- Found as the session finds it: `of_two_programs_of_one_name_on_the_path_the_check_runs_the_first`
  and `a_check_with_a_relative_path_runs_from_the_root_and_an_absolute_one_as_it_is`
  (`start_check.rs`). The relative path from `within` is part 7's.
- `a_second_start_makes_no_run_and_the_record_names_each_step_current`,
  `each_thing_a_step_installs_taken_away_alone_is_installed_again_by_that_step_alone` and
  `each_thing_a_step_cannot_install_fails_that_step_by_its_id_and_the_rest_run` (`start_check.rs`):
  over three steps each with a check, the second start makes no run; each thing taken away alone is
  installed again by its step alone and the others stay current; each made unable to be had fails
  that step by its id, `held` naming it, and the rest run.
- The sentence part 5 left waiting: `after_an_ended_run_a_step_whose_check_finds_its_thing_there_makes_no_run`
  (`start_ended.rs`, on Linux). A start that binds after a run ended at the second of three steps
  runs the third alone, the first two current. Nothing of the start that binds changed: the check
  alone makes it true.
- Seams for later parts: `execute` in `programs.rs` takes the root the program runs from and gives
  `bounded::run_into` no limit, where part 7 gives it the clone of a step's `within` and part 8 a
  step's `limit`; `make` is the one place that runs the three programs, so each of those parts
  changes it and nothing else.

## Part 7: `within`

Built. Files: `mock/crates/homma-org/data/kinds.toml`, `mock/crates/homma-org/src/seats/rows.rs`,
`mock/crates/homma-org/src/seats/load.rs`, `mock/crates/homma-org/src/seats/steps.rs`,
`mock/crates/homma-engine/src/cmd/seat/record.rs`, `mock/crates/homma-engine/src/cmd/start/run.rs`,
`mock/crates/homma-engine/src/cmd/start/repos.rs`, `mock/crates/homma-engine/tests/start_within.rs`,
`mock/crates/homma-org/tests/seats/start_kinds.rs`, `mock/crates/homma-org/tests/seats/start_check.rs`

### ADD: the field `within` of a step, and the clone it runs from

- `start_step` gains `within`, one `repository`, optional, read into `StepRow` and carried by the plan
  into the binding record, where the engine reads it with a default. `StepRow::clones` and
  `RecordedStep::clones` are the repositories a step needs cloned before it runs, those its
  `repositories` names and its `within` once: the plan's prompt wait, the check that a seat reads or
  pushes to what a step needs, the clones made before a step and the repositories no step names all
  read it, so the clone of a `within` counts as one the step names.
- A step with a `within` runs its check and its run from that repository's clone, found as the
  design says: a bare name on the path, an absolute path as it is, any other from that directory.
  `Needs::directory` gives the clone's place from the binding record's row; `programs::make` is
  handed it as the directory to run from. A step whose clone cannot be had is named and not run,
  as a step whose `repositories` cannot be had is.
- A `within` naming a row no repository answers is refused by the registry's own check, naming the
  step and the field. A `within` the seat neither reads nor pushes to is refused by the check, a
  step that names the repository in both fields once.
- `a_step_within_a_repository_runs_and_checks_from_its_clone_which_is_cloned_first`,
  `a_relative_path_of_a_step_within_a_repository_is_found_from_its_clone` and
  `a_step_whose_within_cannot_be_cloned_is_not_run` (`start_within.rs`): the first two fail where a
  step runs from the root, the third where it runs with no clone, its program writing into a
  temporary directory of the test's own by its whole path. In `homma-org`:
  `a_step_within_a_repository_the_seat_neither_reads_nor_pushes_to_is_refused` (`start_check.rs`),
  which fails where the check reads `repositories` alone, and
  `a_step_s_within_is_read_as_the_repository_it_runs_from` (`start_kinds.rs`); the field list there
  gains `within` and the count of a step's fields becomes eight.

## Part 8: `limit`

Built. Files: `mock/crates/homma-org/data/kinds.toml`, `mock/crates/homma-org/src/seats/rows.rs`,
`mock/crates/homma-org/src/seats/load.rs`, `mock/crates/homma-org/src/seats/steps.rs`,
`mock/crates/homma-engine/src/cmd/seat/record.rs`, `mock/crates/homma-engine/src/cmd/util/bounded.rs`,
`mock/crates/homma-engine/src/cmd/start/programs.rs`, `mock/crates/homma-engine/tests/start_limit.rs`,
`mock/crates/homma-engine/tests/support/left.rs`, `mock/crates/homma-engine/tests/support/mod.rs`,
`mock/crates/homma-engine/tests/start_step_law.rs`, `mock/crates/homma-org/tests/seats/start_kinds.rs`,
`mock/crates/homma-org/tests/seats/start_check.rs`, `mock/crates/homma-engine/tests/start_left_guard.rs`,
`mock/crates/homma-engine/tests/support/ended.rs`, `mock/crates/homma-engine/tests/start_ended_group.rs`

### ADD: the field `limit` of a step, and the engine's law given it for each program

- `start_step` gains `limit`, an integer, optional: the seconds each program of the step may run.
  It is read into `StepRow` as written, the check refuses one that is not above zero naming the
  step and the field, and the plan carries it as a number of seconds into the binding record, where
  the engine reads it with a default. A `limit` that is no integer, a text or a fraction, is
  refused by the registry as a field of the wrong type, naming the step and the field.
- `programs::make` gives the step's `limit`, whole, to each of the step's programs, its check, its
  run and its check after the run, through the `limit` that `bounded::run_into` already took and
  part 1 passed none; the law is the engine's, as the design says, and nothing of it is copied.
  Past the limit the group is ended with every process it started and the program's lines are what
  it wrote and one line naming the step and the limit, which the step's file holds too. A check
  ended that way fails the step with that, and the run is not made: a check cut by the law is no
  exit of its own, which would have made the run. A run ended that way is a run that failed.
- `bounded::run_into` returns, where the child was ended, the cause and what the child had written
  to its pipe (`bounded::Cut`), so that a step's kept lines are what its program wrote. `bounded::run`
  is as it was.
- `a_run_past_its_limit_is_ended_with_every_program_it_started_and_the_step_fails_naming_it`,
  `a_check_past_its_limit_is_ended_with_every_program_it_started_and_the_step_fails_naming_it` and
  `a_step_under_its_limit_passes_and_the_limit_is_given_whole_to_each_program` (`start_limit.rs`, on
  Linux). A program that is given no limit waits its five minutes and fails the bound the first two
  hold; one ended without its group leaves the two processes it started alive; a limit shared by
  the programs of a step ends the third, whose check, run and second check take two seconds each
  under a limit of three. In `homma-org`: `a_limit_that_is_no_whole_number_above_zero_is_refused`
  (`start_check.rs`) over zero, a negative number, a text and a fraction, with the control that one
  and 3600 pass, and `a_step_s_limit_is_read_as_the_seconds_each_of_its_programs_may_run`
  (`start_kinds.rs`); the field list there gains `limit` and a step's fields count nine.
- The helpers that read what a step leaves running, `alive`, `written` and the guard that ends what
  a failed test's step left, moved from `start_step_law.rs` into `tests/support/left.rs`, which both
  files and `start_reach.rs` use. A program of a step writes each number it leaves with the start
  time of its process (`noted`); `alive` reads the pair, and the guard opens the process of each
  number by a descriptor of its own, compares its start time with the one written and signals it
  through that descriptor, so a number whose process ended and which the system gave to another is
  signalled nothing. `the_guard_gives_nothing_to_a_number_that_is_no_longer_the_process_written`
  (`start_left_guard.rs`, on Linux) records what the guard would signal over a process of the test's
  own written with the start time of one that ended, and signals nothing; it fails where the start
  time is not compared. The guard of the ended groups in `tests/support/ended.rs` lets a group go
  the moment its leader is waited on, before how it ended is asserted.

## Part 9: `every_seat`

Built. Files: `mock/crates/homma-org/data/kinds.toml`, `mock/crates/homma-org/src/seats/rows.rs`,
`mock/crates/homma-org/src/seats/load.rs`, `mock/crates/homma-org/src/seats/steps.rs`,
`mock/crates/homma-org/tests/seats/start_check.rs`, `mock/crates/homma-org/tests/seats/start_kinds.rs`,
`mock/crates/homma-engine/tests/seat_check.rs`, `mock/crates/homma-engine/tests/start_every_seat.rs`

### ADD: the flag `every_seat` of a step, and the seat that lacks the step it marks

- `start_step` gains `every_seat`, a flag, optional, read into `StepRow` and not carried by the plan:
  a flag on the row names no other row, and a seat that runs the step has it in its plan already.
- The check of a seat, which is also the check of a role naming classes as the seat it forms, refuses
  a seat whose composed steps lack a step marked `every_seat`, one line naming the seat or role and
  the step. With no step marked, nothing is required. `homma seat check` prints that line and exits
  1, through the check it already runs, and a start's bind refuses the seat through the same check;
  no other code of the engine reads the flag.
- `a_seat_whose_plan_lacks_a_step_marked_every_seat_is_refused_naming_the_seat_and_the_step` (over a
  seat, the same seat with a second class that gives the step, and a role naming classes) and
  `with_no_step_marked_every_seat_nothing_is_required` (`start_check.rs`, `homma-org`),
  `a_step_marked_every_seat_is_read_as_one_every_seat_runs` (`start_kinds.rs`; the field list there
  gains `every_seat` and a step's fields count ten) and
  `check_refuses_a_seat_whose_plan_lacks_a_step_marked_every_seat_naming_both` (`seat_check.rs`, over
  the binary). Each fails where the check does not hold a seat, or a role's classes, to the flag.
- A start that binds refuses such a seat at the bind: the bind composes the seat through the same
  check of it (`seats::check`, from `cmd/seat/compose.rs`), which holds the seat to the flag, so the
  seat is not bound and no step runs. The engine reads the flag nowhere else.
  `a_start_that_binds_a_seat_lacking_a_step_marked_every_seat_is_refused_naming_both`
  (`start_every_seat.rs`) starts a seat lacking the marked step, refused with a line naming the seat
  and the step and nothing run, with the exit 1 the refusal at the bind gives, and the same seat
  given the step, which binds and runs both. It fails where the check does not hold the seat to the
  flag, and where the refusal exits otherwise.

## Part 10: `[start] reach_seconds` and the reach

Built. Files: `mock/crates/homma-api/src/config/start.rs`, `mock/crates/homma-api/tests/start_table.rs`,
`mock/crates/homma-core/tests/start_table.rs`, `mock/crates/homma-engine/src/cmd/start.rs`,
`mock/crates/homma-engine/src/cmd/start/reach.rs`, `mock/crates/homma-engine/src/cmd/start/repos.rs`,
`mock/crates/homma-engine/tests/start_reach.rs`, `mock/crates/homma-engine/tests/start_no_terminal.rs`,
`mock/crates/homma-engine/tests/support/http.rs`, `mock/crates/homma-engine/tests/support/terminal.rs`,
`mock/crates/homma-engine/tests/support/mod.rs`

### ADD: the key `[start] reach_seconds`

- `StartConfig` gains `reach_seconds`, a whole number of seconds read as the table's other keys are,
  none where it is not written, and a value of zero refused where the table is read, in one line
  naming the key. A key of the wrong type is refused as the others are. None means sixty, which
  `reach::limit` says and no other place does.
- `a_reach_of_zero_seconds_is_refused_naming_the_key` (`homma-api`, `start_table.rs`), with the
  every-key and no-key tests gaining the key, and
  `a_reach_of_zero_seconds_refuses_the_manifest_naming_the_key_and_one_above_zero_reads`
  (`homma-core`, `start_table.rs`) over the manifest.

### ADD: the reach before a clone

- `start/reach.rs` asks the remote for its references, `git ls-remote --quiet -- <remote>` from the
  root with `GIT_TERMINAL_PROMPT` as `0`, in a process group of its own through the engine's law
  for a child (`bounded::spawn` and `bounded::run`), under `reach::limit`. A remote that answers
  within it, with any exit, is followed by the clone as before; one that does not has the ask ended
  with its group, nothing written to the clone's directory, and the repository's line says the
  remote did not answer within the limit, that a credential helper or an ask program may be waiting,
  and that `[start] reach_seconds` sets how long a start waits. The same line is in the step's file.
  `Needs::attempt` makes the ask before it clones; the clone keeps passing `GIT_TERMINAL_PROMPT` as
  `0` and nothing else of git's configuration.
- homma's reader of git clears the variables git names as local to a repository before it starts git;
  the reach does not, since the reader's list is private to `homma-core` and the design says the
  reach runs through the engine's runner of a child and gives the reader no sentence. An `ls-remote`
  of a remote address reads none of those variables, which is unobserved for a remote that is a path.
- `a_remote_that_does_not_answer_within_the_reach_fails_its_repository_naming_the_key` (a command
  the fixture gives git as its ssh, which never answers), `a_credential_helper_that_never_answers_is_a_remote_that_does_not_answer`
  (a server on the loopback address that asks for a credential, and a helper that never answers) and
  `a_clone_of_a_remote_that_asks_for_a_credential_fails_at_once_with_gits_line` (`start_reach.rs`,
  on Linux), and the unit test `the_reach_waits_sixty_seconds_where_the_key_is_unset_and_what_it_says_otherwise`
  (`reach.rs`). A reach with no limit waits the five minutes the stand-ins do and fails the bound the
  first two hold; an ask ended without its group leaves their processes alive; the third fails where
  the clone does not pass `GIT_TERMINAL_PROMPT` as `0`, which the test takes out of the environment
  since the machine may set it.
- `an_ask_program_in_git_s_configuration_that_answers_is_run_and_the_clone_passes` (`start_reach.rs`,
  on Linux): a server on the loopback address asks for a credential where a request carries none
  and serves a bare repository through git's own `http-backend` where it carries one, and the
  fixture's git configuration alone names an ask program that answers. The step that needs the
  repository runs, the clone is there, and the ask program was asked. A clone that turns the ask
  program off fails it. Where the machine's git has no `http-backend` the test fails, in one line
  naming what is missing, so a machine that cannot run it never shows it passed.

### ADD: no terminal

- Nothing of the engine changed: the process of the steps already starts a session of its own, from
  part 2. `a_step_whose_program_reads_the_terminal_fails_at_once_and_the_run_goes_on`
  (`start_no_terminal.rs`, on Linux) runs a start as the session leader of a pseudo-terminal that is
  its controlling terminal (`begin_controlled`, which keeps the session's leader until the steps
  have ended, since a leader that ends takes its terminal's hangup to the group the steps' process
  starts in), a step whose program opens the terminal and a step that does not: the first fails at
  once with no line naming its limit, and the second runs. It fails where the process of the steps
  does not start its session, the program then stopped at its read until its limit.

## Part 11: the untouched test

Built. Files: `mock/crates/homma-engine/tests/start_untouched.rs`.

### ADD: the files a start makes in the git directory, pinned

- `a_start_makes_in_the_git_directory_the_records_the_locks_and_the_steps_files_and_no_other`: over a
  fixture of two steps, the set of files under the git directory after a start and its wait, less
  the set before, is these and no other: the binding record, the start record, the generation
  record, the three locks of the tree, the clone's run lock, the file of each step's output and the
  lock of the record's writers; the status of the tree is empty after it. It was written with the
  new files alone in its list and failed naming the two older ones it also found, `homma/generated.toml`
  and `homma/start.toml.lock`; the list holds them now.
- The locked text names the generation record among what a start writes in the git directory and
  names the lock of the record's writers nowhere. That file is older than this round and the test
  allows it, saying so; whether the section on what a start leaves untouched should name it is the
  design's to say, and nothing here edits it.
- Not pinned: the file of the misses handed on, which only a miss writes, and a clone's output
  files of a repository no step names, which has none.
