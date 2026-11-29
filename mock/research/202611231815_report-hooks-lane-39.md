# hooks-lane, roadmap step 39: the agent hooks through one dispatcher

It was decided to consolidate the agent hooks. The question put was: 178 PreToolUse groups run on every tool call with no if filter, timeout or async; consolidate them? The options were to consolidate, or to defer it. The maintainer chose to consolidate.

## What landed on this branch

- Rounds 202611231639, 202611231716 and 202611231804, all closed. The design is `mock/DESIGN.md.tmpl`, "The agent
  hooks". The host's contract, by event, is in `research/202611231640_agent-hook-host-contract.md`.
- `homma agent regen` writes the dispatcher `.claude/hooks/_dispatch.sh` and its table `_dispatch.json`. There
  are no more per-hook wrappers.
  - `PreToolUse` and `PostToolUse` get one registration for the hooks the call waits on and one for the `async`
    ones. Each registration's matcher joins the entries' alternatives, and its timeout is the longest entry's
    plus 10 seconds. The hooks run side by side, and their answers are folded the way the host folds them.
  - Every other event gets one registration per entry, which names the entry by its key. The entry runs alone
    and its answer is handed on untouched.
  - `[agent] timeout` and `[agent] filter` are added. A manifest row may carry `timeout` and `async`.
  - Each hook runs under the dispatcher's own timer, as its own process group.
- Review: three passes, the most allowed. Every blocker and should-fix it found is fixed. Three notes are left and
  remain open.
- Merged in: origin/dev, and `work/hooks-lane-gate` (the readiness-gate fix).
- Tests: the filters cmd::dispatch, aggregate, declared, gates and agent pass, 184 at the last full run plus
  the round 202611231804 additions. `tests/regen_dispatch_smoke.rs` and `tests/regen_writes_smoke.rs` pass.
  `cmd::what::accept_tests` fails apart from this work.

## Landing

Land homma `work/hooks-lane-39` into dev. A repository that sets the new `[agent]` timeout and filter keys, or rows
with `timeout` and `async`, needs this homma first, because its pre-push refuses the new `[agent]` keys until homma
has them. Such a repository regenerates its hook files with `homma agent regen` once it has the new homma.
