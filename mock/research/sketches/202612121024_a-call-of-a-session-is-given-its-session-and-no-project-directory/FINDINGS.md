# Sketch findings: a program a session's call runs is given the session's id and not the project directory

**Date:** 2026-12-12
**Outcome:** WORKS
**Unblocks:** the repair `held` names carries `--dir <root>`; the rehearsal ties a session to its start by the session's id.

## Hypothesis
A program run from a session's own shell call is given the same environment a hook is given. This would be settled by reading, by name only, which of the host's variables such a program sees, and by comparing the session id it sees with the id the session's start hook was handed, without printing either.

## What was tried, in order
1. `probe.sh names CLAUDE_PROJECT_DIR CLAUDE_CODE_SESSION_ID CLAUDE_ENV_FILE CLAUDE_CODE_REMOTE HOMMA_PROBE_NEVER_SET`, run from one shell call of a dispatched session of the host:
```
CLAUDE_PROJECT_DIR unset
CLAUDE_CODE_SESSION_ID set
CLAUDE_ENV_FILE unset
CLAUDE_CODE_REMOTE set
HOMMA_PROBE_NEVER_SET unset
```
2. `probe.sh same CLAUDE_CODE_SESSION_ID <file whose first word is the session id the session-start hook's payload carried>`:
```
equal
```
3. Control, `probe.sh same HOMMA_PROBE_NEVER_SET <the same file>`:
```
differs
```
Exit 0 for all three.

## The result
- A program a session's shell call runs is not given the variable the host's hooks page says a hook is given for the project directory. So a verb run from a call judges the tree its working directory is in.
- It is given the host's variable of the session's id, and that id equals the id the host handed the same session's start hook.
- The probe can fail. A name nothing sets reads `unset`, and a variable nothing sets reads `differs` against the file.

## What is NOT established
- Only a dispatched session's call was probed. A main thread's call was not.
- Whether the host gives a call variables from its settings or from a file a hook leaves, and not a hook, was not observed. A variable of the settings read at a hook and at a call, in one session, would observe it.
- The payload the hook was handed was not read directly. The comparison went through the file the session-start hook wrote from it.
- One session on one host version only.
