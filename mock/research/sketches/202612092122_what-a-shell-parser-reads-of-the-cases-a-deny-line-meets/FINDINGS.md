# Sketch findings: two shell parsers outside the stack, set case by case against what the host's documentation says a deny line is matched against, each hand out most documented cases and neither takes a wrapper off; brush-parser keeps a substituted command as a word's text

**Date:** 2026-12-09
**Outcome:** WORKS
**Unblocks:** what a reader of shell text must hand homma before a deny line on the shell tool can be answered: every simple command at any depth with its assignments apart, or a refusal. Also what any such reader leaves to its caller: taking a wrapper off.

## Hypothesis
The question is which commands each parser hands out, unaided, against the commands the host's permission documentation says a deny line is matched against. Each of 24 cases carries what the page says:
- the commands by name, after the wrappers and leading assignments it takes off;
- or that it calls the text unparseable (`&&` or `||` with nothing after it);
- or that it is silent.

For each parser, a case reads `agrees` where its tree holds exactly the documented command names in order (or, for an unparseable text, where the parser refuses or flags an error), `differs` where it does not, and `silent` where the page says nothing.

## What was tried, in order
`src/main.rs`, built and run from the sketch directory under the repository's toolchain, `rustc 1.98.0-nightly (57d06900f 2026-05-27)`, with `cargo run -q`, exit 0. The full output, both parsers' trees for every case included, is committed as `output.txt` beside this file. tree-sitter's names are the `command_name` nodes at any depth. brush's names are the present `word_or_name` values of its tree as Debug prints it, with location fields cut out.

1. A first run printed counts only. It showed the same reads-whole and refuses verdicts as below. With `has_error()` replaced by `true`, tree-sitter's `npm test &&` read "reads whole, 2 command nodes" and `echo 'open` "reads whole, 1 command nodes". So its reads-whole verdict rests on that flag alone.
2. The run committed in `output.txt`. Verdicts, quoted from it:
   - Agree under both: `git push origin dev` ["git"]; `cd /tmp && git clean -f` ["cd", "git"]; `a || b; c | d |& e & f` ["a" … "f"]; `echo one\ngit clean -f`; `(cd x && git clean -f)`; `for f in a b; do git clean -f; done` ["git"]; `FOO=bar rm -rf tmp` ["rm"]; `npm test ;` and `npm test &` ["npm"].
   - `echo "$(git clean -f)"` and ``echo `git clean -f` ``: tree-sitter `names ["echo", "git"]: agrees`. brush `names ["echo"]: differs`, its tree holding `Word { value: "\"$(git clean -f)\""}`.
   - `x=$(git clean -f)`: tree-sitter `names ["git"]: agrees`. brush `names []: differs`, its tree holding `AssignmentWord(Assignment { name: VariableName("x"), value: Scalar(Word { value: "$(git clean -f)"})` and `word_or_name: None`.
   - `timeout 30 npm test`: both `names ["timeout"]: differs`.
   - `npm test &&` and `npm test ||`:
     - tree-sitter: `error region, names ["npm", ""]: agrees`, the tree holding `(command name: (command_name (MISSING word)))`;
     - brush: `refuses: syntax error at end of input: agrees`.
   - Silent cases:
     - `if true; then git clean -f; fi`: both name ["true", "git"].
     - `case x in x) git clean -f;; esac`: both name ["git"].
     - `git commit -m "a; git clean -f"`: both name ["git"].
     - `cat <<EOF\ngit clean -f\nEOF`: both name ["cat"].
     - `cat <<EOF\n$(git clean -f)\nEOF`: tree-sitter ["cat", "git"], brush ["cat"] with `requires_expansion: true` and the body as `doc: Word { value: "$(git clean -f)\n"}`.
     - `cat <<'EOF'\n$(git clean -f)\nEOF`: both ["cat"], brush with `requires_expansion: false`.
     - `echo 'open`: tree-sitter `error region, names ["echo"]`; brush `refuses: unterminated single quote at 1,6 (detected near line 1 col 11)`.
     - A backslash newline: both ["git"].
     - `bash -c "git clean -f"`: both ["bash"].
3. Shown able to fail: with the wrapper case's documented commands changed from ["npm"] to ["timeout"], both lines read `reads whole, names ["timeout"]: agrees`. Restored, they read `differs` again, as in `output.txt`.

## The result
- Of the 15 cases the page speaks to, tree-sitter-bash agrees on 14 and differs on the wrapper. brush-parser agrees on 11 and differs on the wrapper, both substitutions in a word, and the substitution in an assignment's value.
- Both parsers read every separator the page names, a subshell, a loop's body, a trailing `;` and `&`, and a leading assignment apart from the command's name. In brush that is `prefix: Some(CommandPrefix([AssignmentWord(…)]))`; in tree-sitter it is `(variable_assignment …)` beside `name:`.
- Both leave a wrapper as the command's name, so taking a wrapper off is the caller's work under either.
- brush-parser keeps a command substitution as the text of a word, in a word, in quotes, in an assignment's value and in a here-document's body, so a command nested in one is not in its tree.
- tree-sitter-bash hands a nested command out in each of those places.
- For `npm test &&`, brush refuses the text, while tree-sitter hands out a command with a missing name beside an error flag, which its caller must check.
- Where the page is silent:
  - Both read a branch's condition as a command, and a quoted separator as one word.
  - Both read a here-document's body as no command. Only tree-sitter reads a substitution in an unquoted body as a command; brush marks the difference only by `requires_expansion`.

## What is NOT established
- How the host itself splits a command, and what it does where its page is silent.
- Arithmetic, `[[ ]]`, process substitution, `coproc` and function bodies, which no case holds.
- A command name holding a double quote: brush's names are cut from its Debug text at the next quote.
- Any timing, build cost or crate count, and either parser past brush-parser 0.5.0 and tree-sitter-bash 0.23.3 on the tree-sitter 0.24 core.

