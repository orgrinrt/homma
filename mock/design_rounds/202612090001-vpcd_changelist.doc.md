# doc changelist

The round of the topics `what-a-start-does-before-this-round`, `the-design-sentences-this-round-may-not-break`, `a-start-is-steps-declared-as-rows`, `where-a-role-comes-from-at-a-start`, `the-repositories-a-seat-needs` and `the-floor-under-a-start`, the only flat topics in this tree. It adds a start of homma's own and changes one locked sentence, the keys `homma local set` writes. No other sentence the seat's and the surface's rounds locked changes.

## mock/DESIGN.md.tmpl

- CHANGE `## A seat and its classes`, `### Three kinds, and they are homma's`: ADD to the list of kinds `start_step` and `repository`; ADD the fields `steps`, `reads`, `pushes` and `prompt_fields` to the bullets of a `seat_class`; ADD the field lists of a `start_step` and a `repository`; ADD that the check refuses a cycle of `after` and a step whose `after` names a step the seat does not run.
- CHANGE `## A seat and its classes`, `### A session's role`: ADD one sentence after the paragraph on the bind that finds no role: where the option, the variable and the key name none, a start looks further, in the start prompt and to a person at a terminal, as `## A start` says, and only then goes on as a session with no binding.
- CHANGE `## The command surface`: ADD the line `homma start`.
- ADD `## A start`, after `## The surface of a seat` and before `## A nudge`, with the sections `### Homma's own part`, `### A step`, `### The order`, `### Where the role comes from`, `### The start prompt`, `### Whether a person is there`, `### The repositories a seat needs`, `### Running, and the record`, `### What a start leaves untouched`, `### The floor`, `### Open` and `### The tests that hold it`.
- CHANGE `## What a clone is for`: CHANGE the sentence that `homma local set` writes one string under `instance` or under `tools.<name>` and nowhere else, to name `session.role` as the one key of `[session]` it also writes.

## mock/crates/homma-org/DESIGN.md.tmpl

- CHANGE `## Seats and classes`: ADD that homma's layer of kinds declares `start_step` and `repository` beside the seat's kinds; that `steps`, `reads`, `pushes` and `prompt_fields` are set families of the composition with no denying side; that the check refuses a reference of `after`, `steps`, `reads`, `pushes` or a step's `repositories` to no row, a cycle of `after` naming its steps, and a seat holding a step whose `after` names a step the seat does not run; and that the order of a seat's steps is a function of its composed steps alone.

## mock/crates/homma-engine/README.md.tmpl

- CHANGE the paragraph of command families: ADD `start`, which runs a session's start: binds, writes and checks the surface, and runs the steps the bound seat's classes give, in their order, cloning or naming each repository the seat needs.

## Not changed, and why

- `### A session's role`, the paragraph on the key, the variable and the option, and the test bullet that two sources naming two seats do not fail: they stand; the sources this round adds come after those three and never meet them (`the-design-sentences-this-round-may-not-break`, section 2).
- The paragraph on a bind that finds no role, and the paragraph on a session with no binding: they stand. Whether a start that finds no role and has no terminal stops instead is the owner's, asked in `where-a-role-comes-from-at-a-start`, section 4.
- `### At a start` of the surface: it stands; `## A start` is where its two owed sentences, filing a reported miss and learning the host's version, are designed.
- The head of the root design on membership: it stands; a seat's repositories are needs and not members.
- `### Owed elsewhere, and open` of the seat: it stands; the seats per container and the lease at a start stay owed there.
- `mock/crates/homma-api`, `homma-core`, `homma-store` and `homma-fixture`: no sentence of this round belongs to them. The composition's families are declared by the list `homma-org` holds, so the four families join it there.
- `what-a-start-does-before-this-round` is a record of the start this round replaces and changes no sentence; `the-floor-under-a-start` is the edge of `## A start`, written as its `### The floor`.

## Sketches

- `202612090002_a-start-sees-a-terminal-only-where-a-person-runs-it`: a program run from an agent's shell call, with its input from nothing or a pipe, sees no terminal; under a pseudo-terminal it sees one. `### Whether a person is there` rests on it.

## Owed by the source, each a test

- The plan of a fixture's rows for one seat equals, step by step, the order a fixture list gives as a start's own, and a start's record names each step in the plan's order. A content repository shows its rows give the start it ran before by the plan of one seat against that start's log; that check is the content repository's, at the switch, and no test of homma's names it.
- The order: every order of a seat's classes and of the rows gives one plan; a cycle is refused naming its steps; an `after` naming a step the seat does not run is refused; ties fall by id.
- A start per role: two roles over one fixture, each start running its own seat's steps and no other.
- Running: a passing step prints nothing; a failed step prints its last lines and the steps after it by an edge are named and not run while the rest run; a step's exit 2 stops every step after it; `wait` and `show` read the record; the record holds an outcome and seconds per step.
- The sources: every combination of the key, the variable, the option, a prompt's role field and a terminal's answer; the prompt and the terminal consulted only where the first three name none; a prompt's role written into the clone's own file and found as the key by the next start; a prompt naming another role than the bound one said in one line and not taken.
- The prompt: a bound seat whose classes give prompt fields clones nothing before the prompt; a prompt lacking a field exits 2 naming each, with nothing cloned; two lines of one field refused; a field read back by `homma start field`; a prompt after the first passes at once and prints nothing.
- A person: under a pseudo-terminal a start with no role asks and binds the answer; with its input from nothing or a pipe it never asks, never reads its input and exits as a bind that finds no role does.
- The repositories: a clone made where none is; a directory with another remote and a clone that fails each name the repository, its access and the attach text, and leave the steps that need it unrun; a repository both read and pushed is pushed; the two lines held against the tree, each once.
- Untouched: after a fixture start `git status --porcelain`, the index and the head of every clone equal what they were; the records lie under the common git directory; no commit exists.
- `homma local set session.role` writes the key, and every other key under `[session]` is refused as before.
- A reported miss handed to the `[start] file` program once by its id over two starts.
