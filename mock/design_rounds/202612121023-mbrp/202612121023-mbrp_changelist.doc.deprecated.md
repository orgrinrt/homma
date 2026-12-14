# doc changelist

The round of the topics `what-says-a-seat-is-stood-up-before-this-round`, `the-suite-before-the-design`, `one-answer-and-the-one-repair-it-lets-through`, `a-check-is-a-step-row`, `a-failure-is-handed-on-once-a-kind`, `a-rehearsal-runs-inside-a-session` and `where-this-round-stops`, the only flat topics in this tree. It designs one definition of a stood-up seat with one repair a refusal names and lets through, a check of a seat declared as a step row with whether its failure holds, a limit owed by every check and a cache, a failure handed on once a kind and kept where it cannot be handed, and a rehearsal run inside a session.

## mock/DESIGN.md.tmpl

- CHANGE `## A seat and its classes`, `### Three kinds, and they are homma's`: CHANGE the bullet of `run` so it is optional; ADD to the bullets of a `start_step` `miss`, `stop` or `report`, optional, `stop` where absent, and `inputs`, a non-empty list of text, optional. CHANGE the sentence on the three steps the kinds land in, so the two fields join the third step with the work that reads each.
- CHANGE `## The surface of a seat`, `### A denial`: CHANGE the sentence that homma reads no shell command's text and has no reader of it, so it reads one in one place, `held`, to compare it whole with the one repair it names, and splits none, the denial verb still reading none.
- CHANGE `## A start`, `### What the host hands a start`: ADD `[start] session_field`, the payload's field holding the session's id, written into the start record, a payload lacking it read as one with no id and refusing nothing.
- CHANGE `## A start`, `### Homma's own part`: CHANGE part 4 so it points to the new section on handing a failure on, which now holds what was said there, the program run under `[start] file_seconds`.
- CHANGE `## A start`, `### A step`: ADD a step with a `check` and no `run`, a check row, its check run once, exit 0 passing it current and any other exit failing it; ADD `miss`, a step of `report` that fails being recorded `reported`, counted as passed for the worst outcome and for `after`, and handed on; ADD `inputs`, the record of checks passed in the tree's git directory, what it holds, when a check is not run and the step recorded current and cached, what makes it stale, that only a pass is kept and that a check reading the environment names no inputs; ADD to the check's refusals a step with neither `run` nor `check`, and a step with a `check` and no `limit`, naming the step.
- ADD `## A start`, `### When the checks run`, after `### Every seat`: homma's own part at every start of every source; a row at every start whose source its `when` names, the host's word for a compaction among them; after a compaction seen by the start's source in the record and by nothing else; which checks of a seat are homma's own and that every other is a content repository's row, homma naming none.
- CHANGE `## A start`, `### Running, and the record`: ADD to what the record holds the session's id the payload carried, and per step whether it was current, cached or reported; CHANGE the worst outcome so a reported step counts as passed; ADD that `wait` prints a reported step's line and exits 0 where nothing else failed.
- ADD `## A start`, `### A failure handed on`, after `### No turn, and what a long step says`: a kind of failure and its id; what is handed and by which process; once until it passes, the id taken out of the file of ids handed when a start sees that kind pass; the file of failures owed where the program does not take one, handed first at the next start that runs it, one kind handed once; `[start] file` unset printing and keeping nothing; `[start] file_seconds`, sixty where unset and zero refused, by the engine's law for a child.
- CHANGE `## A start`, `### Holding the session's calls`: ADD that a stood-up seat is a tree where `held` passes, and that `held`, `wait`, `show` and `rehearse` read one function and no record of their own; CHANGE the sentence on the line's repair, so each line names exactly one repair with every argument filled, `homma start --dir <root>` or `homma start wait --dir <root>`, or says none can be made, the root written only where each character is of the closed set; ADD that `held` reads the call on its input and passes, silent with exit 0, the one call whose tool is the shell tool and whose command at `[start] call_command_field` is byte for byte that repair, any other call, input or unset key answered as with no input; CHANGE the paragraph on which calls pass, so every other pass stays the content repository's.
- ADD `## A start`, `### A rehearsal`, after `### Holding the session's calls`: `homma start rehearse [--plant]`, the one check that runs inside a turn; how it judges its tree; the session, `held`, the record, the surface check in the call's environment, the check rows run again under their limits with the cache passed over; the planted drift, missing key of each miss rule and missing agent file, each in a scratch place, a planted fault not named being named; its file in the tree's git directory, printed by `show`; its exit codes; its faults handed on by kind; `[start] session_variable`.
- CHANGE `## A start`, `### No turn, and what a long step says`: ADD that every check of a start's own part and of the steps runs before any turn under a limit, and that the rehearsal and the repair are the only checks and starts a turn runs.
- CHANGE `## A start`, `### What a start leaves untouched`: ADD the record of checks passed, the file of failures owed and the rehearsal's file to the files in the tree's git directory.
- CHANGE `## A start`, `### Open`: CHANGE the point on how long a start may hold the start lock, so `[start] file` is bounded and only the program `[start] host_version` names is left; ADD whether a check that fails may be marked to report or every failed check holds, with its two candidates; ADD whether a failure that persists is handed once until it passes or at every start it fails, with its two candidates; ADD whether a session's calls are given variables a hook is not, and whether a main thread's calls are given what a dispatched one's are, unobserved, with what would observe it.
- CHANGE `## A start`, `### The tests that hold it`: ADD the bullets of `## Owed by the source, each a test` below.

## mock/crates/homma-org/DESIGN.md.tmpl

- CHANGE `## Seats and classes`: CHANGE the sentence on a `start_step`'s optional fields, so `run` is optional and `miss`, `stop` or `report`, and `inputs`, a non-empty list of text, join them; ADD to the checks after the registry's load that a step has a `run` or a `check`, and that a step with a `check` has a `limit`, each naming the step.

## Not changed, and why

- `mock/crates/homma-engine/README.md.tmpl`: its paragraph says `start` runs the steps and answers whether the calls are still held, which stays true; `rehearse` is a verb of the same family.
- `### The order` and `homma start plan`: a check row is a step, ordered as one.
- `### One run of a clone's steps at a time` and `### A run whose process ended`: a check row runs under the same locks, and a run that ended is read as before.
- `### The floor`: no check installs homma's engine.
- `## The surface of a seat`, `### At a start`: `homma surface check` and its miss rule are kept whole; the handing on of its misses is the start's, as that section says.
- `## The engine at a pin`: kept whole.
- `mock/crates/homma-api`, `homma-core`, `homma-store` and `homma-fixture`: the new keys are read where the `[start]` table's keys are read, which the root design names; no sentence of theirs changes.
- `what-says-a-seat-is-stood-up-before-this-round` and `the-suite-before-the-design` are records of what is; `where-this-round-stops` names the boundary and the open points this changelist writes into `### Open`.

## Flat topics on other references

Eleven flat topics lie on the branches of two rounds of their own that have their ids, and stay there until those rounds are built. None is moved into this round.

Of round `202612112151-dkxs`, on built engines:

- `the-address-of-a-forge-releases-downloads`: nothing; a check reads no address.
- `the-launchers-side-of-a-pin`: nothing; a check row meets the launcher only as a program that answers.
- `the-release-table-in-a-manifest`: nothing; a start reads no release table.
- `the-repositorys-own-declaration-of-its-engine`: nothing; homma's own engine stays the floor.
- `the-rows-a-release-writes`: nothing; a start writes no release row.
- `the-rows-the-engine-manifest-reads`: nothing; the `[start]` keys this round adds are not of a built engine.
- `the-run-that-finishes-a-release-its-tag-began`: nothing; no release runs at a start.
- `what-the-design-leaves-open-of-a-built-file`: nothing; a check of an engine passes or fails by its program's answer either way.

Of round `202612112230-vown`, on the hooks path:

- `the-gate-reads-the-hooks-value-with-a-reader-of-its-own`: nothing; `held` reads no hooks path.
- `the-stop-message-names-what-a-marker-call-cannot-carry`: nothing; the repair `held` names is a whole command with no marker.
- `the-tests-of-the-hooks-value-leave-spellings-unseen`: nothing; this round owes no test of the hooks value.

## Sketches

- `202612121024_a-call-of-a-session-is-given-its-session-and-no-project-directory`: a program run by a dispatched session's shell call is given the host's variable of the session's id, equal to the id the host handed the session's start, and not the variable of the project directory a hook is given; a name nothing sets reads unset, and a variable nothing sets differs from the record, the two controls. `### Holding the session's calls`, for the directory in the repair, and `### A rehearsal`, for the session's id, rest on it. A main thread's call, and a variable the settings give a call but not a hook, are not observed.

## Owed by the source, each a test

Each a test of its own, over the matrix its bullet names, in `mock/crates/homma-engine/tests/` unless said:

- One repair a line: for each state `held` holds in, no record, each refusal, a failed and a not run step, a stop, an ended run, a bound again clone, a start's own part, a running step, steps behind another tree's, steps waiting on a prompt, the line names exactly one command of the two forms or says none can be made, and the command carries `--dir` and the tree's root. Fails where a line names two acts or no directory.
- The repair runs in its tree: the repair a line names, run from a working directory in another tree of the clone and from outside any tree, starts or waits in the tree `held` judged.
- The repair passes: `held` handed a call whose tool is the shell tool and whose command is byte for byte its repair exits 0 and prints nothing; the same command with a space, a word, a second command or another directory before or after it is held; a call of another tool with that text is held; an input that is no JSON object and an unset `[start] call_command_field` are answered as with no input. Over every state of the first bullet.
- A root outside the closed set: a tree whose root holds a space or a quote gets a line saying no repair passes and nothing passes.
- A passed start passes every call whatever its input.
- A check row: a step with a check and no run passes where its check exits 0, recorded current, and fails with the check's last lines where it exits otherwise or its first item is not found, nothing run after; a step with neither refused by the check, in `homma-org`'s tests; a step with a check and no `limit` refused, naming it, in `homma-org`'s tests.
- `miss`: a failed step of `report` is recorded reported, `held` passes, `wait` exits 0 printing its line, the steps after it run, and it is handed on; one of `stop` holds as a failed step does; absent reads as `stop`.
- The cache: over a fixture of a check row with `inputs` naming a file and a directory, a second start makes no check and records it cached; each of a file changed, a file added to the directory, a file under a subdirectory changed, the row changed and the engine's revision changed runs the check again; a check that failed is run again at the next start; a file whose modification time is not older than the record's write runs it again; a step with no `inputs` runs its check at every start.
- After a compaction: a fixture start of the compaction's word, `[start] sources` listing it, runs part 3 and every row whose `when` names it, and a row whose check fails there holds the calls; a row whose `when` lacks it does not run.
- Handed once a kind: a step failing at two starts is handed once, by `step:` and its id; a step failing, passing, then failing is handed twice; a reported miss as before.
- Kept where not taken: with the program exiting 1, past its limit and not found, each failure is kept owed; at the next start with the program taking it, each owed failure is handed first, once, whether or not it still fails; an owed and a fresh failure of one kind handed as one.
- `[start] file_seconds`: a program past it ended with its group and the failure kept owed; sixty where unset; zero refused.
- The session's id: a start writes the payload's id at `[start] session_field` into the record; a payload lacking it refuses nothing.
- The rehearsal: in a fixture whose start passed, run with the session's variable equal to the record's, it exits 0 naming nothing; with it different or unset, it names the session; with a step failed, it names the step and `held`'s line; with a variable of a row differing in its own environment and not in the start's, it names the drift; with a check row passing at the start and failing from its call, it names the row and that the start saw it pass; it writes its file in the tree's git directory and `show` prints it; it leaves the tree, the home and the settings byte for byte as they were.
- Planted: with `--plant`, the drift, the missing key of a `stop` row, the missing key of a `report` row and the missing agent file are each named; each check made unable to see its planted fault, by a fixture that disables it, makes the rehearsal name the planted fault as not seen and exit 1.
- Untouched: the record of checks passed, the file of failures owed and the rehearsal's file join the files the untouched test allows, and nothing else does.

## The source, in parts

In an order in which each part lands green alone, each needing only the parts before it. A field joins homma's layer in the part that reads it.

1. One repair a line and its directory: every line of `held` naming one command with `--dir` and the root, or none, and the closed set of the root. Tests: one repair a line; the repair runs in its tree; a root outside the closed set.
2. The pass: `[start] call_command_field` read with the `[start]` table; `held` reading its input and passing the one call; the denial section's reader sentence. Tests: the repair passes; a passed start passes every call.
3. A check row: `run` optional and the two refusals, in homma's layer and `homma seat check`; the runner's check row. Test: a check row.
4. `miss`: the field, the reported mark, the worst outcome, `wait`'s line. Test: `miss`.
5. `inputs` and the record of checks passed. Tests: the cache; after a compaction.
6. Handing on: `[start] file_seconds`; a step's failure handed by the steps' process; once until it passes; the file of failures owed. Tests: handed once a kind; kept where not taken; `[start] file_seconds`.
7. The session's id in the record, `[start] session_field`. Test: the session's id.
8. The rehearsal without planting, `[start] session_variable`. Test: the rehearsal.
9. Planting. Test: planted.
10. The untouched test with the new files.
