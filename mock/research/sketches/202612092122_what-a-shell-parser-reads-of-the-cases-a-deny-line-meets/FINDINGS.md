# Sketch findings: two shell parsers outside the stack, counted over twenty-four cases a deny line meets, agree on the documented separators and a subshell, and differ on a command substitution and on a text that does not read whole

**Date:** 2026-12-09
**Outcome:** WORKS
**Superseded by:** `202612092211_two-shell-parsers-held-to-what-the-host-s-page-says-a-deny-line-meets`, which runs the same cases with each parser's command names set against the host's documentation and both trees printed whole. `FINDINGS.deprecated.md` beside this file is the first account of this run, kept as written; it claims more of brush-parser than this run prints.

## Hypothesis
A count of the simple commands each parser's tree holds, case by case, shows where the two parsers read a shell text into commands alike and where they do not. Counted:
- tree-sitter-bash 0.23.3 on the 0.24 core: the `(command ` nodes of its s-expression.
- brush-parser 0.5.0: the `Simple(` nodes of its tree as Debug prints it.

## What was tried, in order
`src/main.rs` (the source this file describes), built and run from this directory under the repository's toolchain, `rustc 1.98.0-nightly (57d06900f 2026-05-27)`, with `cargo run -q`, exit 0. Rerun later, its output was byte-equal to the first run's.
1. Both parsers give the same count on these: one command 1; `cd /tmp && git clean -f` 2; `a || b; c | d |& e & f` 6; a newline 2; `(cd x && git clean -f)` 2; a for loop 1; an if branch 2; a case branch 1; `FOO=bar rm -rf tmp` 1; `timeout 30 npm test` 1; `npm test ;` 1; `npm test &` 1; a quoted separator 1; a here-document 1; a quoted here-document 1; a backslash newline 1; `bash -c "git clean -f"` 1.
2. The two differ on these:
   - `echo "$(git clean -f)"` and ``echo `git clean -f` ``: tree-sitter 2, brush 1.
   - `cat <<EOF\n$(git clean -f)\nEOF`: tree-sitter 2, brush 1.
   - `x=$(git clean -f)`: tree-sitter's tree is `(program (variable_assignment name: (variable_name) value: (command_substitution (command …))))`, brush counts 1.
3. On a text that does not read whole:
   - `npm test &&` and `npm test ||`: tree-sitter "error region, 2 command nodes", one with `(MISSING word)`; brush "refuses: syntax error at end of input".
   - `echo 'open`: tree-sitter "error region, 1 command nodes"; brush "refuses: unterminated single quote at 1,6 (detected near line 1 col 11)".
4. Shown able to fail: with `has_error()` replaced by `true`, tree-sitter's `npm test &&` read "reads whole, 2 command nodes" and `echo 'open` "reads whole, 1 command nodes". Restored, the output was byte-equal to the first run (`cmp`).

## The result
- **Agreement:** the two parsers count alike for every separator the host's page names, a subshell, a loop and both branches, a leading assignment, a wrapper, a quoted separator, a here-document's body, and a call through another shell.
- **Command substitution:** tree-sitter counts the command nested in a substitution in a word, in quotes and in an unquoted here-document's body; brush does not.
- **A text that does not read whole:** brush refuses it. tree-sitter reads around it with an error flag, and its count then includes a command with a missing name.

## What is NOT established
- This run prints counts and tree-sitter's s-expression, not brush's tree. What brush holds where the counts agree or differ is not shown here: whether it sets a leading assignment apart, keeps a substitution as a word, or tells a quoted here-document from an unquoted one. The superseding sketch prints it.
- What the host's documentation says of each case, which the superseding sketch sets beside each.
- How the host itself splits a command, and any timing, build cost or crate count.
