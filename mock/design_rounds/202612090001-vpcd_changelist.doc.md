# doc changelist

The round of the topics `what-a-start-does-before-this-round`, `the-design-sentences-this-round-may-not-break`, `a-start-is-steps-declared-as-rows`, `where-a-role-comes-from-at-a-start`, `the-repositories-a-seat-needs` and `the-floor-under-a-start`, the only flat topics in this tree. It adds a start of homma's own and changes three sentences the earlier rounds locked: the keys `homma local set` writes, the steps the kinds land in, and the sentence naming the kinds. The meaning of two more is kept by a sentence this round adds beside them, named below.

## mock/DESIGN.md.tmpl

- CHANGE `## A seat and its classes`, `### Three kinds, and they are homma's`: CHANGE the sentence naming the kinds to add `start_step` and `repository` with a start; ADD the fields `steps`, `reads`, `pushes` and `prompt_fields` to the bullets of a `seat_class`; ADD the field lists of a `start_step` and a `repository`; CHANGE "The kinds and fields land in two steps" to three steps, the third a start's kinds with the class's four fields; ADD to the check's refusals every reference to a `start_step` or a `repository` that no row answers.
- CHANGE `## A seat and its classes`, `### A session's role`: ADD one sentence after the paragraph on a refused bind: where the option, the variable and the key name none, a start looks further, in the start prompt and to a terminal, as `## A start` says, and only then goes on as a session with no binding.
- CHANGE `## The command surface`: ADD the line `homma start`.
- ADD `## A start`, after `## The surface of a seat` and before `## A nudge`, with the sections `### What the host hands a start`, `### Homma's own part`, `### A step` (with the check's refusals of a start's rows), `### The order`, `### Where the role comes from`, `### The start prompt`, `### Whether a person is there`, `### The repositories a seat needs`, `### Running, and the record`, `### Holding the session's calls`, `### What a start leaves untouched`, `### The floor`, `### Open` and `### The tests that hold it`.
- CHANGE `## What a clone is for`: CHANGE the sentence that `homma local set` writes one string under `instance` or under `tools.<name>` and nowhere else, to name `session.role` as the one key of `[session]` it also writes.

## mock/crates/homma-org/DESIGN.md.tmpl

- CHANGE `## Seats and classes`: ADD that homma's layer of kinds declares `start_step` and `repository` beside the seat's kinds; that `steps`, `reads`, `pushes` and `prompt_fields` are set families of the composition with no denying side; that the check refuses a reference of `after`, `steps`, `reads`, `pushes` or a step's `repositories` to no row, a cycle of `after` naming its steps, a seat holding a step whose `after` names a step the seat does not run, a `when` word `[start] sources` does not list or any `when` word where that key is unset, a step's repository its seat neither reads nor pushes to, two repositories in one directory and a directory that is no plain name; and that the order of a seat's steps is put here in two parts, the steps that do not wait on the prompt and then those that do, within each the next always the least id among the steps whose every `after` is placed.

## mock/crates/homma-engine/README.md.tmpl

- CHANGE the paragraph of command families: ADD `start`, which runs a session's start: binds, writes and checks the surface, runs the steps the bound seat's classes give in their order, clones or names each repository the seat needs, and answers whether the session's calls are still held.

## Kept in meaning by a sentence beside it

- `### A session's role`, "The binding is a function of the config, the variable, the option and the rows": a role the prompt or a terminal gives reaches the bind through the key it wrote or as the option, said in `### Where the role comes from`, so the sentence holds as written.
- `### A session's role`, a change of the key after the start changing nothing until a new start: a start lasts from its session-start event to the first prompt it lets through, and a prompt is read for a role only within it, said in `### The start prompt`. So the bind a prompt makes, and the key it writes before that bind, are a start's, and after that first prompt nothing a prompt says changes the binding, as nothing a change of the key does.

## Not changed, and why

- `### A session's role`, the paragraph on the key, the variable and the option, and the test bullet that two sources naming two seats do not fail: they stand. The sources this round adds come after those three and are never taken over them; they meet only in the one line that says a prompt named another role (`the-design-sentences-this-round-may-not-break`, section 2).
- The paragraph on a bind that finds no role, and the paragraph on a session with no binding: they stand. Whether a start that finds no role and has no terminal instead stops, binds a declared default seat, or lets the config say which, is left open in `### Open` and in `where-a-role-comes-from-at-a-start`, section 5.
- The paragraph on the binding record shared by every session of a clone, the last bind winning: it stands; a prompt's role written as the key is bound by the start that wrote it, and a later prompt naming another role is said and not taken until the key is changed by hand, decided in `where-a-role-comes-from-at-a-start`, its section settled after the second reading.
- `### At a start` of the surface: it stands; `## A start` is where its two owed sentences, filing a reported miss and learning the host's version, are designed.
- The head of the root design on membership: it stands; a seat's repositories are needs and not members.
- `### Owed elsewhere, and open` of the seat: it stands; the seats per container and the lease at a start stay owed there.
- `mock/crates/homma-api`, `homma-core`, `homma-store` and `homma-fixture`: no sentence of this round belongs to them. The composition's families are declared by the list `homma-org` holds, so the four families join it there.
- `what-a-start-does-before-this-round` is a record of the start this round replaces and changes no sentence; `the-floor-under-a-start` is the edge of `## A start`, written as its `### The floor`.

## Sketches

- `202612090002_a-start-sees-a-terminal-only-where-a-person-runs-it`, its `FINDINGS.md` committed with it: a program run from a shell call, with its input from nothing or a pipe, sees no terminal; under a pseudo-terminal a caller makes, it sees one. `### Whether a person is there` rests on it for those two cases only; the hook case rests on the vendor's documentation, named there as unobserved, and the time limit on an ask is the design's answer to the case the sketch leaves open.

## Owed by the source, each a test

Every bullet of `### The tests that hold it` of `## A start`, each a test of its own, over the matrix its bullet names:

- the plan against a fixture's list, the record in the plan's order, and `plan` with no name;
- the order, with the case of `b`, `c` and `a` after `c`, the cycle and the `after` the seat does not run;
- the prompt's boundary: `c`, `d`, `a`, `b` for `a` marked `prompt` and `b` after it, a cloning step in either part by its seat, and one record order whenever the prompt comes;
- `run` by a bare name, a relative path and an absolute path;
- the check's refusals of a start's rows, `when` with `[start] sources` unset among them, and every `start_step` or `repository` reference no row answers;
- a start per role;
- the source from the payload, the start by hand binding and running the steps with no `when`, a source outside `[start] binds`, `[start] binds` unset, `when`, a payload that is no object or lacks the field, a source `[start] sources` does not list, and that key unset;
- a config layer that does not read, a refused payload and a refused bind, each written into the record and leaving `held` at 2;
- the record across a later start that keeps the binding, after a failure and after an accepted prompt, and begun afresh by a start that binds;
- `[start] host_version` handed to `unlisted`, and unset;
- `[start] file` once by id over two starts, and unset;
- running: a silent pass, `kept_lines` set and unset, the steps waiting on a failed one directly or through another, exit 2, the start returning while a step still runs, `wait`'s four exits, `show`;
- `held`'s two answers over every case, the line naming `homma start prompt --text` while a prompt is waited for, no record held, reading nothing but the record;
- the sources, with a found role written where the clone has its file and bound as the option where it has none;
- the prompt at the field and with `--text`, a refused prompt followed by one read again, a prompt after an accepted one passing at once, a role no row answers, a bind at a prompt refused for a row file off the head and for an unreadable layer, two lines of one field, `field`;
- a session with no binding whose first prompt names no role: a second prompt carrying the role's field binds nothing;
- a prompt binding an unbound session writing and checking the surface, refused on a stopping miss, and starting the steps; one accepted for a bound session starting the steps marked `prompt`;
- asking under a pseudo-terminal with `ask_seconds` set, the roles listed before the read, each way the ask ends as no role, and never asking with the key unset or with no terminal;
- the repositories, the default branch and history, the directory under the content repository's root, a repository no step names cloned after the rest, the access in the line, the two lines against the tree;
- untouched, over a fixture whose clone has no file of its own and whose ignore file names none, the prompt and the terminal cases among it;
- `homma local set session.role`.

The comparison of a content repository's plan for one seat with the start it ran before is the content repository's, after this round's source lands; this round owes it `homma start plan` and nothing more.

## The source, in parts

In an order in which each part lands green alone, each needing only the parts before it.

1. The `[start]` table of the manifest, read with the manifest's other tables, every key this design names; and `homma local set session.role`.
2. `homma-org`: the two kinds and four fields in homma's layer, the four set families in the one list, the check's refusals with `[start] sources` from part 1, and the order in its two parts.
3. The engine's fixed part: the payload, the source and `[start] binds`, the bind and every refusal written into the record, the surface, `host_version`, `file` and its file of ids, the start record across starts.
4. The runner: the steps' own process, the first part of the plan, pass, fail, stop, `kept_lines`, `wait`, `show`, `plan`, and `held`, with the second part held for a prompt that no source yet accepts, which the tests reach by a record written as part 5 will write it.
5. The prompt: `homma start prompt` and `--text`, the fields, acceptance and refusal, a role read only until the first prompt let through, the role defined locally or bound as the option, a refused bind at a prompt, the surface and both parts of the plan after a prompt binds, the second part after one is accepted, and `field`.
6. Asking at a terminal, with `ask_seconds`.
7. The repositories: the clone, the line, the two lines against the tree.
8. The untouched-tree test over the whole start.

The floor's three registrations as hook rows of the user place are rows of the content repository, which this round's source does not write; the source holds that a start's surface keeps such rows as it keeps every hook row of the user place, which the surface's tests already hold.
