# source changelist

Descends from the locked doc changelist of this round, which names its six topics and adds `## A start`
to the root design, with the start's kinds in `homma-org` and the verb in `homma-engine`. The source is
built in the eight parts that changelist gives, each landing green alone, each change below a test
committed failing first and the code after it. An entry of a later part says so and is not built before
its part. Where a sentence below names a test, the test fails when the sentence is broken.

The topics of the round, each carried by the parts below: `what-a-start-does-before-this-round` (a record
of the start this round replaces, changing no source), `the-design-sentences-this-round-may-not-break`
(the sentences Part 1 and Part 2 keep: the keys `homma local set` writes and the order of the kinds'
steps), `a-start-is-steps-declared-as-rows` (Parts 2, 3 and 4), `where-a-role-comes-from-at-a-start`
(Parts 5 and 6), `the-repositories-a-seat-needs` (Parts 2 and 7) and `the-floor-under-a-start` (the edge
of the start, held by Part 8 and writing no source).

Five sentences fill silences of the locked text, each with a test in the part named:

- Part 1: a `[start] binds` word that a set `[start] sources` does not list is refused where the table is
  read, with one line naming the word. The table is read with the whole manifest, so the refusal
  reaches every verb that loads the manifest, `status`, `seat` and `held` among them, and not the start
  alone; `held` holds the calls on it. No locked line places the refusal there, and the design puts a
  misspelt `when` word in the check: where the refusal belongs is left to the design.
- Parts 2 and 7: in the rule of the two parts, a step clones where its `repositories` is not empty,
  whether a clone stands or not; in a seat whose classes give a prompt field, the repositories no step
  names are cloned after the second part.
- Part 3: the first write of a start is a running mark added to the record as it stands; a start whose
  source binds begins the record afresh once the config and the payload are read, whether or not it
  finds a role; a start refused at the config or at the payload exits 1, as a refused bind does.
- Part 4: a step's `after` is met by that step's pass held in the record of the binding; where the
  record holds no pass of it, the step is named and not run, as a step waiting on a failed one.
- Part 5: a prompt that names a role has its seat composed and its fields checked first; the key is
  written and the session bound only where every field is there.

## Part 1: the `[start]` table and `homma local set session.role`

## CHANGE: the manifest FROM no `[start]` table TO a `[start]` table read with its other tables
File: `mock/crates/homma-api/src/config/start.rs` (new), `mock/crates/homma-api/src/config/mod.rs`,
`mock/crates/homma-api/src/lib.rs`, `mock/crates/homma-api/tests/start_table.rs` (new),
`mock/crates/homma-core/src/config.rs`, `mock/crates/homma-core/tests/start_table.rs` (new)
- `StartConfig` is the table, `deny_unknown_fields`, every key optional with no default value:
  `source_field`, `prompt_field` and `role_field` (text), `sources` and `binds` (lists of text),
  `host_version` and `file` (a program and its arguments, a list of text, never a line for a shell),
  `ask_seconds` and `kept_lines` (numbers), and `attach` (text). A key unset reads as none, which is
  how each later part tells its key is unset.
- `Config` gains `start: StartConfig`, so the table is read where `[session]` and `[surface]` are, the
  probe of keys the manifest reads includes its keys, and a key it does not know is refused naming it.
- A `binds` word that a set `sources` does not list is refused at the read with one line naming the
  word and no line break; with `sources` unset no `binds` word is refused.
- `a_start_table_reads_every_key_the_design_names` (api): all ten keys read to their values.
- `a_start_table_with_no_key_set_holds_none_of_them` (api): each key unset reads as none, and the
  table equals the default of the type.
- `a_start_table_refuses_a_key_it_does_not_know_naming_it` (api), with `rows` and a near miss among
  the keys.
- `a_binds_word_the_sources_do_not_list_is_refused_naming_the_word` (api), and
  `a_binds_word_is_read_where_sources_lists_it_and_where_sources_is_unset` as its controls;
  `a_start_key_of_the_wrong_type_is_refused` (api).
- `a_start_table_is_read_with_the_manifests_other_tables` (core): `Config::parse` of a manifest with
  `[session]`, `[surface]` and `[start]` holds all three, with
  `a_manifest_with_no_start_table_holds_the_table_with_no_key_set`,
  `a_binds_word_the_sources_do_not_list_refuses_the_manifest_naming_the_word` and
  `a_key_of_start_the_manifest_does_not_know_refuses_it_naming_the_key`.
- `a_start_table_is_no_unread_entry_of_the_manifest` (core, `start_unread.rs`): a manifest with
  `[start]` names no entry in the config's unread list, and
  `a_table_the_engine_does_not_read_is_still_unread` is its control.

## CHANGE: `homma local set` FROM two writable key families TO those and `session.role`
File: `mock/crates/homma-core/src/local.rs`, `mock/crates/homma-core/src/local_tests.rs`,
`mock/crates/homma-engine/src/cli.rs` (the verb's help), `mock/crates/homma-engine/src/cmd/local_tests.rs`
- `set` takes `session.role` and writes it as a string under `[session]`, and no other key of
  `[session]`; a value that is no role name, by the one standard `RoleName` holds, is refused with the
  file unchanged, since the file would otherwise stop loading as a layer.
- `set_writes_the_session_role_under_the_session_table` (core), keeping the comments around it.
- `set_refuses_every_other_key_of_the_session_table_naming_it` (core), over `cloud_var`, `role_var`
  and a name that is none, and `set_refuses_every_key_outside_the_three_shapes`, which replaces the
  test of the two shapes.
- `set_refuses_a_session_role_that_is_no_role_name_and_gives_no_text` (core).
- `set_session_role_is_read_back_as_the_role_of_the_layer` and
  `a_refused_session_key_leaves_the_file_as_it_was` (engine): after the write the layers' read gives
  the role, and a refused key or value leaves the file as it was.

## Part 2: homma-org, the kinds, the families, the check and the order

## CHANGE: homma's layer of kinds FROM five kinds TO seven, and a class FROM four start-less fields TO eight
File: `mock/crates/homma-org/data/kinds.toml`, `mock/crates/homma-org/src/seats/rows.rs`,
`mock/crates/homma-org/src/seats/load.rs`, `mock/crates/homma-org/tests/seats/start_kinds.rs` (new),
`mock/crates/homma-org/tests/seats.rs`; the generic tests of `layer_kinds.rs` run over the new kinds
as the layer declares them and need no change
- `start_step` with `run` (a non-empty list of text, required), `after` (`start_step[]`), `when`
  (list of text), `repositories` (`repository[]`), `prompt` (a flag) and `description` (required);
  `repository` with `remote` (required), `directory` and `description` (required). The class gains
  `steps` (`start_step[]`), `reads` and `pushes` (`repository[]`) and `prompt_fields` (list of text).
- `StepRow` and `RepositoryRow` join `Rows`, and `ClassRow` its four fields; a `repository` with no
  `directory` has the last segment of its remote without `.git`.
- The load refuses an empty `run`, as it refuses a seat with no class.
- `the_layer_declares_the_start_kinds_with_the_fields_the_design_gives`: each field's type and
  `required` as the design lists them.
- `a_higher_layer_retyping_a_start_field_is_refused_naming_the_layer`.
- `a_step_and_a_repository_are_read_with_their_fields_and_the_default_directory`.
- `a_step_with_an_empty_run_is_refused`.

## CHANGE: the families FROM two sets and two keyed TO six, four sets with no denying side
File: `mock/crates/homma-org/src/seats/families.rs`, `mock/crates/homma-org/src/seats/check.rs`,
`mock/crates/homma-org/src/seats/composed.rs`, `mock/crates/homma-org/tests/composition_law.rs`
- `Steps`, `Reads`, `Pushes` and `PromptFields` join the one list, each `denies: false`, with samples;
  the generated test of the law runs over them with no edit of its own.
- A composed seat gives its steps, the union of its classes' steps, in the plan's order; its reads, its
  pushes, each a read as well, and its prompt fields.
- `the_law_holds_for_every_family_the_source_declares` names each family of the list, so a family
  added to the list and not to the test does not compile; and
  `the_source_declares_the_four_families_of_a_start_as_sets_with_no_denying_side`.
- `a_seat_s_start_gifts_are_the_union_of_its_classes_for_every_order`, `a_step_given_by_two_classes_names_both_givers`,
  `a_repository_one_class_reads_and_another_pushes_to_is_pushed` and
  `a_seat_whose_classes_give_nothing_of_a_start_holds_none_of_it`, in `start_gifts.rs`.
- `an_answer_of_a_set_family_does_not_compile` stays as it is, over the new sets.

## CHANGE: the check FROM refusing references to three kinds TO refusing every start row it names
File: `mock/crates/homma-org/src/seats/check.rs`, `mock/crates/homma-org/src/seats/steps.rs` (new),
`mock/crates/homma-org/src/seats/mod.rs`, `mock/crates/homma-org/src/seats/content.rs`,
`mock/crates/homma-org/src/seats/load.rs`, `mock/crates/homma-org/src/seats/rows.rs`,
`mock/crates/homma-engine/src/cmd/seat.rs`, `mock/crates/homma-engine/src/cmd/surface/changes.rs`,
`mock/crates/homma-org/tests/seats_start.rs` (new), `mock/crates/homma-org/tests/seats/start_check.rs`
(new), `mock/crates/homma-engine/tests/seat_check.rs`, `mock/crates/homma-engine/tests/surface_changes.rs`
- The check takes the words `[start] sources` lists, or that the key is unset, from the content it
  reads, as it takes the guarded lists: the content carries them from the config, and the places the
  engine builds a content from (the bind and the check, and the read of a commit's rows) hand them on.
  It refuses, one line each naming what it names: a `when` word the set does not list; any `when` word
  where the key is unset; a cycle of `after` naming its steps; a seat holding a step whose `after`
  names a step the seat does not run, naming both; a step's repository its seat neither reads nor
  pushes to; two repositories in one directory; a directory that is no plain name, a separator, `.`
  and `..` among them; and every reference of `after`, `steps`, `reads`, `pushes` and a step's
  `repositories` to no row.
- One test a refusal, each with its control, the row that passes, over `seat check`'s whole output:
  `a_when_word_the_sources_do_not_list_is_refused`,
  `any_when_word_is_refused_where_sources_is_unset`, `a_cycle_of_after_is_refused_naming_its_steps`,
  `an_after_the_seat_does_not_run_is_refused_naming_both`,
  `a_step_repository_the_seat_neither_reads_nor_pushes_to_is_refused`,
  `two_repositories_of_one_directory_are_refused`, `a_directory_that_is_no_plain_name_is_refused`
  (a separator, `.`, `..`, empty), and `every_start_reference_no_row_answers_is_refused_by_name`
  over `after`, `steps`, `reads`, `pushes` and `repositories`.
- In the engine: `check_reads_the_sources_the_manifest_lists_for_a_step_s_when_word` over the binary,
  and, for the read of a commit's rows, `a_step_at_a_source_the_manifest_lists_is_no_refusal_of_the_commit_adding_it`
  with its counterpart for a word the manifest does not list.
- The tests of the layer that held the three kinds' counts and field lists
  (`tests/seats.rs`) take the new fields and references into them.

## CHANGE: the order of a seat's steps FROM none TO two parts, least id first
File: `mock/crates/homma-org/src/seats/steps.rs`, `mock/crates/homma-org/src/seats/composed.rs`,
`mock/crates/homma-org/tests/seats/start_order.rs` (new), `mock/crates/homma-org/tests/seats/start_gifts.rs` (new)
- The plan is the steps that do not wait on the prompt, then those that do. A step waits where it is
  marked `prompt`, where its `repositories` is not empty in a seat whose classes give a prompt field,
  or where its `after` names a step that waits, directly or through another. Within a part the next
  is the least id, compared as bytes, of the steps not yet placed whose every `after` is placed.
- A step clones where its `repositories` is not empty, whether a clone stands or not, so the part a
  step lies in is a function of the composed steps alone.
- A composed seat carries the rows of the repositories it needs, each with its id, remote and
  directory as the check read them, so the binding record holds what the process of the steps clones
  from. The check already refuses a reference no row answers, so none is missing.
- `the_plan_is_one_order_for_every_order_of_classes_and_rows`, over every order of the five step
  rows (120) with the class rows and the seat's list as first written, and every order of the three
  class rows with every order of the seat's own list of classes (36) over the step rows as first
  written: 156 compositions, each giving the one whole plan, its edges, parts and givers included.
  The full product, 4320 compositions, takes over a minute, which the test says beside the count.
- `b_c_and_a_after_c_plan_b_c_a`.
- `the_prompt_marks_one_boundary_c_d_a_b`: `a` marked `prompt`, `b` after it, `c` and `d` waiting on
  nothing.
- `a_step_with_repositories_lies_in_the_second_part_in_a_seat_giving_a_prompt_field` and
  `a_step_with_repositories_lies_in_the_first_part_in_a_seat_giving_none`. A clone that stands
  moves no step, which the check cannot see since it reads rows alone, and the engine's
  `a_step_with_repositories_waits_for_the_prompt_where_its_clone_already_stands` holds.
- `a_step_after_a_step_that_waits_waits_through_another`,
  `a_step_after_a_cloning_step_of_a_seat_giving_a_prompt_field_waits_through_it`,
  `a_step_that_waits_may_wait_after_one_of_the_first_part` and `ids_are_compared_as_bytes`.

## Part 3: the engine's fixed part

## CHANGE: a start's record FROM none TO one file under the common git directory that every verb of a start reads
File: `mock/crates/homma-engine/src/cmd/start/record.rs` (new), `.../record_tests.rs` (new),
`mock/crates/homma-engine/tests/start_record.rs`
- Where it lies: `homma/start.toml` under the clone's common git directory, beside the binding record
  `homma/seat.toml`, never tracked, written whole to a file beside it and renamed over it. The reported
  misses a start has handed on lie in `homma/start-filed`, a line each id, kept across starts and never
  reset, since the design gives them "a file of their own beside the start record".
- What it holds, each field from a sentence of the design:
  - `running`, a flag: the mark "saying it runs", the first write of a start, cleared by whatever ends the
    start's work (a refusal, a stopping miss, a start with no step to run, or the process of the steps).
  - `sources`, the words of the start that began the record and of each later start that kept the binding,
    in order; a start by hand adds none. From "holds the source of the start" and "adds its own source".
  - `refused`, none or one of `config`, `payload`, `bind`, the place a refusal was made at. From "every
    refusal of a start, at the config, at the payload or at the bind, is written into the start record" and
    "whether its bind was refused"; `held` needs the place to say what repairs it.
  - `stopped`, none or a `line` and, where a step made it, its `step`. From "the record says the start
    stopped at that step with its one line"; a stopping miss of the surface is a stop with no step, from "a
    stopping miss stops the start with the check's exit 2 and its one line".
  - `accepted` and the table `fields`, a prompt's accepted mark and its fields by name. From "whether a
    prompt was accepted and its fields". Parts 3 and 4 only read them and clear them with the record.
  - `reads` and `pushes`, the repository ids the seat reads and those it pushes to, as the composed seat
    splits its needs. From "the repositories the seat reads and pushes to".
  - `[[steps]]`, one entry a step the start names, in the plan's order, each with `id`, `outcome`, `seconds`
    and `kept`. From "per step its id, its outcome, the seconds it took and its kept lines". The outcome is
    one of `pending` (the process of the steps has not reached it), `running`, `passed`, `failed`,
    `stopped` (it exited 2), `not-run` (named and not run, its one line in `kept`), `waits` (it lies in the
    second part and no prompt is accepted). The words are the record's own, the design leaving them.
- What a start writes and when: the running mark first, added to the record as it stands; then, once the
  config and the payload are read, either the record begun afresh with the source, where the source binds or
  there is none, or the source added to it, where it does not; then, from the bound seat, `reads`, `pushes`
  and its steps in the plan's order, each `pending`, or `waits` in the second part. A refusal sets `refused`
  and clears `running` before the exit. A start of a source that keeps the binding adds the source and the
  steps it names that the record lacks, and sets a step it runs to the worse of what the record holds for it
  and the new outcome, since it "clears nothing in it".
- What survives a later start that keeps the binding: everything. `refused`, `stopped`, a failed step and
  `accepted` with its fields stay until a start that binds begins the record afresh.
- What each verb reads from it: `held` the record alone, as the design says. `wait` the record alone, by
  polling it while `running`. `show` the record whole. The record's outcome is the worst of what it holds,
  `refused` or `stopped`, then a failed or `not-run` step, then `running`, then `waits`, then passed; no
  record is its own case, held at 2.
- What parts 5 to 7 add, from the design and not built here: part 5 the accepted prompt's writes into
  `accepted` and `fields`, the same fields with `refused = bind` for a bind refused at a prompt, and the mark
  that a prompt let an unbound session through; part 6 nothing; part 7 `[[uncloned]]`, one entry for
  each repository a start could not clone, with its `id` and the one `line` the start printed for it,
  and `closing`, the closing lines the start printed after its steps, each once. The process of the
  steps has no output to print them on, so the record is where they lie and `wait` is what prints them,
  after the lines of the steps. Each of them is a line of the part's own changelist entry and a field
  here only when its part builds it.
- The lock of the record's writer: every write of the record through `Record::update` takes
  `homma/start.toml.lock`, a file beside it, waiting up to five seconds and refused naming "a verb of
  `homma start`" where it is not got, while it reads the record as it stands, makes its change and
  writes it whole. The writers are the process of the steps, the bind path of a prompt and the start's
  own writes: its running mark, its record begun afresh, its source added, its refusals, its stopping
  miss, its steps and the failure that ends it. None writes a copy it read earlier, so what each writes
  is kept beside what another wrote. Two starts on one clone while an earlier start's process of the
  steps still runs are not held to one at a time, which the design owes and the tree does not give: a
  start that binds begins the record afresh and starts a process of its own, and the step runs in both
  processes. The record says the steps run while a step of it is pending or running, but the first
  process to end can settle the step and clear the running mark while the other process still has the
  step to run, so `wait` returns and `held` lets the calls pass in that window. The test that shows it,
  `a_second_start_while_the_first_runs_runs_the_step_in_a_process_of_its_own_and_wait_may_return_first`,
  holds what the tree does and not what the design owes; one at a time goes to a further round.
- A record that does not read: a file that is not TOML, lacks the running mark the engine always
  writes, holds a key the record does not have or an outcome word it does not know is read as a record
  that does not read, never as an empty one. `held` holds the calls on it with one line saying so, `wait`
  prints that line and exits 2, `show` prints it and exits 1, and the process of the steps and a prompt
  refuse to change it. A start that binds replaces it with a record begun afresh, as it replaces a
  missing one. A start that keeps the binding clears nothing in the binding's record, so it does not
  begin one afresh: where its first write replaced a record that did not read, it records a stop with one
  line saying the record did not read and that a start that binds begins it afresh, prints the line and
  exits 2 with no step run, and the calls stay held until a start that binds.
  `a_start_that_keeps_the_binding_over_a_record_that_does_not_read_leaves_a_stop_until_one_binds` holds it.
- A start that fails after its first write, at the surface, at a program or at the process of the
  steps, writes the failure into the record as a stop with one line and no step, clears the running
  mark and then fails as it did, so `held` holds the calls and `wait` exits 2 where it would have
  passed an empty record. Whatever can fail in a start comes after the first write, the check of the
  manifest's catalogue among it: `start` takes the manifest's path and `work` loads it after the
  record says the start runs, so a catalogue that does not hold leaves a stop and not the last start's
  record (`a_start_whose_catalogue_does_not_hold_leaves_a_stop_and_does_not_leave_the_last_record_passing`).
  Three things still come before the first write and cannot be said in the record: the config's own
  load in `cmd/mod.rs`, which gives no workspace root to find the record by, the path of the common git
  directory, and the first write itself, refused when its lock is not got in five seconds or when the
  file cannot be written. A start that fails at one of them leaves the last record as it stands, and
  `held` answers from it. A hold on a record whose lock is taken for longer than a start waits is a
  further round's.

## CHANGE: `homma start` FROM no verb TO the verb with its payload, source, bind, surface and record
File: `mock/crates/homma-engine/src/cli.rs`, `mock/crates/homma-engine/src/cmd/mod.rs`,
`mock/crates/homma-engine/src/cmd/start.rs` (new), `mock/crates/homma-engine/src/cmd/start/payload.rs`,
`.../program.rs`, `.../record.rs`, `.../miss.rs` (new), `mock/crates/homma-engine/src/cmd/surface/mod.rs`,
`.../surface/unlisted.rs`, `mock/crates/homma-engine/tests/start_source.rs`,
`.../start_record.rs`, `.../start_host_version.rs`, `.../start_file.rs`, `.../support/start.rs` (new)
- A command that takes verbs is a group of `homma tools`, so `start` joins the list the test of the groups
  holds (`mock/crates/homma-engine/src/cmd/tools/groups_tests.rs`), and the root `README.md` names every
  command the cli has, so its table gains a row for `homma start`; the two tests that hold them,
  `the_groups_are_the_commands_that_take_verbs_and_tools_is_not_one` and
  `every_command_the_cli_has_is_one_the_readme_names`, failed on the verb until then.
- The bind of a start is `seat bind`'s own function called from the start, so no file of its own; the
  source and the payload are one file, `payload.rs`. The design names no file or key for the vendor's
  list that `unlisted` reads, so the start hands the host's version to the part of `unlisted` that
  compares it with the guarded list's (`surface/unlisted.rs`, a function both share), and the
  keys-against-rows part of `unlisted` is left unbuilt until the design names the list.
- The payload read on input as one JSON object; `source_field` names the source; a start by hand with
  its input a terminal or empty has none; `sources` unset takes any source and `binds` unset binds at
  every source. A payload that is no object or lacks the field refuses the verb with one line naming
  the field; a source `sources` does not list refuses the start naming the word.
- The five things of homma's own part in their order. The first write of a start is the running mark,
  added to the record as it stands; once the config and the payload are read, a start whose source
  binds begins the record afresh, whether or not a role is found; a start whose source does not bind
  keeps the binding and adds its source. A refusal at the config, at the payload or at the bind is
  written into the record before the exit, and exits 1.
- The surface's three verbs for the bound seat, `unlisted` handed the first line of `host_version`'s
  program or none with one line saying so; each reported miss handed once by its id to `file`'s program,
  the ids in a file of their own beside the record, never reset. A reported miss is a by-hand key
  whose row says `miss = report` and which the session lacks; a line of drift in a generated place
  and a produced value that is missing are printed and handed nowhere. What a miss is comes from the
  type the check hands back, `Checked`, which holds its outcome, its reported misses by id and line
  and its stopping misses, and not from a word or a prefix of a printed line; the printed lines are
  what they were. The check's exit 2 is a stopping miss and stops the start with the first of its
  lines. Its exit 1, and the same exit of the write before it, mean the rows or the lists did not read
  at the surface, with the reason printed. The start goes on past it, its line printed and the steps
  run, which is what it did before this round and what the design lets a session with no binding do:
  the design says a start with no role goes on as a session with no binding, and that a row file
  differing from the head stops no such start. The locked text gives a bound seat's start no exit for
  a surface verb that does not read its rows, and it is not filled here: the start does what it did,
  and where the design should place a stop or an exit for it is left to a further round
  (`a_start_of_a_session_with_no_binding_goes_on_where_the_surface_rows_do_not_read` and
  `a_start_of_a_bound_seat_goes_on_past_a_surface_whose_rows_do_not_read_and_says_its_line`).
- The tests named by the design's bullets: the source from the payload, the start by hand, a source
  outside `binds`, `binds` unset, `when`, a payload that is no object or lacks the field, a source
  `sources` does not list, that key unset; a config layer that does not read, a refused payload and a
  refused bind each written into the record, run no step and leave `held` at 2 (held is Part 4's, so
  these assert the record's contents until then); the record across a later start that keeps the
  binding, after a failure and after an accepted prompt (the record written as Part 5 will write it),
  and begun afresh by a start that binds; `host_version` handed to `unlisted`, and unset; `file` once
  by id over two starts, and unset; and `a_refused_config_or_payload_exits_one`.

## Part 4: the runner

## CHANGE: a start FROM no steps TO the first part run in its own process, with `plan`, `wait`, `show` and `held`
File: `mock/crates/homma-engine/src/cmd/start/plan.rs`, `.../run.rs`, `.../wait.rs`, `.../show.rs`,
`.../held.rs` (new), `mock/crates/homma-engine/src/cmd/start.rs`, `.../start/record.rs`,
`mock/crates/homma-engine/src/cmd/seat.rs`, `.../seat/record.rs`, `mock/crates/homma-engine/src/cli.rs`,
`mock/crates/homma-engine/tests/start_binding.rs`,
`mock/crates/homma-engine/src/cmd/mod.rs`, `mock/crates/homma-engine/tests/start_plan.rs`,
`.../start_run.rs` (which holds the tests of `wait`'s four exits and of `show`), `.../start_held.rs`,
`.../support/steps.rs` (new)
- The binding record's typed read refuses a composed seat that holds a plan, reads, pushes or prompt
  fields, since part 2 composed them into the record and the read, which names every field, was left
  without them; `seat/record.rs` takes them with the plan's steps, and the runner reads the plan from
  there. `a_seat_whose_classes_give_steps_binds_and_the_record_reads_back` holds it. The record's own
  rule, that a record lacking a field is one an earlier build wrote and is refused, holds for these
  fields too: the plan, the reads, the pushes, the prompt fields and the repository rows are written
  always, empty or not, and read with no default, and none of the five is optional. A seat that
  gives no start writes them empty (`a_seat_whose_classes_give_nothing_of_a_start_holds_none_of_it_and_the_record_says_so`),
  and a record lacking any one is refused as one that does not read
  (`a_record_lacking_a_field_of_the_composed_seat_is_refused_as_one_of_an_earlier_build`). The fields
  that still read as none where the record lacks them are the identity and the agent, which are
  absent in the record where the seat has none, and the values and the lists of the surface, which
  the record omits where empty and which the surface's verbs read, not the start's.
- The start record's `reads` and `pushes` are the composed seat's two lists as it gives them, the pushed
  repositories being in both. The record gains them and `[[steps]]` as the entry on the record states. The runner is
  the verb `homma start run <ids>` that the start calls in a process of its own, hidden from the help; it
  reads the plan, the repositories the seat needs and each repository's remote and directory from the
  binding record, so a row committed after the start changes nothing it runs or clones, as every verb
  that answers after the start answers from the record. The composed seat carries the rows of the
  repositories it needs for that, and the binding record writes them. The second part of the plan is
  written `waits` and left for the prompt that part 5 builds; where the record already holds an
  accepted prompt, a start runs the steps of the second part too.
- The exits of `wait`: 0 where every step passed or the start has no step to run, 1 where a step
  failed or was not run, 2 where the start stopped, was refused or ended while a step was still
  pending or running in the record, 3 where steps wait on a prompt. The last case of 2 is the one the
  design's four exits leave uncovered, and it is not 0, which is the exit of a start whose every step
  passed alone. A process of the steps that died is left as it is: the record keeps saying the steps
  run, `wait` polls for ever and `held` holds, since nothing in the record bounds a process that was
  never heard from again, and the design owes that. A step the process of the steps is given that
  the binding record it reads does not plan, as when the seat was bound again between the start's
  write of its steps and the process's read, is settled as not run with one line saying it is not in
  the plan of the binding record, so the running mark clears and `wait` exits 1 and does not poll
  without end (`a_step_the_binding_record_does_not_plan_is_settled_as_not_run_so_wait_returns`).
- `plan [<seat or role>]` prints the order a seat's start runs where every step passes, one id a line,
  writing nothing; with no name it plans the bound seat. The record of a start names its steps in the
  plan's order.
- A step is a program, its first item looked up on the session's path or run as an absolute path or a
  path from the content repository's root, from that root with the session's environment, never a line
  for a shell. It passes on exit 0 printing nothing, fails on any other exit with its last `kept_lines`
  lines kept and printed, every line where unset; steps waiting on a failed one, directly or through
  another, are named once and not run, the rest run; exit 2 stops the start. A step's `after` is met by
  that step's pass held in the record of the binding, and where the record holds no pass of it the step
  is named and not run as a step waiting on a failed one.
- The start returns while the steps run in a process of their own with one line saying how to wait;
  `wait` exits 0, 1, 2 or 3; `show` prints the record; `held` reads the record alone, silent exit 0 or
  one line and exit 2, the second part held for a prompt no source yet accepts, which the tests reach by a
  record written as Part 5 writes it.
- The tests of the design's bullets for the plan, `run`, running, `held` and the two roles of one
  fixture, and `an_after_with_no_pass_in_the_record_is_named_and_not_run`.

## Part 5: the prompt

## CHANGE: a prompt FROM unread TO the verb `homma start prompt`, `--text` and `field`
File: `mock/crates/homma-engine/src/cmd/start/prompt.rs`, `.../field.rs`, `.../role.rs` (new),
`mock/crates/homma-engine/src/cmd/start.rs`, `.../start/record.rs`, `.../start/run.rs`,
`mock/crates/homma-engine/src/cmd/seat.rs`, `.../seat/record.rs`, `mock/crates/homma-engine/src/cli.rs`,
`mock/crates/homma-engine/src/cmd/mod.rs`, `mock/crates/homma-engine/tests/start_prompt.rs`,
`.../start_role.rs`, `.../start_prompt_bind.rs` (new), `.../start_record.rs`, `.../start_held.rs`,
`.../support/start.rs`, `.../support/steps.rs`
- Read at the payload's field or, with `--text`, as the text itself; a payload that is no object or lacks
  `prompt_field`, or a `prompt_field` unset, refuses the verb with one line naming the field and exit 1,
  as a refused payload refuses a start. A field is a line opening with `<name>:` and holding the value
  after it, trimmed; the names read are `role_field` and each field the seat's classes give, and two lines
  of one of those names are refused naming it, since the design asks nothing of a line of another name.
  The role is at `role_field`; each field the bound seat's classes give is required, exit 2 naming each
  missing; a refused prompt leaves the next to be read the same way; a prompt after an accepted one, or
  after one that let an unbound session through, exits 0 at once printing nothing; a role no row answers
  exits 2 naming the roles; a bind refused at a prompt refuses it, exit 2, with the bind's lines.
- A prompt that names a role has its seat composed and its fields checked first; the key is written and
  the session bound only where every field is there, so a prompt lacking a field leaves no key. The
  composing is `seat`'s own read of the layers, the rows at the head and the check, so a refusal of any
  of them is a bind refused at the prompt, and a role no row answers is none.
- The option is `--role <role>`, spelled as `homma seat bind` spells it, on `homma start` and on
  `homma start prompt`, over the variable and the key and said where they differ, as the section on a
  session's role says; the start's bind and a prompt's bind are `seat bind`'s function called with it,
  and a prompt is read for a role only where the option, the variable and the key name none. The line
  that says where they differ is `seat bind`'s own and is printed where the variable and the key both
  name a role and the two differ, naming the option taken over both where one is given; the
  combination tests assert it in each combination, at a start and at a prompt that finds no start's
  binding (`the_option_the_variable_and_the_key_name_the_role_of_a_start_in_that_order` and
  `the_option_of_a_prompt_alone_is_over_the_variable_and_the_key_and_said_where_they_differ`), the second
  killing the mutant that takes the variable over the option in the start's own naming of the role.
  Where the option differs from a variable and a key that agree, or from a variable alone, no line is
  said: the locked sentence reads wider ("each over the one after it and said where they differ"), and
  the width is left to a further round, not built.
- A prompt that binds an unbound session and is then refused on a stopping miss of the surface keeps
  its binding and, where the role came from the prompt, its key. The locked line that a refused prompt
  leaves the next to be read the same way is not built for it: the next prompt finds the session bound
  and is accepted if it carries the seat's fields, with no new check of the surface, while `held` stays
  at 2 because the record keeps saying the start stopped.
- The role defined locally where the clone has its file, bound as the option where it has none, with one
  line saying how it is kept; a prompt naming another role than one bound from the option, the variable or
  the key, or than the key a prompt wrote, said in one line naming both and not taken. The prompt is read
  for a role only where the option, the variable and the key name none: a session bound, or one whose
  bind they name, is only said to.
- What a prompt writes into the record, each from a sentence of the design: `accepted` and the table
  `fields`, "whether a prompt was accepted and its fields", holding the names it read that it carried;
  `refused = bind` where a bind at the prompt was refused, from "the record says the bind was refused",
  added to the record as it stands; a mark `let_through`, a flag, where a prompt let a session with no
  binding through, from "the record says so"; a bind at a prompt begins the record afresh keeping its
  sources, as a start that binds does, so the refusal of an earlier start is gone and the steps are the
  seat's, `waits` where they lie in the second part and no prompt is accepted. A refused prompt writes
  nothing else.
- A prompt that binds an unbound session writes and checks the surface, refuses on a stopping miss, and
  starts the seat's steps, those of the source of the start that began the record and, the prompt being
  accepted, the second part of the plan after the first; one accepted for a bound session starts the
  steps that waited on the prompt, the second part of the plan; `field <name>` prints one and exits 1 for
  one not carried. The process of the steps that is still in its first part takes the second part up when
  it ends, so two processes never run steps at once.
- `the_record_names_the_steps_in_the_same_order_whether_the_prompt_comes_before_or_after_the_first_part_ends`
  runs both timings over one fixture and compares the two records' step ids.
- The tests of the design's bullets for the prompt, the bind at a prompt, the unbound session with no role,
  and every combination of the key, the variable, the option, a prompt's field and a terminal's answer,
  the terminal's part held to Part 6. The tests of parts 3 and 4 that reach a prompt by a record written
  by hand are moved onto the verb where it gives the same state.

## Part 6: asking at a terminal

## CHANGE: a start FROM never asking TO asking where its input is a terminal and `ask_seconds` is set
File: `mock/crates/homma-engine/src/cmd/start/ask.rs` (new), `mock/crates/homma-engine/src/cmd/start/role.rs`,
`mock/crates/homma-engine/src/cmd/start.rs`, `mock/crates/homma-engine/src/cmd/seat.rs` (the ids of the
rows' roles), `mock/crates/homma-engine/tests/start_ask.rs` (new),
`mock/crates/homma-engine/tests/support/terminal.rs` (new), `mock/crates/homma-engine/Cargo.toml` and
the lock file (the `pty` feature of `rustix` for the tests alone)
- Under a pseudo-terminal a test makes, with `ask_seconds` set, the roles are listed before the read, the
  answer is bound as a prompt's role is, written where the clone has its file and, where it has none,
  bound as the option and written nowhere with the line saying how it is kept, and an empty line, the
  end of input, a line no row answers, said naming the roles there are, and no line within the limit each
  end the ask as no role; with the key unset, or the input from nothing or a pipe, it never asks and
  never reads its input, and the start exits as a bind that finds no role does.
- The ask is made by `homma start` only, where the start binds, the option, the variable and the key
  name no role and the start's input is a terminal; `homma start prompt` reads its input as a prompt and
  asks nothing. The time limit is a thread's read of the one line, given up after `ask_seconds`.
- The pseudo-terminal of the tests is made by `rustix::pty` in the engine's tests, a dev-dependency of
  the engine, since no other crate of the repository makes one and the fixture crate holds no
  dependency. Its header, `[target.'cfg(unix)'.dev-dependencies]`, stands after the entries of
  `[dev-dependencies]` that were there, so none of them moves under it. The line a bind prints where
  no role is named says how a role is set: `homma local set session.role <role>`, the variable
  `[session] role_var` names, or `--role`.

## Part 7: the repositories

## CHANGE: a start FROM cloning nothing TO cloning each repository a step names
File: `mock/crates/homma-engine/src/cmd/start/repos.rs` (new), `mock/crates/homma-engine/src/cmd/start/run.rs`,
`mock/crates/homma-engine/tests/start_repos.rs` (new), `.../support/repos.rs` (new),
`mock/crates/homma-engine/src/cmd/start/record.rs`, `.../wait.rs`, `.../prompt.rs`,
`mock/crates/homma-engine/src/cmd/start.rs`, `mock/crates/homma-engine/src/cmd/seat.rs` (the rows'
repositories), `mock/crates/homma-engine/src/cli.rs` and `mock/crates/homma-engine/src/cmd/mod.rs` (the
runner takes the manifest, to read the rows)
- Each repository a step's `repositories` names has a clone at its directory under the content
  repository's root with `origin` the row's remote, made through homma's reader of git (`git::named`
  of `homma-core`, `git clone <remote> <directory>` from the root, so the remote's default branch and
  its whole history, with git told not to ask for a credential) before the step runs; a directory
  that holds a clone of another remote, and a failed clone, each print one line for the repository,
  naming its id, its remote, `reads` or `pushes`, the last line git said and the text of `[start]
  attach`, and leave the steps that need it, and those after them by an edge, unrun. The line is
  written once for the repository into `[[uncloned]]`, and into the `kept` of each step not run for it.
  A repository the seat needs that no step names is cloned the same way after every step the start
  names has run, and where the seat's classes give a prompt field only once a prompt is accepted, so
  after the second part; a stopped start clones none. A start whose seat needs repositories and holds no
  step to run, and a prompt that accepts one, start the process of the steps for that clone.
- Whether a directory holds the clone of a row's remote is decided from the remote as the clone's
  own configuration writes it, `remote.origin.url` of the clone, and never from the address git
  resolves after the rewrites of the machine's configuration, so a rewrite of addresses does not
  make homma's own clone a foreign one. The rows are those the binding record holds, not the rows as
  they stand when the process runs.
- After its steps the process writes into `closing`, where no step waits on a prompt any more, at most
  two lines, once each: the repositories the seat needs that still have no clone, by id, and the
  directories under the root that are a repository of their own and are neither a directory of the
  seat's repositories nor a name `[instance] repos` lists. A clone is left as it is.
- The tests of the design's bullet: the default branch and history, the directory under the root, the
  repository no step names cloned last in each kind of seat, the access in the line, the pushed over the
  read, and the two lines against the tree.

## Part 8: the untouched tree

## CHANGE: the whole start FROM unproven TO held to leave the tree as it found it
File: `mock/crates/homma-engine/tests/start_untouched.rs` (new)
- Over a fixture whose clone has no file of its own and whose ignore file names none, the prompt and the
  terminal cases among them: after the start `git status --porcelain`, the index, every ignore file and
  the head of every clone equal what they were, the records lie under the common git directory, the clone's
  own file was not made and no commit exists. The fixture's surface writes no place in the clone: the
  bullet is held over that surface alone. Where the surface holds a key whose place is the clone's own
  project settings, a start writes `.claude/settings.local.json` there, a file and a directory that
  `git status --porcelain` shows as untracked where the clone's ignore file names neither, and the
  index, the ignore files and the heads still equal what they were; a second test holds that difference.
- The surface's list comparison of `unlisted`, keys against the vendor's list, is not run by a start,
  since the design names no file or key for that list; only the host version's half is. A process of
  the steps that died is left as it is, as the entry on `wait` says.

## Not built, left to a further round

- The stop's place among the exits where the design is silent. A start's exit 1 is given to its
  refusals and exit 2 to a stopping miss; the design gives a start no exit for a surface verb that does
  not read its rows, for a start that keeps the binding over a record that did not read (built here as a
  stop with exit 2, the exit of a stopping miss), or for `wait` returning where the record ends with a
  step pending or running (2). Each is built as the entries above say, and none is a decision of the
  design.
- One start at a time. Two starts on one clone run the step in two processes, and `wait` and `held`
  can answer for the first to end while the other still has the step to run.
- A process of the steps that died. The record keeps saying the steps run, so `wait` polls for ever
  and `held` holds; nothing in the record bounds a process never heard from again.
- A start that fails at the config's own load, at the path of the common git directory or at the first
  write of the record leaves the last record standing; the record cannot say it, and a hold that
  does not rest on the record is the design's to give.
- The line said where the option differs from a variable and a key that agree, or from a variable
  alone, as Part 5's entry on the option says.

## Checks
`cargo mock test` for the crates of the part, `cargo mock --lint-only --commit`, `cargo mock`, with what
it regenerates committed, and `cargo check` in `mock/`. The test history the runs write is committed with
the work, except a record under a directory named by a filter that holds a red state for a test that
now passes, which is taken out. A test that changes its process's state runs through `own_process` of `homma-fixture`.
