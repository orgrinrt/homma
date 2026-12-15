# Sketch findings: a program sees a terminal on its input only where a person gives it one

**Date:** 2026-12-09
**Outcome:** WORKS
**Unblocks:** a start can ask a person for a role only where its input is a terminal, and never asks from an agent's shell call or a pipe; the design's section on whether a person is there rests on it.

## Hypothesis
A program run from an agent's shell call, or with its input from a pipe, sees no terminal on standard input, and the same program under a pseudo-terminal sees one. If so, `std::io::IsTerminal` on standard input tells a person at a terminal from every caller a start meets unattended. It would be refuted by a shell call that hands the program a terminal, which would make a start wait for an answer nobody gives.

## What was tried, in order
The crate in this directory prints, for standard input, output and error, whether each is a terminal, and what a start would do. It was built with `cargo build -q` from this directory under the repository's toolchain; the build printed nothing and exited 0. The binary was then run three ways from an agent's shell call.

1. Input from nothing (the shell call's own standard input, which `/proc/self/fd/0` showed to be `/dev/null`):
```
stdin terminal: false
stdout terminal: false
stderr terminal: false
a start here would not ask, and would not read its input
exit 0
```
2. Input from a pipe (`echo role | <binary>`):
```
stdin terminal: false
stdout terminal: false
stderr terminal: false
a start here would not ask, and would not read its input
exit 0
```
3. Under a pseudo-terminal made by `script -qec <binary> /dev/null`, which stands in for a person at a terminal:
```
stdin terminal: true
stdout terminal: true
stderr terminal: true
a start here would ask for the role
exit 0
```
Run 3 is the deliberate break: with a terminal given, the sketch reports one and the start would ask. So the sketch can tell the two apart, and runs 1 and 2 are not passing for want of the ability to see a terminal.

## The result
A program run from an agent's shell call, with its input from nothing or from a pipe, sees no terminal on its input. The same program under a pseudo-terminal sees one on all three streams. A test of standard input alone tells the case where a person runs a start by hand from every unattended caller seen here.

## What is NOT established
- A hook's own process was not run. The vendor's hooks reference says command hooks run without a controlling terminal and cannot open `/dev/tty`; that is documented, not observed here.
- A desk session where a person runs the program inside a real terminal emulator was not run; the pseudo-terminal from `script` stands in for it.
- Whether some host hands a shell call a terminal was not seen. One that did would make a start ask; the start's ask would then need a time limit, which this sketch does not test.
