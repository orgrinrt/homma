# Sketch findings: two shell parsers outside the stack read the cases a deny line meets differently, and neither hands them out as the host's documentation reads them without its caller's work

**Date:** 2026-12-09
**Outcome:** WORKS
**Unblocks:** what a reader of shell text must hand out to homma's walk, which is every simple command at any depth with its assignments apart, or a refusal; and why neither parser is homma's to take.

## Hypothesis
The host's permission documentation applies a deny line to:
- each command after the separators `&&`, `||`, `;`, `|`, `|&`, `&` and a newline;
- a command nested in a subshell, a command substitution or a loop body;
- a command after a leading assignment and its wrappers.

It treats `cmd &&` with nothing after it as unparseable. It is silent on a quoted separator, a here-document and a branch. A parser read for a matcher must hand out each simple command at any depth, and refuse a text that does not read whole. Settled by running `tree-sitter-bash` 0.23.3 on the `tree-sitter` 0.24 core (the pairing the search library uses) and `brush-parser` 0.5.0 over 24 cases, and printing for each whether the text reads whole and how many simple commands the tree holds:
- tree-sitter: the `command` nodes of its tree as an s-expression, at any depth.
- brush: the `Simple(` nodes of its tree as Debug prints it, at any depth.

## What was tried, in order
`src/main.rs`, built and run from the sketch directory under the repository's toolchain, `rustc 1.98.0-nightly (57d06900f 2026-05-27)`, with `cargo run -q`, exit 0.

Output, condensed to each case's verdicts with the tree where it decides:
- `git push origin dev`: tree-sitter reads whole, 1. brush reads whole, 1.
- `cd /tmp && git clean -f`: 2 and 2.
- `a || b; c | d |& e & f`: 6 and 6.
- `echo one\ngit clean -f`: 2 and 2.
- `(cd x && git clean -f)`: 2 and 2.
- `echo "$(git clean -f)"`:
  - tree-sitter 2: `(program (command name: (command_name (word)) argument: (string (command_substitution (command name: (command_name (word)) argument: (word) argument: (word))))))`
  - brush 1.
- ``echo `git clean -f` ``: tree-sitter 2, brush 1.
- `for f in a b; do git clean -f; done`: 1 and 1.
- `if true; then git clean -f; fi`: 2 and 2.
- `case x in x) git clean -f;; esac`: 1 and 1.
- `FOO=bar rm -rf tmp`: 1 and 1. tree-sitter gives `(command (variable_assignment …) name: (command_name (word)) …)`.
- `timeout 30 npm test`: 1 and 1. The wrapper is a word of the command, and `30` a `(number)`.
- `npm test &&`:
  - tree-sitter: "error region, 2 command nodes", `(program (list (command …) (command name: (command_name (MISSING word)))))`
  - brush: "refuses: syntax error at end of input".
- `npm test ||`: the same as `&&` under both.
- `npm test ;` and `npm test &`: both read whole, 1.
- `git commit -m "a; git clean -f"`: 1 and 1. tree-sitter gives `(string (string_content))`.
- `cat <<EOF\ngit clean -f\nEOF`: 1 and 1. The body is `(heredoc_body)`.
- `cat <<EOF\n$(git clean -f)\nEOF`: tree-sitter 2, the substitution inside `(heredoc_body …)`. brush 1.
- `cat <<'EOF'\n$(git clean -f)\nEOF`: 1 and 1.
- `x=$(git clean -f)`: tree-sitter 1, the substitution's command inside `(variable_assignment … value: (command_substitution (command …)))`. brush 1, the assignment-only command.
- `echo 'open`:
  - tree-sitter: "error region, 1 command nodes", `(ERROR (UNEXPECTED '\0'))`
  - brush: "refuses: unterminated single quote at 1,6 (detected near line 1 col 11)".
- `git commit -m x \\\n  --amend`: 1 and 1.
- `bash -c "git clean -f"`: 1 and 1. The inner command is a string.

Shown able to fail: `has_error()` replaced by `true` reports `npm test &&` as "tree-sitter-bash: reads whole, 2 command nodes" and `echo 'open` as "reads whole, 1 command nodes". Restored, the output is byte-equal to the first run (`cmp`).

## The result
- Both parsers split at every documented separator and read into subshells, loops and both branches.
- Both keep a quoted separator inside one word.
- Both treat a quoted here-document's body as no command.
- Both put a leading assignment apart from the command's name.
- Both leave a wrapper as an ordinary word, so taking a wrapper off is work on words after the read.

The two differ in these ways:
- **Substitutions.** `tree-sitter-bash` hands out a command nested in a substitution wherever it stands: in quotes, in backticks, in an assignment's value, and in an unquoted here-document's body. `brush-parser`'s tree keeps a substitution as a word's text, so a caller reading for nested commands must parse each such word again.
- **A text that does not read whole.** `brush-parser` refuses `npm test &&`, `npm test ||` and an unterminated quote whole. `tree-sitter-bash` reads around them, with an error flag on the root and a command node whose name is missing, so a caller that counts commands without checking the flag reads a two-command text.

## What is NOT established
- How the host itself splits, and whether it reads into a branch or an unquoted here-document's body. The page is silent on both.
- How either parser reads arithmetic, `[[ ]]`, process substitution, `coproc` or a function definition's body as a matcher would need.
- Any timing, build cost or crate count. A count reported elsewhere is not re-measured here.
- `brush-parser`'s behaviour past 0.5.0, and `tree-sitter-bash` past 0.23.3.

