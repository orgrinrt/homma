# Sketch findings: a program a start's steps run can be made unable to wait on an answer, except a credential helper that never answers

**Date:** 2026-12-12
**Outcome:** WORKS
**Unblocks:** the steps' process in a session of its own, `GIT_TERMINAL_PROMPT=0` and an empty `GIT_ASKPASS` for every program of the steps, and a time limit on the reach before a clone, in `## A start` of the root design.

## Hypothesis
A child in a process group of its own (what a start does today) still shares the terminal's session, so a read of the terminal could stop it; a session of its own would make the terminal unopenable. git's ask programs could be turned off by variables; a credential helper could not. Settled by running each case with no terminal and under a pseudo-terminal, watching each child for a bounded number of checks and reading `/proc/<pid>/stat` for the stopped state.

## What was tried, in order
Built with `cargo build --offline` under the repository's toolchain (libc 0.2 from the local registry). Nothing reached a network: git was asked through `git credential fill` for `https://example.invalid`, with `GIT_CONFIG_GLOBAL` at a scratch file and `GIT_CONFIG_NOSYSTEM=1`.

Run with no terminal:
```
the sketch's own input is a terminal: false
1. a child reading the terminal, OwnGroup: Ended(Some(3), "the terminal did not open: No such device or address (os error 6)")
1. a child reading the terminal, OwnSession: Ended(Some(3), "the terminal did not open: No such device or address (os error 6)")
2. git asks with nothing configured, OwnGroup: Ended(Some(128), "fatal: could not read Username for 'https://example.invalid': No such device or address")
2. git asks with nothing configured, OwnSession: Ended(Some(128), "fatal: could not read Username for 'https://example.invalid': No such device or address")
2. the same with GIT_TERMINAL_PROMPT=0, OwnGroup: Ended(Some(128), "fatal: could not read Username for 'https://example.invalid': terminal prompts disabled")
3. core.askPass set, GIT_ASKPASS unset: Ended(Some(0), ""), the ask program ran: true
3. core.askPass set, GIT_ASKPASS empty: Ended(Some(128), "fatal: could not read Username for 'https://example.invalid': No such device or address"), the ask program ran: false
3. SSH_ASKPASS set, nothing else: Ended(Some(0), ""), the ask program ran: true
3. SSH_ASKPASS set, GIT_ASKPASS empty: Ended(Some(128), "fatal: could not read Username for 'https://example.invalid': No such device or address"), the ask program ran: false
4. a helper that never answers, prompts and ask programs off: StillGoing, the helper ran: true
```

Run under a pseudo-terminal (`script -qec <binary> /dev/null`):
```
the sketch's own input is a terminal: true
1. a child reading the terminal, OwnGroup: Stopped
1. a child reading the terminal, OwnSession: Ended(Some(3), "the terminal did not open: No such device or address (os error 6)")
Username for 'https://example.invalid': 2. git asks with nothing configured, OwnGroup: Stopped
2. git asks with nothing configured, OwnSession: Ended(Some(128), "fatal: could not read Username for 'https://example.invalid': No such device or address")
2. the same with GIT_TERMINAL_PROMPT=0, OwnGroup: Ended(Some(128), "fatal: could not read Username for 'https://example.invalid': terminal prompts disabled")
3. core.askPass set, GIT_ASKPASS unset: Ended(Some(0), ""), the ask program ran: true
3. core.askPass set, GIT_ASKPASS empty: Ended(Some(128), "fatal: could not read Username for 'https://example.invalid': No such device or address"), the ask program ran: false
3. SSH_ASKPASS set, nothing else: Ended(Some(0), ""), the ask program ran: true
3. SSH_ASKPASS set, GIT_ASKPASS empty: Ended(Some(128), "fatal: could not read Username for 'https://example.invalid': No such device or address"), the ask program ran: false
4. a helper that never answers, prompts and ask programs off: StillGoing, the helper ran: true
```

Shown able to fail: each case carries its contrast. The process group alone is stopped under a terminal where the own session is not. The ask program runs with `GIT_ASKPASS` unset and does not with it empty. The helper case stays going where every other case ended.

## The result
- A child in a process group of its own, in a terminal's session, that reads the terminal is stopped by the system (state `T`) and stays stopped. git asking for a user name there is stopped the same way.
- In a session of its own the terminal does not open (`ENXIO`), and git fails at once with exit 128 and its line.
- `GIT_TERMINAL_PROMPT=0` fails git at once, even under a terminal.
- An ask program in git's `core.askPass`, and one in `SSH_ASKPASS`, are run where `GIT_ASKPASS` is unset. Neither is run where `GIT_ASKPASS` is set to empty.
- A credential helper in git's configuration that never answers keeps git waiting with `GIT_TERMINAL_PROMPT=0`, an empty `GIT_ASKPASS` and no terminal. No variable ends it, only time.

## What is NOT established
- What a forge answers a fetch of a private repository given no credential: an ask for one, or a refusal as not found. No network was reached.
- ssh asking for a passphrase with no terminal and no ask program.
- A real fetch, as opposed to `git credential fill`. They share git's credential path, but a fetch was not run.
- Platforms other than this Linux container, with git 2.43.0.
